# Записи 475001–476000

[По модулям](README.md) · [Предыдущий том](symbols-0475.md) · [Следующий том](symbols-0477.md)

<a id="sym-475001"></a>

## MemoryUsageQueries::GetMemoryUsageCommon

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 48 · prototype

```
void MemoryUsageQueries::GetMemoryUsageCommon(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FName> & PackageNames,uint64 & OutCommonSize)
```

[Разбор связанной реализации](symbols-0475.md#sym-474857)

<a id="sym-475002"></a>

## MemoryUsageQueries::GetDependenciesWithSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 50 · prototype

```
void MemoryUsageQueries::GetDependenciesWithSize(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const FName & PackageName,TMap<FName,uint64> & OutDependenciesWithSize)
```

[Разбор связанной реализации](symbols-0475.md#sym-474861)

<a id="sym-475003"></a>

## MemoryUsageQueries::GetDependenciesWithSizeCombined

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 51 · prototype

```
void MemoryUsageQueries::GetDependenciesWithSizeCombined(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FName> & PackageNames,TMap<FName,uint64> & OutDependenciesWithSize)
```

[Разбор связанной реализации](symbols-0475.md#sym-474863)

<a id="sym-475004"></a>

## MemoryUsageQueries::GetDependenciesWithSizeShared

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 52 · prototype

```
void MemoryUsageQueries::GetDependenciesWithSizeShared(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FName> & PackageNames,TMap<FName,uint64> & OutDependenciesWithSize)
```

[Разбор связанной реализации](symbols-0475.md#sym-474865)

<a id="sym-475005"></a>

## MemoryUsageQueries::GetDependenciesWithSizeUnique

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 53 · prototype

```
void MemoryUsageQueries::GetDependenciesWithSizeUnique(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FName> & PackageNames,TMap<FName,uint64> & OutDependenciesWithSize)
```

[Разбор связанной реализации](symbols-0475.md#sym-474867)

<a id="sym-475006"></a>

## MemoryUsageQueries::GetDependenciesWithSizeCommon

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 54 · prototype

```
void MemoryUsageQueries::GetDependenciesWithSizeCommon(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FName> & PackageNames,TMap<FName,uint64> & OutDependenciesWithSize)
```

[Разбор связанной реализации](symbols-0475.md#sym-474869)

<a id="sym-475007"></a>

## MemoryUsageQueries::GetFilteredPackagesWithSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 58 · prototype

```
bool MemoryUsageQueries::GetFilteredPackagesWithSize(TMap<FName,uint64> & OutPackagesWithSize,FName GroupName=NAME_None,FString AssetSubstring=FString (),FName ClassName=NAME_None,FOutputDevice * ErrorOutput=GLog)
```

[Разбор связанной реализации](symbols-0475.md#sym-474838)

<a id="sym-475008"></a>

## MemoryUsageQueries::GetFilteredPackagesCategorizedWithSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 59 · prototype

```
bool MemoryUsageQueries::GetFilteredPackagesCategorizedWithSize(TMap<FName,uint64> & OutPackagesWithSize,FName GroupName=NAME_None,FString AssetSubstring=FString (),FName ClassName=NAME_None,FName CategoryName=NAME_None,FOutputDevice * ErrorOutput=GLog)
```

[Разбор связанной реализации](symbols-0475.md#sym-474839)

<a id="sym-475009"></a>

## MemoryUsageQueries::GetFilteredClassesWithSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 60 · prototype

```
bool MemoryUsageQueries::GetFilteredClassesWithSize(TMap<FName,uint64> & OutClassesWithSize,FName GroupName=NAME_None,FString AssetName=FString (),FOutputDevice * ErrorOutput=GLog)
```

[Разбор связанной реализации](symbols-0475.md#sym-474840)

<a id="sym-475010"></a>

## MemoryUsageQueries::GetFilteredGroupsWithSize

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 61 · prototype

```
bool MemoryUsageQueries::GetFilteredGroupsWithSize(TMap<FName,uint64> & OutGroupsWithSize,FString AssetName=FString (),FName ClassName=NAME_None,FOutputDevice * ErrorOutput=GLog)
```

[Разбор связанной реализации](symbols-0475.md#sym-474841)

<a id="sym-475011"></a>

## MemoryUsageQueries::GatherDependenciesForPackages

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 63 · prototype

```
bool MemoryUsageQueries::GatherDependenciesForPackages(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FString> & PackageNames,TMap<FName,uint64> & OutInternalDeps,TMap<FName,uint64> & OutExternalDeps,MemoryUsageQueries::EDependencyType DependencyType=MemoryUsageQueries::EDependencyType::EDep_All,FOutputDevice * ErrorOutput=GLog)
```

[Разбор связанной реализации](symbols-0475.md#sym-474860)

<a id="sym-475012"></a>

## MemoryUsageQueries::GatherDependenciesForPackages

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueries.h, строка 64 · prototype

```
void MemoryUsageQueries::GatherDependenciesForPackages(const IMemoryUsageInfoProvider * MemoryUsageInfoProvider,const TArray<FName> & PackageNames,TMap<FName,uint64> & OutInternalDeps,TMap<FName,uint64> & OutExternalDeps,MemoryUsageQueries::EDependencyType DependencyType=MemoryUsageQueries::EDependencyType::EDep_All)
```

[Разбор связанной реализации](symbols-0475.md#sym-474859)

<a id="sym-475013"></a>

## FCollectionInfo::FCollectionInfo

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueriesConfig.h, строка 36 · function

```
FCollectionInfo::FCollectionInfo()
```

AST · строки 36–39

```
36 Инициализирует — : BudgetMB(0.0f)
38 Пустое тело функции.
```

<a id="sym-475014"></a>

## FMemoryUsageQueriesModule::StartupModule

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueriesModule.h, строка 12 · prototype

```
void FMemoryUsageQueriesModule::StartupModule()
```

[Разбор связанной реализации](symbols-0475.md#sym-474956)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-475015"></a>

## FMemoryUsageQueriesModule::ShutdownModule

Plugins/MemoryUsageQueries/Source/MemoryUsageQueries/Public/MemoryUsageQueriesModule.h, строка 13 · prototype

```
void FMemoryUsageQueriesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0475.md#sym-474957)

<a id="sym-475016"></a>

## CreateColorChannelWidget

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 26 · function

```
TSharedRef<SHorizontalBox> CreateColorChannelWidget(TSharedRef<IPropertyHandle> ChannelProperty)
```

AST · строки 26–40

```
28 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ ChannelProperty->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ ChannelProperty->CreatePropertyNameWidget() ]
```

<a id="sym-475017"></a>

## FMeshPaintModeSettingsCustomization::MakeInstance

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 43 · function

```
TSharedRef<IDetailCustomization> FMeshPaintModeSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMeshPaintModeSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает MakeShareable(new FMeshPaintModeSettingsCustomization)
```

<a id="sym-475018"></a>

## FMeshPaintModeSettingsCustomization::CustomizeDetails

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 48 · function

```
void FMeshPaintModeSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 48–129

```
50 Объявляет — IDetailCategoryBuilder& ResourceCategory = DetailLayout.EditCategory(TEXT("ResourceUsage"));
51 Вызывает ResourceCategory.SetSortOrder(0)
53 Операция — ResourceCategory.AddCustomRow(LOCTEXT("SelectionStateRow", "Selection State")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("SelectedComponentsName", "Selected Components")) ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([]() -> FText { const int32 NumSelectedComponents = UMeshPaintMode::GetMeshPaintMode()->GetSelectedComponents<UMeshComponent>().Num(); return FText::Format(LOCTEXT("SelectionCount", "{0}"), FText::AsNumber(NumSelectedComponents)); }) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("Icons.Warning")) .ColorAndOpacity(FLinearColor::Yellow) .Visibility_Lambda([this]() { FText Message; return UMeshPaintMode::GetMeshPaintMode()->GetSelectionWarning(Message) ? EVisibility::Visible : EVisibility::Hidden; }) .ToolTipText_Lambda([this]() { FText Message; UMeshPaintMode::GetMeshPaintMode()->GetSelectionWarning(Message); return Message; }) ] ]
94 Операция — ResourceCategory.AddCustomRow(NSLOCTEXT("VertexPaintSettings", "VertexColorSizeRow", "Vertex Color Size")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(NSLOCTEXT("VertexPaintSettings", "VertexColorSize", "Instance vertex color size")) ] .ValueContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([]() -> FText { const uint32 SizeInKB = FMath::DivideAndRoundNearest(UMeshPaintMode::GetMeshPaintMode()->GetVertexDataSizeInBytes(), 1024u); return FText::Format(NSLOCTEXT("VertexPaintSettings", "VertexColorSizeValue", "{0} KB"), FText::AsNumber(SizeInKB)); }) ]
112 Операция — ResourceCategory.AddCustomRow(NSLOCTEXT("VertexPaintSettings", "TextureColorSizeRow", "Texture Resource Size")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(NSLOCTEXT("VertexPaintSettings", "TextureColorSize", "Mesh paint texture resource size")) ] .ValueContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([]() -> FText { const uint32 SizeInKB = FMath::DivideAndRoundNearest(UMeshPaintMode::GetMeshPaintMode()->GetMeshPaintTextureResourceSizeInBytes(), 1024u); return FText::Format(NSLOCTEXT("VertexPaintSettings", "TextureColorSizeValue", "{0} KB"), FText::AsNumber(SizeInKB)); }) ]
```

<a id="sym-475019"></a>

## FMeshPaintModeSettingsCustomization::CustomizeDetails::__anona143fef90102

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 68 · function

```
FText FMeshPaintModeSettingsCustomization::CustomizeDetails::__anona143fef90102()
```

Лямбда AST · строки 68–71

```
67 Захват лямбды — []
69 Объявляет — const int32 NumSelectedComponents = UMeshPaintMode::GetMeshPaintMode()->GetSelectedComponents<UMeshComponent>().Num();
70 Возвращает FText::Format(LOCTEXT("SelectionCount", "{0}"), FText::AsNumber(NumSelectedComponents))
```

<a id="sym-475020"></a>

## FMeshPaintModeSettingsCustomization::CustomizeDetails::__anona143fef90202

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 81 · function

```
FMeshPaintModeSettingsCustomization::CustomizeDetails::__anona143fef90202()
```

Лямбда AST · строки 81–84

```
80 Захват лямбды — [this]
82 Объявляет — FText Message;
83 Возвращает UMeshPaintMode::GetMeshPaintMode()->GetSelectionWarning(Message) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-475021"></a>

## FMeshPaintModeSettingsCustomization::CustomizeDetails::__anona143fef90302

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 86 · function

```
FMeshPaintModeSettingsCustomization::CustomizeDetails::__anona143fef90302()
```

Лямбда AST · строки 86–90

```
85 Захват лямбды — [this]
87 Объявляет — FText Message;
88 Вызывает UMeshPaintMode::GetMeshPaintMode()->GetSelectionWarning(Message)
89 Возвращает Message
```

<a id="sym-475022"></a>

## FMeshPaintModeSettingsCustomization::CustomizeDetails::__anona143fef90402

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 106 · function

```
FText FMeshPaintModeSettingsCustomization::CustomizeDetails::__anona143fef90402()
```

Лямбда AST · строки 106–109

```
105 Захват лямбды — []
107 Объявляет — const uint32 SizeInKB = FMath::DivideAndRoundNearest(UMeshPaintMode::GetMeshPaintMode()->GetVertexDataSizeInBytes(), 1024u);
108 Возвращает FText::Format(NSLOCTEXT("VertexPaintSettings", "VertexColorSizeValue", "{0} KB"), FText::AsNumber(SizeInKB))
```

<a id="sym-475023"></a>

## FMeshPaintModeSettingsCustomization::CustomizeDetails::__anona143fef90502

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 124 · function

```
FText FMeshPaintModeSettingsCustomization::CustomizeDetails::__anona143fef90502()
```

Лямбда AST · строки 124–127

```
123 Захват лямбды — []
125 Объявляет — const uint32 SizeInKB = FMath::DivideAndRoundNearest(UMeshPaintMode::GetMeshPaintMode()->GetMeshPaintTextureResourceSizeInBytes(), 1024u);
126 Возвращает FText::Format(NSLOCTEXT("VertexPaintSettings", "TextureColorSizeValue", "{0} KB"), FText::AsNumber(SizeInKB))
```

<a id="sym-475024"></a>

## FMeshPaintingSettingsCustomization::MakeInstance

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 132 · function

```
TSharedRef<IDetailCustomization> FMeshPaintingSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMeshPaintingSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает MakeShareable(new FMeshPaintingSettingsCustomization)
```

<a id="sym-475025"></a>

## FMeshPaintingSettingsCustomization::CustomizeDetails

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 137 · function

```
void FMeshPaintingSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 137–201

```
139 Объявляет — IDetailCategoryBuilder& ColorCategory = DetailLayout.EditCategory(TEXT("ColorPainting"));
142 Объявляет — TSharedRef<IPropertyHandle> PaintColor = DetailLayout.GetProperty("PaintColor", UMeshPaintingToolProperties::StaticClass());
143 Вызывает PaintColor->MarkHiddenByCustomization()
144 Объявляет — TSharedRef<IPropertyHandle> EraseColor = DetailLayout.GetProperty("EraseColor", UMeshPaintingToolProperties::StaticClass());
145 Вызывает EraseColor->MarkHiddenByCustomization()
148 Объявляет — TSharedPtr<SWidget> NameWidget;
149 Объявляет — TSharedPtr<SWidget> ValueWidget;
151 Объявляет — IDetailPropertyRow& PaintColorProp = ColorCategory.AddProperty(PaintColor);
152 Вызывает PaintColorProp.GetDefaultWidgets(NameWidget, ValueWidget, false)
153 Объявляет — FDetailWidgetRow& PaintRow = PaintColorProp.CustomWidget(true);
154 Операция — PaintRow.NameContent() [ NameWidget.ToSharedRef() ]
159 Операция — PaintRow.ValueContent() .MinDesiredWidth(250) .MaxDesiredWidth(0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0) .HAlign(HAlign_Left) [ SNew(SBox) .WidthOverride(250.f) [ ValueWidget.ToSharedRef() ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Center) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(NSLOCTEXT("VertexPaintSettings", "SwapColors", "Swap Paint and Erase Colors")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &FMeshPaintingSettingsCustomization::OnSwapColorsClicked, PaintColor, EraseColor) .ContentPadding(0) [ SNew(SImage).Image(FAppStyle::GetBrush("MeshPaint.Swap")) ] ] ]
192 Объявляет — IDetailPropertyRow& EraseColorProp = ColorCategory.AddProperty(EraseColor);
194 Объявляет — TSharedPtr<SWidget> NameWidget;
195 Объявляет — TSharedPtr<SWidget> ValueWidget;
197 Объявляет — FDetailWidgetRow& Row = EraseColorProp.CustomWidget(true);
198 Вызывает Row.ValueContent().MinDesiredWidth(250 - 16.f)
199 Вызывает EraseColorProp.GetDefaultWidgets(NameWidget, ValueWidget, Row, false)
```

<a id="sym-475026"></a>

## FMeshPaintingSettingsCustomization::OnSwapColorsClicked

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 203 · function

```
FReply FMeshPaintingSettingsCustomization::OnSwapColorsClicked(TSharedRef<IPropertyHandle> PaintColor,TSharedRef<IPropertyHandle> EraseColor)
```

AST · строки 203–215

```
205 Объявляет — FScopedTransaction Transaction(NSLOCTEXT("MeshPaintSettings", "SwapColorsTransation", "Swap paint and erase colors"));
207 Вызывает GEditor->GetEditorSubsystem<UMeshPaintModeSubsystem>()->SwapColors()
208 Объявляет — UMeshVertexPaintingToolProperties* Settings = UMeshPaintMode::GetVertexToolProperties();
209 Если (Settings)
211   Вызывает PaintColor->NotifyPostChange(EPropertyChangeType::ValueSet)
212   Вызывает EraseColor->NotifyPostChange(EPropertyChangeType::ValueSet)
214 Возвращает FReply::Handled()
```

<a id="sym-475027"></a>

## FVertexPaintingSettingsCustomization::MakeInstance

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 218 · function

```
TSharedRef<IDetailCustomization> FVertexPaintingSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FVertexPaintingSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает MakeShareable(new FVertexPaintingSettingsCustomization)
```

<a id="sym-475028"></a>

## FVertexPaintingSettingsCustomization::CustomizeDetails

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 223 · function

```
void FVertexPaintingSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 223–335

```
225 Объявляет — IDetailCategoryBuilder& VertexCategory = DetailLayout.EditCategory(TEXT("VertexPainting"));
226 Вызывает VertexCategory.SetSortOrder(3)
229 Объявляет — TSharedRef<IPropertyHandle> LODPaintingEnabled = DetailLayout.GetProperty("bPaintOnSpecificLOD", UMeshVertexPaintingToolProperties::StaticClass());
230 Вызывает LODPaintingEnabled->MarkHiddenByCustomization()
231 Объявляет — TSharedRef<IPropertyHandle> LODPaintingIndex = DetailLayout.GetProperty("LODIndex", UMeshVertexPaintingToolProperties::StaticClass());
232 Вызывает LODPaintingIndex->MarkHiddenByCustomization()
233 Объявляет — TSharedPtr<SWidget> LODIndexWidget = LODPaintingIndex->CreatePropertyValueWidget();
235 Операция — VertexCategory.AddCustomRow(NSLOCTEXT("LODPainting", "LODPaintingLabel", "LOD Model Painting")) .NameContent() [ SNew(STextBlock) .Text(NSLOCTEXT("LODPainting", "LODPaintingSetupLabel", "LOD Model Painting")) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(NSLOCTEXT("LODPainting", "LODPaintingSetupToolTip", "Allows for Painting Vertex Colors on Specific LOD Models.")) ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 4.0f, 0.0f) .AutoWidth() [ SNew(SCheckBox) .IsChecked_Lambda([=]() -> ECheckBoxState { return (UMeshPaintMode::GetVertexToolProperties() && UMeshPaintMode::GetVertexToolProperties()->bPaintOnSpecificLOD ? ECheckBoxState::Checked : ECheckBoxState::Unchecked); }) .OnCheckStateChanged(FOnCheckStateChanged::CreateLambda([=](ECheckBoxState State) { if (UMeshVertexPaintingTool* VertexBrush = Cast<UMeshVertexPaintingTool>(UMeshPaintMode::GetMeshPaintMode()->GetToolManager()->GetActiveTool(EToolSide::Left))) { VertexBrush->LODPaintStateChanged(State == ECheckBoxState::Checked); } })) ] + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SNumericEntryBox<int32>) .Font(IDetailLayoutBuilder::GetDetailFont()) .IsEnabled_Lambda([=]() -> bool { return UMeshPaintMode::GetVertexToolProperties() ? UMeshPaintMode::GetVertexToolProperties()->bPaintOnSpecificLOD : false; }) .AllowSpin(true) .Value_Lambda([=]() -> int32 { return UMeshPaintMode::GetVertexToolProperties() ? UMeshPaintMode::GetVertexToolProperties()->LODIndex : 0; }) .MinValue(0) .MaxValue_Lambda([=]() -> int32 { if (UMeshVertexPaintingTool* VertexBrush = Cast<UMeshVertexPaintingTool>(UMeshPaintMode::GetMeshPaintMode()->GetToolManager()->GetActiveTool(EToolSide::Left))) { return VertexBrush->GetMaxLODIndexToPaint(); } return INT_MAX; }) .MaxSliderValue_Lambda([=]() -> int32 { if (UMeshVertexPaintingTool* VertexBrush = Cast<UMeshVertexPaintingTool>(UMeshPaintMode::GetMeshPaintMode()->GetToolManager()->GetActiveTool(EToolSide::Left))) { return VertexBrush->GetMaxLODIndexToPaint(); } return INT_MAX; }) .OnValueChanged(SNumericEntryBox<int32>::FOnValueChanged::CreateLambda([=](int32 Value) { UMeshPaintMode::GetVertexToolProperties()->LODIndex = Value; })) .OnValueCommitted(SNumericEntryBox<int32>::FOnValueCommitted::CreateLambda([=](int32 Value, ETextCommit::Type CommitType) { UMeshPaintMode::GetVertexToolProperties()->LODIndex = Value; if (UMeshVertexPaintingTool* VertexBrush = Cast<UMeshVertexPaintingTool>(UMeshPaintMode::GetMeshPaintMode()->GetToolManager()->GetActiveTool(EToolSide::Left))) { VertexBrush->PaintLODChanged(); } })) ] ]
306 Операция — VertexCategory.AddCustomRow(NSLOCTEXT("LODPainting", "LODPaintingLabel", "LOD Model Painting")) .WholeRowContent() [ SNew(SWarningOrErrorBox) .Visibility_Lambda([this]() -> EVisibility { if (UMeshVertexPaintingToolProperties* VertexProperties = UMeshPaintMode::GetVertexToolProperties()) { return VertexProperties->bPaintOnSpecificLOD ? EVisibility::Collapsed : EVisibility::Visible; } return EVisibility::Collapsed; }) .Message_Lambda([this]() -> FText { static const FText SkelMeshNotificationText = LOCTEXT("SkelMeshAssetPaintInfo", "Paint is propagated to Skeletal Mesh Asset(s)"); static const FText StaticMeshNotificationText = LOCTEXT("StaticMeshAssetPaintInfo", "Paint is applied to all LODs"); static const FText GeometryCollectionNotificationText = LOCTEXT("GeometryCollectionAssetPaintInfo", "Paint is propagated to Geometry Collection Asset(s), and Geometry Collection does not currently support LODs."); const bool bGeometryCollectionText = UMeshPaintMode::GetMeshPaintMode()->GetSelectedComponents<UGeometryCollectionComponent>().Num() > 0; const bool bSkelMeshText = UMeshPaintMode::GetMeshPaintMode()->GetSelectedComponents<USkeletalMeshComponent>().Num() > 0; const bool bLODPaintText = UMeshPaintMode::GetVertexToolProperties() ? !UMeshPaintMode::GetVertexToolProperties()->bPaintOnSpecificLOD : false; return FText::Format(FTextFormat::FromString(TEXT("{0}{1}{2}{3}")), bSkelMeshText ? SkelMeshNotificationText : FText::GetEmpty(), bGeometryCollectionText ? GeometryCollectionNotificationText : FText::GetEmpty(), bSkelMeshText && bLODPaintText ? FText::FromString(TEXT("\n")) : FText::GetEmpty(), bLODPaintText ? StaticMeshNotificationText : FText::GetEmpty() ); }) ]
```

<a id="sym-475029"></a>

## FVertexPaintingSettingsCustomization::CustomizeDetails::__anona143fef90602

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 252 · function

```
ECheckBoxState FVertexPaintingSettingsCustomization::CustomizeDetails::__anona143fef90602()
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — [=]
253 Возвращает (UMeshPaintMode::GetVertexToolProperties() && UMeshPaintMode::GetVertexToolProperties()->bPaintOnSpecificLOD ? ECheckBoxState::Checked : ECheckBoxState::Unchecked)
```

<a id="sym-475030"></a>

## FVertexPaintingSettingsCustomization::CustomizeDetails::__anona143fef90702

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 256 · function

```
FVertexPaintingSettingsCustomization::CustomizeDetails::__anona143fef90702(ECheckBoxState State)
```

Лямбда AST · строки 256–261

```
255 Захват лямбды — [=]
257 Если (UMeshVertexPaintingTool* VertexBrush = Cast<UMeshVertexPaintingTool>(UMeshPaintMode::GetMeshPaintMode()->GetToolManager()->GetActiveTool(EToolSide::Left)))
259   Вызывает VertexBrush->LODPaintStateChanged(State == ECheckBoxState::Checked)
```

<a id="sym-475031"></a>

## FVertexPaintingSettingsCustomization::CustomizeDetails::__anona143fef90802

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 269 · function

```
bool FVertexPaintingSettingsCustomization::CustomizeDetails::__anona143fef90802()
```

Лямбда AST · строки 269–271

```
268 Захват лямбды — [=]
270 Возвращает UMeshPaintMode::GetVertexToolProperties() ? UMeshPaintMode::GetVertexToolProperties()->bPaintOnSpecificLOD : false
```

<a id="sym-475032"></a>

## FVertexPaintingSettingsCustomization::CustomizeDetails::__anona143fef90902

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 274 · function

```
int32 FVertexPaintingSettingsCustomization::CustomizeDetails::__anona143fef90902()
```

Лямбда AST · строки 274–276

```
273 Захват лямбды — [=]
275 Возвращает UMeshPaintMode::GetVertexToolProperties() ? UMeshPaintMode::GetVertexToolProperties()->LODIndex : 0
```

<a id="sym-475033"></a>

## FVertexPaintingSettingsCustomization::CustomizeDetails::__anona143fef90a02

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 279 · function

```
int32 FVertexPaintingSettingsCustomization::CustomizeDetails::__anona143fef90a02()
```

Лямбда AST · строки 279–285

```
278 Захват лямбды — [=]
280 Если (UMeshVertexPaintingTool* VertexBrush = Cast<UMeshVertexPaintingTool>(UMeshPaintMode::GetMeshPaintMode()->GetToolManager()->GetActiveTool(EToolSide::Left)))
282   Возвращает VertexBrush->GetMaxLODIndexToPaint()
284 Возвращает INT_MAX
```

<a id="sym-475034"></a>

## FVertexPaintingSettingsCustomization::CustomizeDetails::__anona143fef90b02

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 287 · function

```
int32 FVertexPaintingSettingsCustomization::CustomizeDetails::__anona143fef90b02()
```

Лямбда AST · строки 287–293

```
286 Захват лямбды — [=]
288 Если (UMeshVertexPaintingTool* VertexBrush = Cast<UMeshVertexPaintingTool>(UMeshPaintMode::GetMeshPaintMode()->GetToolManager()->GetActiveTool(EToolSide::Left)))
290   Возвращает VertexBrush->GetMaxLODIndexToPaint()
292 Возвращает INT_MAX
```

<a id="sym-475035"></a>

## FVertexPaintingSettingsCustomization::CustomizeDetails::__anona143fef90c02

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 294 · function

```
FVertexPaintingSettingsCustomization::CustomizeDetails::__anona143fef90c02(int32 Value)
```

Лямбда AST · строки 294–294

```
294 Захват лямбды — [=]
294 Записывает в UMeshPaintMode::GetVertexToolProperties()->LODIndex значение Value
```

<a id="sym-475036"></a>

## FVertexPaintingSettingsCustomization::CustomizeDetails::__anona143fef90d02

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 296 · function

```
FVertexPaintingSettingsCustomization::CustomizeDetails::__anona143fef90d02(int32 Value, ETextCommit::Type CommitType)
```

Лямбда AST · строки 296–302

```
295 Захват лямбды — [=]
297 Записывает в UMeshPaintMode::GetVertexToolProperties()->LODIndex значение Value
298 Если (UMeshVertexPaintingTool* VertexBrush = Cast<UMeshVertexPaintingTool>(UMeshPaintMode::GetMeshPaintMode()->GetToolManager()->GetActiveTool(EToolSide::Left)))
300   Вызывает VertexBrush->PaintLODChanged()
```

<a id="sym-475037"></a>

## FVertexPaintingSettingsCustomization::CustomizeDetails::__anona143fef90e02

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 311 · function

```
EVisibility FVertexPaintingSettingsCustomization::CustomizeDetails::__anona143fef90e02()
```

Лямбда AST · строки 311–317

```
310 Захват лямбды — [this]
312 Если (UMeshVertexPaintingToolProperties* VertexProperties = UMeshPaintMode::GetVertexToolProperties())
314   Возвращает VertexProperties->bPaintOnSpecificLOD ? EVisibility::Collapsed : EVisibility::Visible
316 Возвращает EVisibility::Collapsed
```

<a id="sym-475038"></a>

## FVertexPaintingSettingsCustomization::CustomizeDetails::__anona143fef90f02

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 319 · function

```
FText FVertexPaintingSettingsCustomization::CustomizeDetails::__anona143fef90f02()
```

Лямбда AST · строки 319–333

```
318 Захват лямбды — [this]
320 Объявляет — static const FText SkelMeshNotificationText = LOCTEXT("SkelMeshAssetPaintInfo", "Paint is propagated to Skeletal Mesh Asset(s)");
321 Объявляет — static const FText StaticMeshNotificationText = LOCTEXT("StaticMeshAssetPaintInfo", "Paint is applied to all LODs");
322 Объявляет — static const FText GeometryCollectionNotificationText = LOCTEXT("GeometryCollectionAssetPaintInfo", "Paint is propagated to Geometry Collection Asset(s), and Geometry Collection does not currently support LODs.");
324 Объявляет — const bool bGeometryCollectionText = UMeshPaintMode::GetMeshPaintMode()->GetSelectedComponents<UGeometryCollectionComponent>().Num() > 0;
325 Объявляет — const bool bSkelMeshText = UMeshPaintMode::GetMeshPaintMode()->GetSelectedComponents<USkeletalMeshComponent>().Num() > 0;
326 Объявляет — const bool bLODPaintText = UMeshPaintMode::GetVertexToolProperties() ? !UMeshPaintMode::GetVertexToolProperties()->bPaintOnSpecificLOD : false;
327 Возвращает FText::Format(FTextFormat::FromString(TEXT("{0}{1}{2}{3}")), bSkelMeshText ? SkelMeshNotificationText : FText::GetEmpty(), bGeometryCollectionText ? GeometryCollectionNotificationText : FText::GetEmpty(), bSkelMeshText && bLODPaintText ? FText::FromString(TEXT("\n")) : FText::GetEmpty(), bLODPaintText ? StaticMeshNotificationText : FText::GetEmpty() )
```

<a id="sym-475039"></a>

## FVertexColorPaintingSettingsCustomization::MakeInstance

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 338 · function

```
TSharedRef<IDetailCustomization> FVertexColorPaintingSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FVertexColorPaintingSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает MakeShareable(new FVertexColorPaintingSettingsCustomization)
```

<a id="sym-475040"></a>

## FVertexColorPaintingSettingsCustomization::CustomizeDetails

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 343 · function

```
void FVertexColorPaintingSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 343–388

```
345 Вызывает FMeshPaintingSettingsCustomization::CustomizeDetails(DetailLayout)
346 Вызывает FVertexPaintingSettingsCustomization::CustomizeDetails(DetailLayout)
348 Объявляет — IDetailCategoryBuilder& ColorCategory = DetailLayout.EditCategory(TEXT("ColorPainting"));
349 Вызывает ColorCategory.SetSortOrder(1)
350 Объявляет — IDetailCategoryBuilder& BrushCategory = DetailLayout.EditCategory(TEXT("Brush"));
351 Вызывает BrushCategory.SetSortOrder(2)
354 Объявляет — TSharedRef<IPropertyHandle> RedChannel = DetailLayout.GetProperty("bWriteRed", UMeshVertexColorPaintingToolProperties::StaticClass());
355 Вызывает RedChannel->MarkHiddenByCustomization()
356 Объявляет — TSharedRef<IPropertyHandle> GreenChannel = DetailLayout.GetProperty("bWriteGreen", UMeshVertexColorPaintingToolProperties::StaticClass());
357 Вызывает GreenChannel->MarkHiddenByCustomization()
358 Объявляет — TSharedRef<IPropertyHandle> BlueChannel = DetailLayout.GetProperty("bWriteBlue", UMeshVertexColorPaintingToolProperties::StaticClass());
359 Вызывает BlueChannel->MarkHiddenByCustomization()
360 Объявляет — TSharedRef<IPropertyHandle> AlphaChannel = DetailLayout.GetProperty("bWriteAlpha", UMeshVertexColorPaintingToolProperties::StaticClass());
361 Вызывает AlphaChannel->MarkHiddenByCustomization()
362 Объявляет — TArray<TSharedRef<IPropertyHandle>> Channels = { RedChannel, GreenChannel, BlueChannel, AlphaChannel };
363 Объявляет — TSharedPtr<SHorizontalBox> ChannelsWidget;
365 Операция — ColorCategory.AddCustomRow(NSLOCTEXT("VertexPaintSettings", "ChannelLabel", "Channels")) .NameContent() [ SNew(STextBlock) .Text(NSLOCTEXT("VertexPaintSettings", "ChannelsLabel", "Channels")) .ToolTipText(NSLOCTEXT("VertexPaintSettings", "ChannelsToolTip", "Colors Channels which should be influenced during Painting.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(250.0f) [ SAssignNew(ChannelsWidget, SHorizontalBox) ]
379 Перебор — for (TSharedRef<IPropertyHandle> Channel : Channels)
381   Операция — ChannelsWidget->AddSlot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ CreateColorChannelWidget(Channel) ]
```

<a id="sym-475041"></a>

## FVertexWeightPaintingSettingsCustomization::MakeInstance

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 391 · function

```
TSharedRef<IDetailCustomization> FVertexWeightPaintingSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FVertexWeightPaintingSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает MakeShareable(new FVertexWeightPaintingSettingsCustomization)
```

<a id="sym-475042"></a>

## FVertexWeightPaintingSettingsCustomization::CustomizeDetails

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 396 · function

```
void FVertexWeightPaintingSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 396–423

```
398 Вызывает FVertexPaintingSettingsCustomization::CustomizeDetails(DetailLayout)
400 Объявляет — IDetailCategoryBuilder& WeightCategory = DetailLayout.EditCategory(TEXT("WeightPainting"));
401 Вызывает WeightCategory.SetSortOrder(1)
402 Объявляет — IDetailCategoryBuilder& BrushCategory = DetailLayout.EditCategory(TEXT("Brush"));
403 Вызывает BrushCategory.SetSortOrder(2)
406 Объявляет — TSharedRef<IPropertyHandle> PaintColor = DetailLayout.GetProperty("PaintColor", UMeshPaintingToolProperties::StaticClass());
407 Вызывает PaintColor->MarkHiddenByCustomization()
408 Объявляет — TSharedRef<IPropertyHandle> EraseColor = DetailLayout.GetProperty("EraseColor", UMeshPaintingToolProperties::StaticClass());
409 Вызывает EraseColor->MarkHiddenByCustomization()
411 Объявляет — TSharedRef<IPropertyHandle> WeightTypeProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UMeshVertexWeightPaintingToolProperties, TextureWeightType));
412 Объявляет — TSharedRef<IPropertyHandle> PaintWeightProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UMeshVertexWeightPaintingToolProperties, PaintTextureWeightIndex));
413 Объявляет — TSharedRef<IPropertyHandle> EraseWeightProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UMeshVertexWeightPaintingToolProperties, EraseTextureWeightIndex));
415 Вызывает WeightTypeProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateRaw(this, &FVertexWeightPaintingSettingsCustomization::OnTextureWeightTypeChanged, WeightTypeProperty, PaintWeightProperty, EraseWeightProperty))
417 Объявляет — static FText RestrictReason = NSLOCTEXT("VertexPaintSettings", "TextureIndexRestriction", "Unable to paint this Texture, change Texture Weight Type");
418 Записывает в BlendPaintEnumRestriction значение MakeShareable(new FPropertyRestriction(RestrictReason))
419 Вызывает PaintWeightProperty->AddRestriction(BlendPaintEnumRestriction.ToSharedRef())
420 Вызывает EraseWeightProperty->AddRestriction(BlendPaintEnumRestriction.ToSharedRef())
422 Вызывает OnTextureWeightTypeChanged(WeightTypeProperty, PaintWeightProperty, EraseWeightProperty)
```

<a id="sym-475043"></a>

## FVertexWeightPaintingSettingsCustomization::OnTextureWeightTypeChanged

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 425 · function

```
void FVertexWeightPaintingSettingsCustomization::OnTextureWeightTypeChanged(TSharedRef<IPropertyHandle> WeightTypeProperty,TSharedRef<IPropertyHandle> PaintWeightProperty,TSharedRef<IPropertyHandle> EraseWeightProperty)
```

AST · строки 425–450

```
427 Объявляет — UEnum* ImportTypeEnum = StaticEnum<EMeshPaintTextureIndex>();
428 Объявляет — uint8 EnumValue = 0;
429 Вызывает WeightTypeProperty->GetValue(EnumValue)
431 Вызывает BlendPaintEnumRestriction->RemoveAll()
432 Цикл — for (uint8 EnumIndex = 0; EnumIndex < (ImportTypeEnum->GetMaxEnumValue() + 1); ++EnumIndex)
434   Если ((EnumIndex + 1) > EnumValue)
436     Объявляет — FString EnumName = ImportTypeEnum->GetNameByValue(EnumIndex).ToString();
437     Вызывает EnumName.RemoveFromStart("EMeshPaintTextureIndex::")
438     Вызывает BlendPaintEnumRestriction->AddDisabledValue(EnumName)
442 Объявляет — uint8 Value = 0;
443 Вызывает PaintWeightProperty->GetValue(Value)
444 Записывает в Value значение FMath::Clamp<uint8>(Value, 0, EnumValue - 1)
445 Вызывает PaintWeightProperty->SetValue(Value)
447 Вызывает EraseWeightProperty->GetValue(Value)
448 Записывает в Value значение FMath::Clamp<uint8>(Value, 0, EnumValue - 1)
449 Вызывает EraseWeightProperty->SetValue(Value)
```

<a id="sym-475044"></a>

## FTexturePaintingSettingsCustomization::MakeInstance

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 453 · function

```
TSharedRef<IDetailCustomization> FTexturePaintingSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FTexturePaintingSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–456

```
455 Возвращает MakeShareable(new FTexturePaintingSettingsCustomization)
```

<a id="sym-475045"></a>

## FTexturePaintingSettingsCustomization::CustomizeDetails

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 458 · function

```
void FTexturePaintingSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 458–503

```
460 Вызывает FMeshPaintingSettingsCustomization::CustomizeDetails(DetailLayout)
462 Объявляет — IDetailCategoryBuilder& ColorCategory = DetailLayout.EditCategory(TEXT("ColorPainting"));
463 Вызывает ColorCategory.SetSortOrder(1)
464 Объявляет — IDetailCategoryBuilder& BrushCategory = DetailLayout.EditCategory(TEXT("Brush"));
465 Вызывает BrushCategory.SetSortOrder(2)
466 Объявляет — IDetailCategoryBuilder& TextureCategory = DetailLayout.EditCategory(TEXT("TexturePainting"));
467 Вызывает TextureCategory.SetSortOrder(4)
469 Объявляет — TSharedRef<IPropertyHandle> RedChannel = DetailLayout.GetProperty("bWriteRed", UMeshTexturePaintingToolProperties::StaticClass());
470 Вызывает RedChannel->MarkHiddenByCustomization()
471 Объявляет — TSharedRef<IPropertyHandle> GreenChannel = DetailLayout.GetProperty("bWriteGreen", UMeshTexturePaintingToolProperties::StaticClass());
472 Вызывает GreenChannel->MarkHiddenByCustomization()
473 Объявляет — TSharedRef<IPropertyHandle> BlueChannel = DetailLayout.GetProperty("bWriteBlue", UMeshTexturePaintingToolProperties::StaticClass());
474 Вызывает BlueChannel->MarkHiddenByCustomization()
475 Объявляет — TSharedRef<IPropertyHandle> AlphaChannel = DetailLayout.GetProperty("bWriteAlpha", UMeshTexturePaintingToolProperties::StaticClass());
476 Вызывает AlphaChannel->MarkHiddenByCustomization()
477 Объявляет — TArray<TSharedRef<IPropertyHandle>> Channels = { RedChannel, GreenChannel, BlueChannel, AlphaChannel };
478 Объявляет — TSharedPtr<SHorizontalBox> ChannelsWidget;
480 Операция — ColorCategory.AddCustomRow(NSLOCTEXT("VertexPaintSettings", "ChannelLabel", "Channels")) .NameContent() [ SNew(STextBlock) .Text(NSLOCTEXT("VertexPaintSettings", "ChannelsLabel", "Channels")) .ToolTipText(NSLOCTEXT("VertexPaintSettings", "ChannelsToolTip", "Colors Channels which should be influenced during Painting.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(250.0f) [ SAssignNew(ChannelsWidget, SHorizontalBox) ]
494 Перебор — for (TSharedRef<IPropertyHandle> Channel : Channels)
496   Операция — ChannelsWidget->AddSlot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ CreateColorChannelWidget(Channel) ]
```

<a id="sym-475046"></a>

## FTextureColorPaintingSettingsCustomization::MakeInstance

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 506 · function

```
TSharedRef<IDetailCustomization> FTextureColorPaintingSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FTextureColorPaintingSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 506–509

```
508 Возвращает MakeShareable(new FTextureColorPaintingSettingsCustomization)
```

<a id="sym-475047"></a>

## FTextureColorPaintingSettingsCustomization::CustomizeDetails

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 511 · function

```
void FTextureColorPaintingSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

Передаёт управление FTexturePaintingSettingsCustomization::CustomizeDetails с аргументами DetailLayout. Сам вызов записан как отдельная инструкция.

AST · строки 511–514

```
513 Вызывает FTexturePaintingSettingsCustomization::CustomizeDetails(DetailLayout)
```

<a id="sym-475048"></a>

## FTextureAssetPaintingSettingsCustomization::MakeInstance

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 517 · function

```
TSharedRef<IDetailCustomization> FTextureAssetPaintingSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FTextureAssetPaintingSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 517–520

```
519 Возвращает MakeShareable(new FTextureAssetPaintingSettingsCustomization)
```

<a id="sym-475049"></a>

## FTextureAssetPaintingSettingsCustomization::CustomizeDetails

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 522 · function

```
void FTextureAssetPaintingSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 522–619

```
524 Вызывает FTexturePaintingSettingsCustomization::CustomizeDetails(DetailLayout)
526 Объявляет — IDetailCategoryBuilder& WorldChannelCategory = DetailLayout.EditCategory(TEXT("WorldChannels"));
527 Вызывает WorldChannelCategory.SetSortOrder(3)
528 Объявляет — IDetailCategoryBuilder& TextureCategory = DetailLayout.EditCategory(TEXT("TexturePainting"));
529 Вызывает TextureCategory.SetSortOrder(4)
531 Объявляет — TSharedRef<IPropertyHandle> UVChannel = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UMeshTextureAssetPaintingToolProperties, UVChannel));
532 Операция — DetailLayout.EditDefaultProperty(UVChannel)->CustomWidget() .NameContent() [ UVChannel->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SNumericEntryBox<int32>) .Font(IDetailLayoutBuilder::GetDetailFont()) .AllowSpin(true) .Value_Lambda([]() -> int32 { return UMeshPaintMode::GetTextureAssetToolProperties() ? UMeshPaintMode::GetTextureAssetToolProperties()->UVChannel : 0; }) .MinValue(0) .MaxValue_Lambda([]() -> int32 { return FMath::Max(0, GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->GetMinMaxUVChannelsToPaint()[1] - 1); }) .OnValueChanged(SNumericEntryBox<int32>::FOnValueChanged::CreateLambda([=](int32 Value) { if (UMeshPaintMode::GetTextureAssetToolProperties()) { UMeshPaintMode::GetTextureAssetToolProperties()->UVChannel = Value; } })) .OnValueCommitted(SNumericEntryBox<int32>::FOnValueCommitted::CreateLambda([](int32 Value, ETextCommit::Type CommitType) { if (UMeshPaintMode::GetTextureAssetToolProperties()) { UMeshPaintMode::GetTextureAssetToolProperties()->UVChannel = Value; } })) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("Icons.Warning")) .ColorAndOpacity(FLinearColor::Yellow) .Visibility_Lambda([this]() { const int32 UVChannel = UMeshPaintMode::GetTextureAssetToolProperties() ? UMeshPaintMode::GetTextureAssetToolProperties()->UVChannel : 0; const int32 NumSafeUVChannels = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->GetMinMaxUVChannelsToPaint()[0]; const bool bIsSafe = UVChannel < NumSafeUVChannels; return bIsSafe ? EVisibility::Hidden : EVisibility::Visible; }) .ToolTipText_Lambda([this]() { return LOCTEXT("UVChannelWarning", "Some selected components do not support the selected UV channel.\nThey will not receive painting."); }) ] ]
591 Объявляет — TSharedRef<IPropertyHandle> TextureProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UMeshTextureAssetPaintingToolProperties, PaintTexture));
592 Вызывает TextureProperty->MarkHiddenByCustomization()
594 Объявляет — TSharedPtr<SHorizontalBox> TextureWidget;
595 Объявляет — FDetailWidgetRow& Row = TextureCategory.AddCustomRow(NSLOCTEXT("TexturePaintSetting", "TextureSearchString", "Texture")) .NameContent() [ SNew(STextBlock) .Text(NSLOCTEXT("TexturePaintSettings", "PaintTextureLabel", "Paint Texture")) .ToolTipText(NSLOCTEXT("TexturePaintSettings", "PaintTextureToolTip", "Texture to Apply Painting to.")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(250.0f) [ SAssignNew(TextureWidget, SHorizontalBox) ];
610 Операция — TextureWidget->AddSlot() [ SNew(SObjectPropertyEntryBox) .PropertyHandle(TextureProperty) .AllowedClass(UTexture2D::StaticClass()) .OnShouldFilterAsset(FOnShouldFilterAsset::CreateUObject(Cast<UMeshTextureAssetPaintingTool>(UMeshPaintMode::GetMeshPaintMode()->GetToolManager()->GetActiveTool(EToolSide::Left)), &UMeshTextureAssetPaintingTool::ShouldFilterTextureAsset)) .DisplayUseSelected(false) .ThumbnailPool(DetailLayout.GetThumbnailPool()) ]
```

<a id="sym-475050"></a>

## FTextureAssetPaintingSettingsCustomization::CustomizeDetails::__anona143fef91002

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 547 · function

```
int32 FTextureAssetPaintingSettingsCustomization::CustomizeDetails::__anona143fef91002()
```

Лямбда AST · строки 547–549

```
546 Захват лямбды — []
548 Возвращает UMeshPaintMode::GetTextureAssetToolProperties() ? UMeshPaintMode::GetTextureAssetToolProperties()->UVChannel : 0
```

<a id="sym-475051"></a>

## FTextureAssetPaintingSettingsCustomization::CustomizeDetails::__anona143fef91102

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 552 · function

```
int32 FTextureAssetPaintingSettingsCustomization::CustomizeDetails::__anona143fef91102()
```

Лямбда AST · строки 552–554

```
551 Захват лямбды — []
553 Возвращает FMath::Max(0, GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->GetMinMaxUVChannelsToPaint()[1] - 1)
```

<a id="sym-475052"></a>

## FTextureAssetPaintingSettingsCustomization::CustomizeDetails::__anona143fef91202

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 556 · function

```
FTextureAssetPaintingSettingsCustomization::CustomizeDetails::__anona143fef91202(int32 Value)
```

Лямбда AST · строки 556–561

```
555 Захват лямбды — [=]
557 Если (UMeshPaintMode::GetTextureAssetToolProperties())
559   Записывает в UMeshPaintMode::GetTextureAssetToolProperties()->UVChannel значение Value
```

<a id="sym-475053"></a>

## FTextureAssetPaintingSettingsCustomization::CustomizeDetails::__anona143fef91302

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 563 · function

```
FTextureAssetPaintingSettingsCustomization::CustomizeDetails::__anona143fef91302(int32 Value, ETextCommit::Type CommitType)
```

Лямбда AST · строки 563–568

```
562 Захват лямбды — []
564 Если (UMeshPaintMode::GetTextureAssetToolProperties())
566   Записывает в UMeshPaintMode::GetTextureAssetToolProperties()->UVChannel значение Value
```

<a id="sym-475054"></a>

## FTextureAssetPaintingSettingsCustomization::CustomizeDetails::__anona143fef91402

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 578 · function

```
FTextureAssetPaintingSettingsCustomization::CustomizeDetails::__anona143fef91402()
```

Лямбда AST · строки 578–583

```
577 Захват лямбды — [this]
579 Объявляет — const int32 UVChannel = UMeshPaintMode::GetTextureAssetToolProperties() ? UMeshPaintMode::GetTextureAssetToolProperties()->UVChannel : 0;
580 Объявляет — const int32 NumSafeUVChannels = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->GetMinMaxUVChannelsToPaint()[0];
581 Объявляет — const bool bIsSafe = UVChannel < NumSafeUVChannels;
582 Возвращает bIsSafe ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-475055"></a>

## FTextureAssetPaintingSettingsCustomization::CustomizeDetails::__anona143fef91502

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.cpp, строка 585 · function

```
FTextureAssetPaintingSettingsCustomization::CustomizeDetails::__anona143fef91502()
```

Лямбда AST · строки 585–587

```
584 Захват лямбды — [this]
586 Возвращает LOCTEXT("UVChannelWarning", "Some selected components do not support the selected UV channel.\nThey will not receive painting.")
```

<a id="sym-475056"></a>

## FMeshPaintModeSettingsCustomization::MakeInstance

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FMeshPaintModeSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0476.md#sym-475017)

<a id="sym-475057"></a>

## FMeshPaintModeSettingsCustomization::CustomizeDetails

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.h, строка 17 · prototype

```
void FMeshPaintModeSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0476.md#sym-475018)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-475058"></a>

## FMeshPaintingSettingsCustomization::MakeInstance

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.h, строка 23 · prototype

```
TSharedRef<IDetailCustomization> FMeshPaintingSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0476.md#sym-475024)

<a id="sym-475059"></a>

## FMeshPaintingSettingsCustomization::CustomizeDetails

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.h, строка 26 · prototype

```
void FMeshPaintingSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0476.md#sym-475025)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-475060"></a>

## FMeshPaintingSettingsCustomization::OnSwapColorsClicked

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.h, строка 29 · prototype

```
FReply FMeshPaintingSettingsCustomization::OnSwapColorsClicked(TSharedRef<IPropertyHandle> PaintColor,TSharedRef<IPropertyHandle> EraseColor)
```

[Разбор связанной реализации](symbols-0476.md#sym-475026)

<a id="sym-475061"></a>

## FVertexPaintingSettingsCustomization::MakeInstance

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.h, строка 35 · prototype

```
TSharedRef<IDetailCustomization> FVertexPaintingSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0476.md#sym-475027)

<a id="sym-475062"></a>

## FVertexPaintingSettingsCustomization::CustomizeDetails

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.h, строка 38 · prototype

```
void FVertexPaintingSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0476.md#sym-475028)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-475063"></a>

## FVertexColorPaintingSettingsCustomization::MakeInstance

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.h, строка 44 · prototype

```
TSharedRef<IDetailCustomization> FVertexColorPaintingSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0476.md#sym-475039)

<a id="sym-475064"></a>

## FVertexColorPaintingSettingsCustomization::CustomizeDetails

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.h, строка 47 · prototype

```
void FVertexColorPaintingSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0476.md#sym-475040)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-475065"></a>

## FVertexWeightPaintingSettingsCustomization::MakeInstance

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.h, строка 53 · prototype

```
TSharedRef<IDetailCustomization> FVertexWeightPaintingSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0476.md#sym-475041)

<a id="sym-475066"></a>

## FVertexWeightPaintingSettingsCustomization::CustomizeDetails

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.h, строка 56 · prototype

```
void FVertexWeightPaintingSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0476.md#sym-475042)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-475067"></a>

## FVertexWeightPaintingSettingsCustomization::OnTextureWeightTypeChanged

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.h, строка 63 · prototype

```
void FVertexWeightPaintingSettingsCustomization::OnTextureWeightTypeChanged(TSharedRef<IPropertyHandle> WeightTypeProperty,TSharedRef<IPropertyHandle> PaintWeightProperty,TSharedRef<IPropertyHandle> EraseWeightProperty)
```

[Разбор связанной реализации](symbols-0476.md#sym-475043)

Комментарий исходника

```
Callback for when texture weight type changed so we can update restrictions
```

<a id="sym-475068"></a>

## FTexturePaintingSettingsCustomization::MakeInstance

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.h, строка 69 · prototype

```
TSharedRef<IDetailCustomization> FTexturePaintingSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0476.md#sym-475044)

<a id="sym-475069"></a>

## FTexturePaintingSettingsCustomization::CustomizeDetails

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.h, строка 72 · prototype

```
void FTexturePaintingSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0476.md#sym-475045)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-475070"></a>

## FTextureColorPaintingSettingsCustomization::MakeInstance

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.h, строка 78 · prototype

```
TSharedRef<IDetailCustomization> FTextureColorPaintingSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0476.md#sym-475046)

<a id="sym-475071"></a>

## FTextureColorPaintingSettingsCustomization::CustomizeDetails

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.h, строка 81 · prototype

```
void FTextureColorPaintingSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0476.md#sym-475047)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-475072"></a>

## FTextureAssetPaintingSettingsCustomization::MakeInstance

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.h, строка 87 · prototype

```
TSharedRef<IDetailCustomization> FTextureAssetPaintingSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0476.md#sym-475048)

<a id="sym-475073"></a>

## FTextureAssetPaintingSettingsCustomization::CustomizeDetails

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/BrushSettingsCustomization.h, строка 90 · prototype

```
void FTextureAssetPaintingSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0476.md#sym-475049)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-475074"></a>

## SImportVertexColorOptionsWindow::Construct

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptions.cpp, строка 21 · function

```
void SImportVertexColorOptionsWindow::Construct(const FArguments & InArgs)
```

AST · строки 21–109

```
23 Записывает в WidgetWindow значение InArgs._WidgetWindow
25 Записывает в Options значение GetMutableDefault<UImportVertexColorOptions>()
26 Записывает в Options->LODIndex значение 0
27 Записывает в Options->UVIndex значение 0
30 Объявляет — const int32 NumLODs = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->GetNumberOfLODs(InArgs._Component);
31 Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
33   Вызывает Options->LODToMaxUVMap.Add(LODIndex, GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->GetNumberOfUVs(InArgs._Component, LODIndex) - 1 )
35 Записывает в Options->NumLODs значение NumLODs
37 Записывает в Options->bCanImportToInstance значение InArgs._Component->IsA<UStaticMeshComponent>()
39 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
40 Объявляет — FDetailsViewArgs DetailsViewArgs;
41 Записывает в DetailsViewArgs.bAllowSearch значение false
42 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
43 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
44 Вызывает DetailsView->SetObject(Options)
46 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.LabelFont")) .Text(LOCTEXT("Import_CurrentFileTitle", "Current File: ")) ] + SHorizontalBox::Slot() .Padding(5, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.InfoFont")) .Text(InArgs._FullPath) ] ] ] + SVerticalBox::Slot() .Padding(2) .MaxHeight(500.0f) [ DetailsView->AsShared() ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(2) [ SNew(SUniformGridPanel) .SlotPadding(2) + SUniformGridPanel::Slot(0, 0) [ SAssignNew(ImportButton, SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("VertexColorOptionWindow_Import", "Import")) .OnClicked(this, &SImportVertexColorOptionsWindow::OnImport) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("VertexColorOptionWindow_Cancel", "Cancel")) .ToolTipText(LOCTEXT("VertexColorOptionWindow_Cancel_ToolTip", "Cancels importing Vertex Colors")) .OnClicked(this, &SImportVertexColorOptionsWindow::OnCancel) ] ] ]
```

<a id="sym-475075"></a>

## UImportVertexColorOptions::UImportVertexColorOptions

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptions.h, строка 17 · function

```
UImportVertexColorOptions::UImportVertexColorOptions()
```

AST · строки 17–17

```
17 Инициализирует — : UVIndex(0), LODIndex(0), bRed(true), bBlue(true), bGreen(true), bAlpha(true), bImportToInstance(true), NumLODs(0), bCanImportToInstance(false)
17 Пустое тело функции.
```

<a id="sym-475076"></a>

## UImportVertexColorOptions::CreateColorMask

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptions.h, строка 53 · function

```
FColor UImportVertexColorOptions::CreateColorMask() const
```

AST · строки 53–62

```
55 Объявляет — FColor Mask = FColor::Black;
56 Записывает в Mask.R значение bRed ? 255 : 0
57 Записывает в Mask.B значение bBlue ? 255 : 0
58 Записывает в Mask.G значение bGreen ? 255 : 0
59 Записывает в Mask.A значение bAlpha ? 255 : 0
61 Возвращает Mask
```

<a id="sym-475077"></a>

## SImportVertexColorOptionsWindow::SLATE_BEGIN_ARGS

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptions.h, строка 71 · function

```
SImportVertexColorOptionsWindow::SLATE_BEGIN_ARGS(SImportVertexColorOptionsWindow)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-475078"></a>

## SImportVertexColorOptionsWindow::Construct

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptions.h, строка 78 · prototype

```
void SImportVertexColorOptionsWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0476.md#sym-475074)

<a id="sym-475079"></a>

## SImportVertexColorOptionsWindow::SupportsKeyboardFocus

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptions.h, строка 79 · function

```
bool SImportVertexColorOptionsWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–79

```
79 Возвращает true
```

<a id="sym-475080"></a>

## SImportVertexColorOptionsWindow::OnImport

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptions.h, строка 81 · function

```
FReply SImportVertexColorOptionsWindow::OnImport()
```

AST · строки 81–89

```
83 Записывает в bShouldImport значение true
84 Если (WidgetWindow.IsValid())
86   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
88 Возвращает FReply::Handled()
```

<a id="sym-475081"></a>

## SImportVertexColorOptionsWindow::OnCancel

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptions.h, строка 91 · function

```
FReply SImportVertexColorOptionsWindow::OnCancel()
```

AST · строки 91–99

```
93 Записывает в bShouldImport значение false
94 Если (WidgetWindow.IsValid())
96   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
98 Возвращает FReply::Handled()
```

<a id="sym-475082"></a>

## SImportVertexColorOptionsWindow::OnKeyDown

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptions.h, строка 101 · function

```
FReply SImportVertexColorOptionsWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 101–109

```
103 Если (InKeyEvent.GetKey() == EKeys::Escape)
105   Возвращает OnCancel()
108 Возвращает FReply::Unhandled()
```

<a id="sym-475083"></a>

## SImportVertexColorOptionsWindow::ShouldImport

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptions.h, строка 111 · function

```
bool SImportVertexColorOptionsWindow::ShouldImport() const
```

AST · строки 111–114

```
113 Возвращает bShouldImport
```

<a id="sym-475084"></a>

## SImportVertexColorOptionsWindow::GetOptions

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptions.h, строка 116 · function

```
UImportVertexColorOptions * SImportVertexColorOptionsWindow::GetOptions() const
```

AST · строки 116–119

```
118 Возвращает Options
```

<a id="sym-475085"></a>

## SImportVertexColorOptionsWindow::SImportVertexColorOptionsWindow

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptions.h, строка 121 · function

```
SImportVertexColorOptionsWindow::SImportVertexColorOptionsWindow()
```

AST · строки 121–122

```
122 Пустое тело функции.
```

<a id="sym-475086"></a>

## FImportVertexColorOptionsCustomization::CustomizeDetails

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptionsCustomization.cpp, строка 12 · function

```
void FImportVertexColorOptionsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 12–114

```
14 Объявляет — UImportVertexColorOptions* Options = GetMutableDefault<UImportVertexColorOptions>();
16 Объявляет — const FName CategoryName = "Options";
17 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(CategoryName);
20 Объявляет — TSharedRef<IPropertyHandle> UVProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UImportVertexColorOptions, UVIndex));
21 Объявляет — TSharedRef<IPropertyHandle> LODProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UImportVertexColorOptions, LODIndex));
22 Объявляет — TSharedRef<IPropertyHandle> InstanceImportProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UImportVertexColorOptions, bImportToInstance));
25 Вызывает DetailBuilder.HideProperty(UVProperty)
26 Вызывает DetailBuilder.HideProperty(LODProperty)
27 Вызывает DetailBuilder.HideProperty(InstanceImportProperty)
30 Операция — CategoryBuilder.AddCustomRow(LOCTEXT("LODPropertyLabel", "LOD Index")) .NameContent() [ LODProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SNumericEntryBox<int32>) .AllowSpin(true) .MinValue(0) .Value_Lambda([=]() -> int32 { return Options->LODIndex; }) .MaxValue_Lambda([=]() -> int32 { return Options->NumLODs - 1; }) .MinSliderValue(0) .MaxSliderValue_Lambda([=]() -> int32 { return Options->NumLODs - 1; }) .OnValueChanged(SNumericEntryBox<int32>::FOnValueChanged::CreateLambda([=](int32 Value) { Options->LODIndex = Value; Options->UVIndex = FMath::Min(Options->UVIndex, Options->LODToMaxUVMap.FindChecked(Value)); })) .OnValueCommitted(SNumericEntryBox<int32>::FOnValueCommitted::CreateLambda([=](int32 Value, ETextCommit::Type CommitType) { Options->LODIndex = Value; // Ensure that UV index is always valid for the given LOD Options->UVIndex = FMath::Min(Options->UVIndex, Options->LODToMaxUVMap.FindChecked(Value)); })) ]
58 Операция — CategoryBuilder.AddCustomRow(LOCTEXT("UVPropertyLabel", "UV Index")) .NameContent() [ UVProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SNumericEntryBox<int32>) .AllowSpin(true) .MinValue(0) .Value_Lambda([=]() -> int32 { return Options->UVIndex; }) .MinSliderValue(0) .MaxSliderValue_Lambda([=]() -> int32 { return Options->LODToMaxUVMap.FindChecked(Options->LODIndex); }) .MaxValue_Lambda([=]() -> int32 { return Options->LODToMaxUVMap.FindChecked(Options->LODIndex); }) .OnValueChanged(SNumericEntryBox<int32>::FOnValueChanged::CreateLambda([=](int32 Value) { Options->UVIndex = Value; })) .OnValueCommitted(SNumericEntryBox<int32>::FOnValueCommitted::CreateLambda([=](int32 Value, ETextCommit::Type CommitType) { Options->UVIndex = Value; })) ]
77 Объявляет — TSharedRef<IPropertyHandle> RedChannel = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UImportVertexColorOptions, bRed));
78 Объявляет — TSharedRef<IPropertyHandle> GreenChannel = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UImportVertexColorOptions, bGreen));
79 Объявляет — TSharedRef<IPropertyHandle> BlueChannel = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UImportVertexColorOptions, bBlue));
80 Объявляет — TSharedRef<IPropertyHandle> AlphaChannel = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UImportVertexColorOptions, bAlpha));
81 Объявляет — TArray<TSharedRef<IPropertyHandle>> Channels = { RedChannel, GreenChannel, BlueChannel, AlphaChannel };
82 Объявляет — TSharedPtr<SHorizontalBox> ChannelsWidget;
84 Операция — CategoryBuilder.AddCustomRow(LOCTEXT("ChannelLabel", "Channels")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT( "ChannelsLabel", "Channels")) .ToolTipText(LOCTEXT( "ChannelsToolTip", "Colors Channels which should be Imported.")) .Font(DetailBuilder.GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(250.0f) [ SAssignNew(ChannelsWidget, SHorizontalBox) ]
98 Перебор — for (TSharedRef<IPropertyHandle> Channel : Channels)
100   Вызывает DetailBuilder.HideProperty(Channel)
101   Операция — ChannelsWidget->AddSlot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ CreateColorChannelWidget(Channel) ]
110 Если (Options->bCanImportToInstance)
112   Вызывает CategoryBuilder.AddProperty(InstanceImportProperty, EPropertyLocation::Common)
```

<a id="sym-475087"></a>

## FImportVertexColorOptionsCustomization::CustomizeDetails::__anon0678aae80102

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptionsCustomization.cpp, строка 40 · function

```
int32 FImportVertexColorOptionsCustomization::CustomizeDetails::__anon0678aae80102()
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — [=]
40 Возвращает Options->LODIndex
```

<a id="sym-475088"></a>

## FImportVertexColorOptionsCustomization::CustomizeDetails::__anon0678aae80202

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptionsCustomization.cpp, строка 41 · function

```
int32 FImportVertexColorOptionsCustomization::CustomizeDetails::__anon0678aae80202()
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — [=]
41 Возвращает Options->NumLODs - 1
```

<a id="sym-475089"></a>

## FImportVertexColorOptionsCustomization::CustomizeDetails::__anon0678aae80302

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptionsCustomization.cpp, строка 43 · function

```
int32 FImportVertexColorOptionsCustomization::CustomizeDetails::__anon0678aae80302()
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — [=]
43 Возвращает Options->NumLODs - 1
```

<a id="sym-475090"></a>

## FImportVertexColorOptionsCustomization::CustomizeDetails::__anon0678aae80402

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptionsCustomization.cpp, строка 45 · function

```
FImportVertexColorOptionsCustomization::CustomizeDetails::__anon0678aae80402(int32 Value)
```

Лямбда AST · строки 45–48

```
44 Захват лямбды — [=]
46 Записывает в Options->LODIndex значение Value
47 Записывает в Options->UVIndex значение FMath::Min(Options->UVIndex, Options->LODToMaxUVMap.FindChecked(Value))
```

<a id="sym-475091"></a>

## FImportVertexColorOptionsCustomization::CustomizeDetails::__anon0678aae80502

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptionsCustomization.cpp, строка 50 · function

```
FImportVertexColorOptionsCustomization::CustomizeDetails::__anon0678aae80502(int32 Value, ETextCommit::Type CommitType)
```

Лямбда AST · строки 50–54

```
49 Захват лямбды — [=]
51 Записывает в Options->LODIndex значение Value
53 Записывает в Options->UVIndex значение FMath::Min(Options->UVIndex, Options->LODToMaxUVMap.FindChecked(Value))
```

<a id="sym-475092"></a>

## FImportVertexColorOptionsCustomization::CustomizeDetails::__anon0678aae80602

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptionsCustomization.cpp, строка 68 · function

```
int32 FImportVertexColorOptionsCustomization::CustomizeDetails::__anon0678aae80602()
```

Лямбда AST · строки 68–68

```
68 Захват лямбды — [=]
68 Возвращает Options->UVIndex
```

<a id="sym-475093"></a>

## FImportVertexColorOptionsCustomization::CustomizeDetails::__anon0678aae80702

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptionsCustomization.cpp, строка 70 · function

```
int32 FImportVertexColorOptionsCustomization::CustomizeDetails::__anon0678aae80702()
```

Лямбда AST · строки 70–70

```
70 Захват лямбды — [=]
70 Возвращает Options->LODToMaxUVMap.FindChecked(Options->LODIndex)
```

<a id="sym-475094"></a>

## FImportVertexColorOptionsCustomization::CustomizeDetails::__anon0678aae80802

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptionsCustomization.cpp, строка 71 · function

```
int32 FImportVertexColorOptionsCustomization::CustomizeDetails::__anon0678aae80802()
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — [=]
71 Возвращает Options->LODToMaxUVMap.FindChecked(Options->LODIndex)
```

<a id="sym-475095"></a>

## FImportVertexColorOptionsCustomization::CustomizeDetails::__anon0678aae80902

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptionsCustomization.cpp, строка 72 · function

```
FImportVertexColorOptionsCustomization::CustomizeDetails::__anon0678aae80902(int32 Value)
```

Лямбда AST · строки 72–72

```
72 Захват лямбды — [=]
72 Записывает в Options->UVIndex значение Value
```

<a id="sym-475096"></a>

## FImportVertexColorOptionsCustomization::CustomizeDetails::__anon0678aae80a02

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptionsCustomization.cpp, строка 73 · function

```
FImportVertexColorOptionsCustomization::CustomizeDetails::__anon0678aae80a02(int32 Value, ETextCommit::Type CommitType)
```

Лямбда AST · строки 73–73

```
73 Захват лямбды — [=]
73 Записывает в Options->UVIndex значение Value
```

<a id="sym-475097"></a>

## FImportVertexColorOptionsCustomization::CreateColorChannelWidget

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptionsCustomization.cpp, строка 116 · function

```
TSharedRef<SHorizontalBox> FImportVertexColorOptionsCustomization::CreateColorChannelWidget(TSharedRef<IPropertyHandle> ChannelProperty)
```

AST · строки 116–132

```
118 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ ChannelProperty->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ ChannelProperty->CreatePropertyNameWidget() ]
```

<a id="sym-475098"></a>

## FImportVertexColorOptionsCustomization::MakeInstance

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptionsCustomization.h, строка 13 · function

```
TSharedRef<IDetailCustomization> FImportVertexColorOptionsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FImportVertexColorOptionsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает MakeShareable(new FImportVertexColorOptionsCustomization)
```

<a id="sym-475099"></a>

## FImportVertexColorOptionsCustomization::CustomizeDetails

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptionsCustomization.h, строка 19 · prototype

```
void FImportVertexColorOptionsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0476.md#sym-475086)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-475100"></a>

## FImportVertexColorOptionsCustomization::CreateColorChannelWidget

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/ImportVertexColorOptionsCustomization.h, строка 21 · prototype

```
TSharedRef<SHorizontalBox> FImportVertexColorOptionsCustomization::CreateColorChannelWidget(TSharedRef<class IPropertyHandle> ChannelProperty)
```

[Разбор связанной реализации](symbols-0476.md#sym-475097)

<a id="sym-475101"></a>

## FMeshPaintEditorModeModule::FMeshPaintEditorModeModule

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintEditorMode.cpp, строка 18 · function

```
FMeshPaintEditorModeModule::FMeshPaintEditorModeModule()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-475102"></a>

## FMeshPaintEditorModeModule::StartupModule

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintEditorMode.cpp, строка 23 · prototype

```
void FMeshPaintEditorModeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0476.md#sym-475114)

Комментарий исходника

```
FModuleInterface overrides
```

<a id="sym-475103"></a>

## FMeshPaintEditorModeModule::ShutdownModule

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintEditorMode.cpp, строка 24 · prototype

```
void FMeshPaintEditorModeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0476.md#sym-475115)

<a id="sym-475104"></a>

## FMeshPaintEditorModeModule::SupportsDynamicReloading

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintEditorMode.cpp, строка 25 · function

```
bool FMeshPaintEditorModeModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–28

```
27 Возвращает true
```

<a id="sym-475105"></a>

## FMeshPaintEditorModeModule::Register

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintEditorMode.cpp, строка 31 · prototype

```
void FMeshPaintEditorModeModule::Register()
```

[Разбор связанной реализации](symbols-0476.md#sym-475112)

<a id="sym-475106"></a>

## FMeshPaintEditorModeModule::OnPostEngineInit

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintEditorMode.cpp, строка 32 · prototype

```
void FMeshPaintEditorModeModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0476.md#sym-475113)

<a id="sym-475107"></a>

## FMeshPaintEditorModeModule::Unregister

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintEditorMode.cpp, строка 33 · prototype

```
void FMeshPaintEditorModeModule::Unregister()
```

[Разбор связанной реализации](symbols-0476.md#sym-475116)

<a id="sym-475108"></a>

## FMeshPaintEditorModeModule::OnMeshPaintModeButtonClicked

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintEditorMode.cpp, строка 35 · prototype

```
void FMeshPaintEditorModeModule::OnMeshPaintModeButtonClicked()
```

[Разбор связанной реализации](symbols-0476.md#sym-475117)

<a id="sym-475109"></a>

## FMeshPaintEditorModeModule::IsMeshPaintModeButtonEnabled

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintEditorMode.cpp, строка 36 · prototype

```
bool FMeshPaintEditorModeModule::IsMeshPaintModeButtonEnabled()
```

[Разбор связанной реализации](symbols-0476.md#sym-475118)

<a id="sym-475110"></a>

## FMeshPaintEditorModeModule::RegisterGeometryAdapterFactory

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintEditorMode.cpp, строка 37 · prototype

```
void FMeshPaintEditorModeModule::RegisterGeometryAdapterFactory(TSharedRef<IMeshPaintComponentAdapterFactory> Factory)
```

[Разбор связанной реализации](symbols-0476.md#sym-475119)

<a id="sym-475111"></a>

## FMeshPaintEditorModeModule::UnregisterGeometryAdapterFactory

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintEditorMode.cpp, строка 38 · prototype

```
void FMeshPaintEditorModeModule::UnregisterGeometryAdapterFactory(TSharedRef<IMeshPaintComponentAdapterFactory> Factory)
```

[Разбор связанной реализации](symbols-0476.md#sym-475120)

<a id="sym-475112"></a>

## FMeshPaintEditorModeModule::Register

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintEditorMode.cpp, строка 41 · function

```
void FMeshPaintEditorModeModule::Register()
```

AST · строки 41–58

```
47 Вызывает RegisterGeometryAdapterFactory(MakeShareable(new FMeshPaintSplineMeshComponentAdapterFactory))
48 Вызывает RegisterGeometryAdapterFactory(MakeShareable(new FMeshPaintStaticMeshComponentAdapterFactory))
49 Вызывает RegisterGeometryAdapterFactory(MakeShareable(new FMeshPaintSkeletalMeshComponentAdapterFactory))
50 Вызывает RegisterGeometryAdapterFactory(MakeShareable(new FMeshPaintGeometryCollectionComponentAdapterFactory))
52 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
53 Вызывает PropertyModule.RegisterCustomClassLayout("MeshPaintModeSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FMeshPaintModeSettingsCustomization::MakeInstance))
54 Вызывает PropertyModule.RegisterCustomClassLayout("MeshVertexColorPaintingToolProperties", FOnGetDetailCustomizationInstance::CreateStatic(&FVertexColorPaintingSettingsCustomization::MakeInstance))
55 Вызывает PropertyModule.RegisterCustomClassLayout("MeshVertexWeightPaintingToolProperties", FOnGetDetailCustomizationInstance::CreateStatic(&FVertexWeightPaintingSettingsCustomization::MakeInstance))
56 Вызывает PropertyModule.RegisterCustomClassLayout("MeshTextureColorPaintingToolProperties", FOnGetDetailCustomizationInstance::CreateStatic(&FTextureColorPaintingSettingsCustomization::MakeInstance))
57 Вызывает PropertyModule.RegisterCustomClassLayout("MeshTextureAssetPaintingToolProperties", FOnGetDetailCustomizationInstance::CreateStatic(&FTextureAssetPaintingSettingsCustomization::MakeInstance))
```

<a id="sym-475113"></a>

## FMeshPaintEditorModeModule::OnPostEngineInit

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintEditorMode.cpp, строка 61 · function

```
void FMeshPaintEditorModeModule::OnPostEngineInit()
```

AST · строки 61–66

```
63 Вызывает Register()
64 Вызывает FMeshPaintingToolActionCommands::RegisterAllToolActions()
65 Вызывает FMeshPaintEditorModeCommands::Register()
```

<a id="sym-475114"></a>

## FMeshPaintEditorModeModule::StartupModule

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintEditorMode.cpp, строка 68 · function

```
void FMeshPaintEditorModeModule::StartupModule()
```

AST · строки 68–71

```
70 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FMeshPaintEditorModeModule::OnPostEngineInit)
```

<a id="sym-475115"></a>

## FMeshPaintEditorModeModule::ShutdownModule

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintEditorMode.cpp, строка 74 · function

```
void FMeshPaintEditorModeModule::ShutdownModule()
```

AST · строки 74–85

```
77 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
79 Вызывает FMeshPaintingToolActionCommands::UnregisterAllToolActions()
80 Вызывает FMeshPaintEditorModeCommands::Unregister()
84 Вызывает Unregister()
```

<a id="sym-475116"></a>

## FMeshPaintEditorModeModule::Unregister

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintEditorMode.cpp, строка 90 · function

```
void FMeshPaintEditorModeModule::Unregister()
```

AST · строки 90–92

```
91 Пустое тело функции.
```

<a id="sym-475117"></a>

## FMeshPaintEditorModeModule::OnMeshPaintModeButtonClicked

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintEditorMode.cpp, строка 95 · function

```
void FMeshPaintEditorModeModule::OnMeshPaintModeButtonClicked()
```

AST · строки 95–101

```
99 Вызывает GLevelEditorModeTools().ActivateMode(GetDefault<UMeshPaintMode>()->GetID())
```

<a id="sym-475118"></a>

## FMeshPaintEditorModeModule::IsMeshPaintModeButtonEnabled

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintEditorMode.cpp, строка 105 · function

```
bool FMeshPaintEditorModeModule::IsMeshPaintModeButtonEnabled()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–108

```
107 Возвращает true
```

<a id="sym-475119"></a>

## FMeshPaintEditorModeModule::RegisterGeometryAdapterFactory

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintEditorMode.cpp, строка 110 · function

```
void FMeshPaintEditorModeModule::RegisterGeometryAdapterFactory(TSharedRef<IMeshPaintComponentAdapterFactory> Factory)
```

Передаёт управление FMeshPaintComponentAdapterFactory::FactoryList.Add с аргументами Factory. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает FMeshPaintComponentAdapterFactory::FactoryList.Add(Factory)
```

<a id="sym-475120"></a>

## FMeshPaintEditorModeModule::UnregisterGeometryAdapterFactory

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintEditorMode.cpp, строка 115 · function

```
void FMeshPaintEditorModeModule::UnregisterGeometryAdapterFactory(TSharedRef<IMeshPaintComponentAdapterFactory> Factory)
```

Передаёт управление FMeshPaintComponentAdapterFactory::FactoryList.Remove с аргументами Factory. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает FMeshPaintComponentAdapterFactory::FactoryList.Remove(Factory)
```

<a id="sym-475121"></a>

## UMeshPaintMode::GetMeshPaintMode

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 55 · function

```
UMeshPaintMode * UMeshPaintMode::GetMeshPaintMode()
```

AST · строки 55–58

```
57 Возвращает Cast<UMeshPaintMode>(GLevelEditorModeTools().GetActiveScriptableMode("MeshPaintMode"))
```

<a id="sym-475122"></a>

## UMeshPaintMode::GetValidPaletteName

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 60 · function

```
FName UMeshPaintMode::GetValidPaletteName(const FName InName)
```

AST · строки 60–70

```
62 Если (InName == UMeshPaintMode::MeshPaintMode_VertexColor || InName == UMeshPaintMode::MeshPaintMode_VertexWeights || InName == UMeshPaintMode::MeshPaintMode_TextureColor || InName == UMeshPaintMode::MeshPaintMode_TextureAsset)
67   Возвращает InName
69 Возвращает UMeshPaintMode::MeshPaintMode_VertexColor
```

<a id="sym-475123"></a>

## GetTypedToolProperties

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 73 · function

```
T * GetTypedToolProperties()
```

AST · строки 73–90

```
75 Объявляет — UMeshPaintMode* MeshPaintMode = UMeshPaintMode::GetMeshPaintMode();
76 Объявляет — UInteractiveToolManager* ToolManager = MeshPaintMode != nullptr ? MeshPaintMode->GetToolManager() : nullptr;
77 Объявляет — UInteractiveTool* Tool = ToolManager != nullptr ? ToolManager->GetActiveTool(EToolSide::Mouse) : nullptr;
78 Если (Tool != nullptr)
80   Объявляет — const TArray<UObject*> PropertyArray = Tool->GetToolProperties();
81   Перебор — for (UObject* Property : PropertyArray)
83     Если (T* FoundProperty = Cast<T>(Property))
85       Возвращает FoundProperty
89 Возвращает nullptr
```

<a id="sym-475124"></a>

## UMeshPaintMode::GetToolProperties

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 92 · function

```
UMeshPaintingToolProperties * UMeshPaintMode::GetToolProperties()
```

AST · строки 92–95

```
94 Возвращает GetTypedToolProperties<UMeshPaintingToolProperties>()
```

<a id="sym-475125"></a>

## UMeshPaintMode::GetVertexToolProperties

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 97 · function

```
UMeshVertexPaintingToolProperties * UMeshPaintMode::GetVertexToolProperties()
```

AST · строки 97–100

```
99 Возвращает GetTypedToolProperties<UMeshVertexPaintingToolProperties>()
```

<a id="sym-475126"></a>

## UMeshPaintMode::GetVertexColorToolProperties

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 102 · function

```
UMeshVertexColorPaintingToolProperties * UMeshPaintMode::GetVertexColorToolProperties()
```

AST · строки 102–105

```
104 Возвращает GetTypedToolProperties<UMeshVertexColorPaintingToolProperties>()
```

<a id="sym-475127"></a>

## UMeshPaintMode::GetVertexWeightToolProperties

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 107 · function

```
UMeshVertexWeightPaintingToolProperties * UMeshPaintMode::GetVertexWeightToolProperties()
```

AST · строки 107–110

```
109 Возвращает GetTypedToolProperties<UMeshVertexWeightPaintingToolProperties>()
```

<a id="sym-475128"></a>

## UMeshPaintMode::GetTextureToolProperties

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 112 · function

```
UMeshTexturePaintingToolProperties * UMeshPaintMode::GetTextureToolProperties()
```

AST · строки 112–115

```
114 Возвращает GetTypedToolProperties<UMeshTexturePaintingToolProperties>()
```

<a id="sym-475129"></a>

## UMeshPaintMode::GetTextureColorToolProperties

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 117 · function

```
UMeshTextureColorPaintingToolProperties * UMeshPaintMode::GetTextureColorToolProperties()
```

AST · строки 117–120

```
119 Возвращает GetTypedToolProperties<UMeshTextureColorPaintingToolProperties>()
```

<a id="sym-475130"></a>

## UMeshPaintMode::GetTextureAssetToolProperties

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 122 · function

```
UMeshTextureAssetPaintingToolProperties * UMeshPaintMode::GetTextureAssetToolProperties()
```

AST · строки 122–125

```
124 Возвращает GetTypedToolProperties<UMeshTextureAssetPaintingToolProperties>()
```

<a id="sym-475131"></a>

## UMeshPaintMode::UMeshPaintMode

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 128 · function

```
UMeshPaintMode::UMeshPaintMode()
```

AST · строки 128–140

```
129 Инициализирует — : Super()
131 Записывает в SettingsClass значение UMeshPaintModeSettings::StaticClass()
133 Записывает в Info значение FEditorModeInfo( FName(TEXT("MeshPaintMode")), LOCTEXT("ModeName", "Mesh Paint"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.MeshPaintMode", "LevelEditor.MeshPaintMode.Small"), true, 600 )
```

<a id="sym-475132"></a>

## UMeshPaintMode::Enter

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 142 · function

```
void UMeshPaintMode::Enter()
```

AST · строки 142–191

```
144 Вызывает Super::Enter()
146 Вызывает GEditor->OnEditorClose().AddUObject(this, &UMeshPaintMode::OnResetViewMode)
147 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddUObject(this, &UMeshPaintMode::OnObjectsReplaced)
148 Записывает в ModeSettings значение Cast<UMeshPaintModeSettings>(SettingsObject)
150 Объявляет — FMeshPaintEditorModeCommands ToolManagerCommands = FMeshPaintEditorModeCommands::Get();
152 Объявляет — UVertexAdapterClickToolBuilder* VertexClickToolBuilder = NewObject<UVertexAdapterClickToolBuilder>(this);
153 Вызывает RegisterTool(ToolManagerCommands.SelectVertex, VertexSelectToolName, VertexClickToolBuilder)
155 Объявляет — UTextureColorAdapterClickToolBuilder* TextureColorClickToolBuilder = NewObject<UTextureColorAdapterClickToolBuilder>(this);
156 Вызывает RegisterTool(ToolManagerCommands.SelectTextureColor, TextureColorSelectToolName, TextureColorClickToolBuilder)
158 Объявляет — UTextureAssetAdapterClickToolBuilder* TextureAssetClickToolBuilder = NewObject<UTextureAssetAdapterClickToolBuilder>(this);
159 Вызывает RegisterTool(ToolManagerCommands.SelectTextureAsset, TextureAssetSelectToolName, TextureAssetClickToolBuilder)
161 Объявляет — UMeshVertexColorPaintingToolBuilder* MeshColorPaintingToolBuilder = NewObject<UMeshVertexColorPaintingToolBuilder>(this);
162 Вызывает RegisterTool(ToolManagerCommands.PaintVertexColor, VertexColorPaintToolName, MeshColorPaintingToolBuilder)
164 Объявляет — UMeshVertexWeightPaintingToolBuilder* WeightPaintingToolBuilder = NewObject<UMeshVertexWeightPaintingToolBuilder>(this);
165 Вызывает RegisterTool(ToolManagerCommands.PaintVertexWeight, VertexWeightPaintToolName, WeightPaintingToolBuilder)
167 Объявляет — UMeshTextureColorPaintingToolBuilder* MeshTextureColorPaintingToolBuilder = NewObject<UMeshTextureColorPaintingToolBuilder>(this);
168 Вызывает RegisterTool(ToolManagerCommands.PaintTextureColor, TextureColorPaintToolName, MeshTextureColorPaintingToolBuilder)
170 Объявляет — UMeshTextureAssetPaintingToolBuilder* TextureAssetPaintingToolBuilder = NewObject<UMeshTextureAssetPaintingToolBuilder>(this);
171 Вызывает RegisterTool(ToolManagerCommands.PaintTextureAsset, TextureAssetPaintToolName, TextureAssetPaintingToolBuilder)
173 Вызывает UpdateSelectedMeshes()
176 Записывает в PaletteChangedHandle значение Toolkit->OnPaletteChanged().AddUObject(this, &UMeshPaintMode::UpdateOnPaletteChange)
179 Вызывает GetToolManager()->ConfigureChangeTrackingMode(EToolChangeTrackingMode::NoChangeTracking)
180 Вызывает Toolkit->SetCurrentPalette(GetValidPaletteName(ModeSettings->DefaultPalette))
184 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>(FName(TEXT("LevelEditor")));
185 Вызывает LevelEditor.OnRedrawLevelEditingViewports().AddUObject(this, &UMeshPaintMode::UpdateOnMaterialChange)
187 Вызывает FAssetCompilingManager::Get().OnAssetPostCompileEvent().AddUObject(this, &UMeshPaintMode::UpdateOnPostCompile)
190 Записывает в CVarDelegateHandle значение IConsoleManager::Get().RegisterConsoleVariableSink_Handle(FConsoleCommandDelegate::CreateLambda([this]{ bRecacheValidForPaint = true; }))
```

<a id="sym-475133"></a>

## UMeshPaintMode::Enter::__anonbcab80590102

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 190 · function

```
UMeshPaintMode::Enter::__anonbcab80590102
```

Лямбда AST · строки 190–190

```
190 Захват лямбды — [this]
190 Записывает в bRecacheValidForPaint значение true
```

<a id="sym-475134"></a>

## UMeshPaintMode::Exit

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 193 · function

```
void UMeshPaintMode::Exit()
```

AST · строки 193–223

```
195 Записывает в ModeSettings->DefaultPalette значение Toolkit->GetCurrentPalette()
197 Вызывает Toolkit->OnPaletteChanged().Remove(PaletteChangedHandle)
198 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
199 Вызывает GEditor->OnEditorClose().RemoveAll(this)
200 Вызывает OnResetViewMode()
202 Объявляет — const FMeshPaintEditorModeCommands& Commands = FMeshPaintEditorModeCommands::Get();
203 Объявляет — const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands();
204 Перебор — for (auto It : Commands.Commands)
206   Перебор — for (const TSharedPtr<const FUICommandInfo> Action : It.Value)
208     Вызывает CommandList->UnmapAction(Action)
212 Вызывает Super::Exit()
214 Вызывает GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->ResetState()
216 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>(FName(TEXT("LevelEditor")));
217 Вызывает LevelEditor.OnRedrawLevelEditingViewports().RemoveAll(this)
219 Вызывает FAssetCompilingManager::Get().OnAssetPostCompileEvent().RemoveAll(this)
221 Вызывает IConsoleManager::Get().UnregisterConsoleVariableSink_Handle(CVarDelegateHandle)
222 Записывает в CVarDelegateHandle значение {}
```

<a id="sym-475135"></a>

## UMeshPaintMode::CreateToolkit

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 225 · function

```
void UMeshPaintMode::CreateToolkit()
```

AST · строки 225–228

```
227 Записывает в Toolkit значение MakeShareable(new FMeshPaintModeToolkit)
```

<a id="sym-475136"></a>

## UMeshPaintMode::Tick

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 230 · function

```
void UMeshPaintMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 230–304

```
232 Если (bRecacheDataSizes)
234   Вызывает UpdateCachedDataSizes()
237 Если (bRecacheValidForPaint)
239   Вызывает GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->UpdatePaintSupportState()
240   Записывает в bRecacheValidForPaint значение false
245 Вызывает EndPaintToolIfNoLongerValid()
249 Объявляет — UInteractiveTool const* ActiveTool = GetToolManager()->GetActiveTool(EToolSide::Mouse);
250 Объявляет — const FString ActiveToolName = GetToolManager()->GetActiveToolName(EToolSide::Mouse);
252 Объявляет — FName ActiveTab = Toolkit->GetCurrentPalette();
253 Объявляет — FName TargetTab = ActiveTab;
255 Если (ActiveToolName == VertexColorPaintToolName)
257   Записывает в TargetTab значение MeshPaintMode_VertexColor
259 Иначе
259   Если (ActiveToolName == VertexWeightPaintToolName)
261     Записывает в TargetTab значение MeshPaintMode_VertexWeights
263   Иначе
263     Если (ActiveToolName == TextureColorPaintToolName || ActiveToolName == TextureColorSelectToolName)
265       Записывает в TargetTab значение MeshPaintMode_TextureColor
267     Иначе
267       Если (ActiveToolName == TextureAssetPaintToolName || ActiveToolName == TextureAssetSelectToolName)
269         Записывает в TargetTab значение MeshPaintMode_TextureAsset
272 Объявляет — EMeshPaintActiveMode CurrentActiveMode = EMeshPaintActiveMode::VertexColor;
274 Если (TargetTab == MeshPaintMode_VertexColor)
276   Записывает в CurrentActiveMode значение EMeshPaintActiveMode::VertexColor
278 Иначе
278   Если (TargetTab == MeshPaintMode_VertexWeights)
280     Записывает в CurrentActiveMode значение EMeshPaintActiveMode::VertexWeights
282   Иначе
282     Если (TargetTab == MeshPaintMode_TextureColor)
284       Записывает в CurrentActiveMode значение EMeshPaintActiveMode::TextureColor
286     Иначе
286       Если (TargetTab == MeshPaintMode_TextureAsset)
288         Записывает в CurrentActiveMode значение EMeshPaintActiveMode::Texture
291 Если (TargetTab != ActiveTab || ActiveTool == nullptr)
293   Вызывает Toolkit->SetCurrentPalette(TargetTab)
296 Если (ViewportClient->IsPerspective())
299   Вызывает GEditor->GetEditorSubsystem<UMeshPaintModeSubsystem>()->SetRealtimeViewport(ViewportClient, true)
302   Вызывает GEditor->GetEditorSubsystem<UMeshPaintModeSubsystem>()->SetViewportColorMode(CurrentActiveMode, ModeSettings->ColorViewMode, ViewportClient, ActiveTool)
```

<a id="sym-475137"></a>

## UMeshPaintMode::HandleClick

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 306 · function

```
bool UMeshPaintMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 306–309

```
308 Возвращает true
```

<a id="sym-475138"></a>

## UMeshPaintMode::GetModeCommands

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 311 · function

```
TMap<FName,TArray<TSharedPtr<FUICommandInfo>>> UMeshPaintMode::GetModeCommands() const
```

Возвращает результат FMeshPaintEditorModeCommands::GetCommands без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает FMeshPaintEditorModeCommands::GetCommands()
```

<a id="sym-475139"></a>

## UMeshPaintMode::BindCommands

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 316 · function

```
void UMeshPaintMode::BindCommands()
```

AST · строки 316–434

```
318 Объявляет — const FMeshPaintEditorModeCommands& Commands = FMeshPaintEditorModeCommands::Get();
319 Объявляет — const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands();
321 Вызывает CommandList->MapAction(Commands.SwapColor, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::SwapColors), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanSwapColors)))
325 Вызывает CommandList->MapAction(Commands.FillVertex, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::FillVertexColors), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanFillVertexColors)))
329 Вызывает CommandList->MapAction(Commands.FillTexture, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::FillTexture), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanFillTexture)))
333 Вызывает CommandList->MapAction(Commands.PropagateMesh, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::PropagateVertexColorsToMesh), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanPropagateVertexColorsToMesh)))
337 Вызывает CommandList->MapAction(Commands.PropagateLODs, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::PropagateVertexColorsToLODs), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanPropagateVertexColorsToLODs)))
341 Вызывает CommandList->MapAction(Commands.SaveVertex, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::SaveVertexColorsToAssets), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanSaveVertexColorsToAssets)))
345 Вызывает CommandList->MapAction(Commands.SaveTexture, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::SaveTexturePackages), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanSaveTexturePackages)))
349 Вызывает CommandList->MapAction(Commands.Add, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::AddMeshPaintTextures), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanAddMeshPaintTextures)))
353 Вызывает CommandList->MapAction(Commands.RemoveVertex, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::RemoveInstanceVertexColors), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanRemoveInstanceVertexColors)))
357 Вызывает CommandList->MapAction(Commands.RemoveTexture, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::RemoveMeshPaintTexture), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanRemoveMeshPaintTextures)))
361 Вызывает CommandList->MapAction(Commands.Copy, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::Copy), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanCopy)))
365 Вызывает CommandList->MapAction(Commands.Paste, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::Paste), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanPaste)))
369 Вызывает CommandList->MapAction(Commands.Import, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::ImportVertexColorsFromFile), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanImportVertexColorsFromFile)))
373 Вызывает CommandList->MapAction(Commands.GetTextureColors, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::ImportVertexColorsFromMeshPaintTexture), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanImportVertexColorsFromMeshPaintTexture)))
377 Вызывает CommandList->MapAction(Commands.GetVertexColors, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::ImportMeshPaintTextureFromVertexColors), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanImportMeshPaintTextureFromVertexColors)))
381 Вызывает CommandList->MapAction(Commands.FixVertex, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::FixVertexColors), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanFixVertexColors)))
385 Вызывает CommandList->MapAction(Commands.FixTexture, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::FixTextureColors), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanFixTextureColors)))
389 Вызывает CommandList->MapAction(Commands.PreviousLOD, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::CycleMeshLODs, -1), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanCycleMeshLODs)))
393 Вызывает CommandList->MapAction(Commands.NextLOD, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::CycleMeshLODs, 1), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanCycleMeshLODs)))
397 Вызывает CommandList->MapAction(Commands.PreviousTexture, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::CycleTextures, -1), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanCycleTextures)))
401 Вызывает CommandList->MapAction(Commands.NextTexture, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::CycleTextures, 1), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanCycleTextures)))
405 Вызывает CommandList->MapAction(Commands.IncreaseBrushRadius, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::ChangeBrushRadius, 1), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanChangeBrush), EUIActionRepeatMode::RepeatEnabled))
410 Вызывает CommandList->MapAction(Commands.DecreaseBrushRadius, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::ChangeBrushRadius, -1), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanChangeBrush), EUIActionRepeatMode::RepeatEnabled))
415 Вызывает CommandList->MapAction(Commands.IncreaseBrushStrength, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::ChangeBrushStrength, 1), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanChangeBrush), EUIActionRepeatMode::RepeatEnabled))
420 Вызывает CommandList->MapAction(Commands.DecreaseBrushStrength, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::ChangeBrushStrength, -1), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanChangeBrush), EUIActionRepeatMode::RepeatEnabled))
425 Вызывает CommandList->MapAction(Commands.IncreaseBrushFalloff, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::ChangeBrushFalloff, 1), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanChangeBrush), EUIActionRepeatMode::RepeatEnabled))
430 Вызывает CommandList->MapAction(Commands.DecreaseBrushFalloff, FUIAction( FExecuteAction::CreateUObject(this, &UMeshPaintMode::ChangeBrushFalloff, -1), FCanExecuteAction::CreateUObject(this, &UMeshPaintMode::CanChangeBrush), EUIActionRepeatMode::RepeatEnabled))
```

<a id="sym-475140"></a>

## UMeshPaintMode::OnToolStarted

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 436 · function

```
void UMeshPaintMode::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 436–449

```
438 Вызывает FMeshPaintingToolActionCommands::UpdateToolCommandBinding(Tool, Toolkit->GetToolkitCommands(), false)
440 Если (UMeshVertexPaintingTool* VertexPaintingTool = Cast<UMeshVertexPaintingTool>(GetToolManager()->GetActiveTool(EToolSide::Left)))
442   Вызывает VertexPaintingTool->OnPaintingFinished().BindUObject(this, &UMeshPaintMode::OnVertexPaintFinished)
445 Если (UMeshTextureColorPaintingTool* TextureColorPaintingTool = Cast<UMeshTextureColorPaintingTool>(GetToolManager()->GetActiveTool(EToolSide::Left)))
447   Вызывает TextureColorPaintingTool->OnPaintingFinished().BindUObject(this, &UMeshPaintMode::OnTextureColorVertexPaintFinished)
```

<a id="sym-475141"></a>

## UMeshPaintMode::OnVertexPaintFinished

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 451 · function

```
void UMeshPaintMode::OnVertexPaintFinished()
```

AST · строки 451–468

```
453 Если (UMeshVertexPaintingToolProperties* VertexPaintingToolProperties = UMeshPaintMode::GetVertexToolProperties())
455   Если (!VertexPaintingToolProperties->bPaintOnSpecificLOD)
457     Вызывает PropagateVertexColorsToLODs()
459   Иначе
461     Если (UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>())
463       Записывает в bRecacheDataSizes значение true
464       Вызывает MeshPaintingSubsystem->Refresh()
```

<a id="sym-475142"></a>

## UMeshPaintMode::OnTextureColorVertexPaintFinished

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 470 · function

```
void UMeshPaintMode::OnTextureColorVertexPaintFinished(UMeshComponent * MeshComponent)
```

AST · строки 470–479

```
472 Если (UMeshTextureColorPaintingToolProperties* TexturePaintingToolProperties = UMeshPaintMode::GetTextureColorToolProperties())
474   Если (TexturePaintingToolProperties->bPropagateToVertexColor)
476     Вызывает GEditor->GetEditorSubsystem<UMeshPaintModeSubsystem>()->ImportVertexColorsFromMeshPaintTexture(MeshComponent)
```

<a id="sym-475143"></a>

## UMeshPaintMode::OnToolEnded

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 481 · function

```
void UMeshPaintMode::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 481–486

```
483 Вызывает FMeshPaintingToolActionCommands::UpdateToolCommandBinding(Tool, Toolkit->GetToolkitCommands(), true)
485 Вызывает Super::OnToolEnded(Manager, Tool)
```

<a id="sym-475144"></a>

## UMeshPaintMode::ActorSelectionChangeNotify

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 488 · function

```
void UMeshPaintMode::ActorSelectionChangeNotify()
```

Передаёт управление UpdateSelectedMeshes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 488–491

```
490 Вызывает UpdateSelectedMeshes()
```

<a id="sym-475145"></a>

## UMeshPaintMode::ElementSelectionChangeNotify

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 493 · function

```
void UMeshPaintMode::ElementSelectionChangeNotify()
```

Передаёт управление UpdateSelectedMeshes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 493–496

```
495 Вызывает UpdateSelectedMeshes()
```

<a id="sym-475146"></a>

## UMeshPaintMode::ActorPropChangeNotify

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 498 · function

```
void UMeshPaintMode::ActorPropChangeNotify()
```

Выполняет присваивание bRecacheValidForPaint из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 498–502

```
501 Записывает в bRecacheValidForPaint значение true
```

<a id="sym-475147"></a>

## UMeshPaintMode::UpdateSelectedMeshes

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 504 · function

```
void UMeshPaintMode::UpdateSelectedMeshes()
```

AST · строки 504–516

```
506 Если (UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>())
508   Вызывает MeshPaintingSubsystem->ResetState()
509   Объявляет — TArray<UMeshComponent*> CurrentMeshComponents = GetSelectedComponents<UMeshComponent>();
510   Вызывает MeshPaintingSubsystem->AddSelectedMeshComponents(CurrentMeshComponents)
511   Записывает в MeshPaintingSubsystem->bNeedsRecache значение true
514 Записывает в bRecacheDataSizes значение true
515 Записывает в bRecacheValidForPaint значение true
```

<a id="sym-475148"></a>

## UMeshPaintMode::EndPaintToolIfNoLongerValid

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 518 · function

```
void UMeshPaintMode::EndPaintToolIfNoLongerValid()
```

AST · строки 518–547

```
520 Объявляет — bool bInvalidTool = false;
522 Объявляет — UInteractiveToolManager* ToolManager = GetToolManager();
523 Объявляет — UInteractiveTool const* Tool = (ToolManager == nullptr) ? nullptr : ToolManager->GetActiveTool(EToolSide::Mouse);
524 Если (Tool != nullptr)
526   Объявляет — UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>();
528   Если (Tool->IsA<UMeshVertexPaintingTool>())
530     Записывает в bInvalidTool значение !MeshPaintingSubsystem->GetSelectionSupportsVertexPaint()
532   Иначе
532     Если (Tool->IsA<UMeshTextureColorPaintingTool>())
534       Записывает в bInvalidTool значение !MeshPaintingSubsystem->GetSelectionSupportsTextureColorPaint()
536     Иначе
536       Если (Tool->IsA<UMeshTextureAssetPaintingTool>())
538         Записывает в bInvalidTool значение !MeshPaintingSubsystem->GetSelectionSupportsTextureAssetPaint()
542 Если (bInvalidTool)
544   Вызывает GetInteractiveToolsContext()->EndTool(EToolShutdownType::Accept)
545   Вызывает ActivateDefaultTool()
```

<a id="sym-475149"></a>

## UMeshPaintMode::UpdateOnMaterialChange

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 549 · function

```
void UMeshPaintMode::UpdateOnMaterialChange(bool bInvalidateHitProxies)
```

Выполняет присваивание bRecacheValidForPaint из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 549–553

```
552 Записывает в bRecacheValidForPaint значение true
```

<a id="sym-475150"></a>

## UMeshPaintMode::UpdateOnPostCompile

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 555 · function

```
void UMeshPaintMode::UpdateOnPostCompile(const TArray<FAssetCompileData> & Data)
```

Выполняет присваивание bRecacheValidForPaint из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 555–559

```
558 Записывает в bRecacheValidForPaint значение true
```

<a id="sym-475151"></a>

## UMeshPaintMode::OnObjectsReplaced

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 561 · function

```
void UMeshPaintMode::OnObjectsReplaced(const TMap<UObject *,UObject * > & InOldToNewInstanceMap)
```

AST · строки 561–569

```
563 Если (UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>())
565   Вызывает MeshPaintingSubsystem->ClearSelectedMeshComponents()
566   Вызывает MeshPaintingSubsystem->Refresh()
567   Вызывает UpdateSelectedMeshes()
```

<a id="sym-475152"></a>

## UMeshPaintMode::FillVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 571 · function

```
void UMeshPaintMode::FillVertexColors()
```

AST · строки 571–636

```
573 Объявляет — FScopedTransaction Transaction(LOCTEXT("LevelMeshPainter_TransactionFillInstColors", "Filling Per-Instance Vertex Colors"));
574 Объявляет — const TArray<UMeshComponent*> MeshComponents = GetSelectedComponents<UMeshComponent>();
575 Объявляет — UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>();
576 Объявляет — static const bool bConvertSRGB = false;
577 Объявляет — FColor FillColor = FColor::White;
578 Объявляет — FColor MaskColor = FColor::White;
580 Если (GetToolManager()->GetActiveTool(EToolSide::Mouse)->IsA<UMeshVertexWeightPaintingTool>())
582   Записывает в FillColor значение MeshPaintingSubsystem->GenerateColorForTextureWeight((int32)GetVertexWeightToolProperties()->TextureWeightType, (int32)GetVertexWeightToolProperties()->PaintTextureWeightIndex).ToFColor(bConvertSRGB)
584 Иначе
584   Если (UMeshVertexColorPaintingToolProperties* ColorProperties = GetVertexColorToolProperties())
586     Записывает в FillColor значение ColorProperties->PaintColor.ToFColor(bConvertSRGB)
587     Записывает в MaskColor.R значение ColorProperties->bWriteRed ? 255 : 0
588     Записывает в MaskColor.G значение ColorProperties->bWriteGreen ? 255 : 0
589     Записывает в MaskColor.B значение ColorProperties->bWriteBlue ? 255 : 0
590     Записывает в MaskColor.A значение ColorProperties->bWriteAlpha ? 255 : 0
593 Объявляет — TUniquePtr< FComponentReregisterContext > ComponentReregisterContext;
595 Перебор — for (UMeshComponent* Component : MeshComponents)
597   Вызывает checkf(Component != nullptr, TEXT("Invalid Mesh Component"))
598   Вызывает Component->Modify()
599   Записывает в ComponentReregisterContext значение MakeUnique<FComponentReregisterContext>(Component)
601   Объявляет — TSharedPtr<IMeshPaintComponentAdapter> MeshAdapter = MeshPaintingSubsystem->GetAdapterForComponent(Component);
602   Если (MeshAdapter)
604     Вызывает MeshAdapter->PreEdit()
607   Объявляет — UMeshVertexPaintingToolProperties* VertexProperties = UMeshPaintMode::GetVertexToolProperties();
608   Объявляет — const bool bPaintOnSpecificLOD = VertexProperties ? VertexProperties->bPaintOnSpecificLOD : false;
610   Если (Component->IsA<UStaticMeshComponent>())
612     Вызывает MeshPaintingSubsystem->FillStaticMeshVertexColors(Cast<UStaticMeshComponent>(Component), bPaintOnSpecificLOD ? VertexProperties->LODIndex : -1, FillColor, MaskColor)
614   Иначе
614     Если (Component->IsA<USkeletalMeshComponent>())
616       Вызывает GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->FillSkeletalMeshVertexColors(Cast<USkeletalMeshComponent>(Component), bPaintOnSpecificLOD ? VertexProperties->LODIndex : -1, FillColor, MaskColor)
618     Иначе
618       Если (MeshAdapter)
620         Объявляет — TArray<uint32> MeshIndices = MeshAdapter->GetMeshIndices();
621         Объявляет — UMeshPaintingSubsystem* PaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>();
622         Перебор — for (uint32 VID : MeshIndices)
624           Объявляет — FColor Color;
625           Вызывает MeshAdapter->GetVertexColor((int32)VID, Color)
626           Вызывает PaintingSubsystem->ApplyFillWithMask(Color, MaskColor, FillColor)
627           Вызывает MeshAdapter->SetVertexColor((int32)VID, Color)
631   Если (MeshAdapter)
633     Вызывает MeshAdapter->PostEdit()
```

<a id="sym-475153"></a>

## UMeshPaintMode::PropagateVertexColorsToMesh

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 639 · function

```
void UMeshPaintMode::PropagateVertexColorsToMesh()
```

AST · строки 639–658

```
641 Объявляет — const TArray<UStaticMeshComponent*> StaticMeshComponents = GetSelectedComponents<UStaticMeshComponent>();
642 Объявляет — FSuppressableWarningDialog::FSetupInfo SetupInfo(LOCTEXT("PushInstanceVertexColorsPrompt_Message", "This operation copies vertex colors from LOD 0 of the selected instance to all LODs of the source asset, overwriting any existing vertex colors.\n\nThis change will also propagate to all other instances of the same asset that do not have custom vertex colors."), LOCTEXT("PushInstanceVertexColorsPrompt_Title", "Warning: Overwriting Vertex Colors on Source Asset"), "Warning_PushInstanceVertexColorsPrompt");
645 Записывает в SetupInfo.ConfirmText значение LOCTEXT("PushInstanceVertexColorsPrompt_ConfirmText", "Overwrite")
646 Записывает в SetupInfo.CancelText значение LOCTEXT("PushInstanceVertexColorsPrompt_CancelText", "Cancel")
647 Записывает в SetupInfo.CheckBoxText значение LOCTEXT("PushInstanceVertexColorsPrompt_CheckBoxText", "Always overwrite source asset without prompting")
649 Объявляет — FSuppressableWarningDialog VertexColorCopyWarning(SetupInfo);
653 Если (VertexColorCopyWarning.ShowModal() != FSuppressableWarningDialog::Cancel)
655   Объявляет — FScopedTransaction Transaction(LOCTEXT("LevelMeshPainter_TransactionPropogateColors", "Propagating Vertex Colors To Source Meshes"));
656   Вызывает GEditor->GetEditorSubsystem<UMeshPaintModeSubsystem>()->PropagateVertexColors(StaticMeshComponents)
```

<a id="sym-475154"></a>

## UMeshPaintMode::CanPropagateVertexColorsToMesh

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 660 · function

```
bool UMeshPaintMode::CanPropagateVertexColorsToMesh() const
```

AST · строки 660–668

```
663 Объявляет — int32 NumInstanceVertexColorBytes = 0;
665 Объявляет — TArray<UStaticMesh*> StaticMeshes;
666 Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents = GetSelectedComponents<UStaticMeshComponent>();
667 Возвращает GEditor->GetEditorSubsystem<UMeshPaintModeSubsystem>()->CanPropagateVertexColors(StaticMeshComponents, StaticMeshes, NumInstanceVertexColorBytes)
```

<a id="sym-475155"></a>

## UMeshPaintMode::ImportVertexColorsFromFile

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 670 · function

```
void UMeshPaintMode::ImportVertexColorsFromFile()
```

AST · строки 670–681

```
672 Объявляет — const TArray<UMeshComponent*> MeshComponents = GetSelectedComponents<UMeshComponent>();
673 Если (MeshComponents.Num() == 1)
676   Объявляет — FScopedTransaction Transaction(LOCTEXT("LevelMeshPainter_TransactionImportColors", "Importing Vertex Colors From Texture"));
677   Вызывает GEditor->GetEditorSubsystem<UMeshPaintModeSubsystem>()->ImportVertexColorsFromTexture(MeshComponents[0])
680 Записывает в bRecacheDataSizes значение true
```

<a id="sym-475156"></a>

## UMeshPaintMode::SaveVertexColorsToAssets

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 683 · function

```
void UMeshPaintMode::SaveVertexColorsToAssets()
```

AST · строки 683–710

```
685 Объявляет — const TArray<UStaticMeshComponent*> StaticMeshComponents = GetSelectedComponents<UStaticMeshComponent>();
686 Объявляет — const TArray<USkeletalMeshComponent*> SkeletalMeshComponents = GetSelectedComponents<USkeletalMeshComponent>();
689 Объявляет — TArray<UObject*> ObjectsToSave;
690 Перебор — for (UStaticMeshComponent* StaticMeshComponent : StaticMeshComponents)
692   Если (StaticMeshComponent && StaticMeshComponent->GetStaticMesh())
694     Вызывает ObjectsToSave.Add(StaticMeshComponent->GetStaticMesh())
698 Перебор — for (USkeletalMeshComponent* SkeletalMeshComponent : SkeletalMeshComponents)
700   Если (SkeletalMeshComponent && SkeletalMeshComponent->GetSkeletalMeshAsset())
702     Вызывает ObjectsToSave.Add(SkeletalMeshComponent->GetSkeletalMeshAsset())
706 Если (ObjectsToSave.Num() > 0)
708   Вызывает UPackageTools::SavePackagesForObjects(ObjectsToSave)
```

<a id="sym-475157"></a>

## UMeshPaintMode::CanSaveVertexColorsToAssets

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 712 · function

```
bool UMeshPaintMode::CanSaveVertexColorsToAssets() const
```

AST · строки 712–739

```
715 Объявляет — TArray<UMeshComponent*> Components = GetSelectedComponents<UMeshComponent>();
717 Объявляет — bool bValid = false;
719 Перебор — for (UMeshComponent* Component : Components)
721   Объявляет — UObject* Object = nullptr;
722   Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component))
724     Записывает в Object значение StaticMeshComponent->GetStaticMesh()
726   Иначе
726     Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(Component))
728       Записывает в Object значение SkeletalMeshComponent->GetSkeletalMeshAsset()
731   Если (Object != nullptr && Object->GetOutermost()->IsDirty())
733     Записывает в bValid значение true
734     Выходит из ближайшего цикла или switch — break;
738 Возвращает bValid
```

<a id="sym-475158"></a>

## UMeshPaintMode::CanRemoveInstanceVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 741 · function

```
bool UMeshPaintMode::CanRemoveInstanceVertexColors() const
```

AST · строки 741–765

```
743 Объявляет — const TArray<UStaticMeshComponent*> StaticMeshComponents = GetSelectedComponents<UStaticMeshComponent>();
744 Объявляет — int32 PaintingMeshLODIndex = 0;
745 Если (UMeshVertexPaintingToolProperties* VertexProperties = UMeshPaintMode::GetVertexToolProperties())
747   Записывает в PaintingMeshLODIndex значение VertexProperties->bPaintOnSpecificLOD ? VertexProperties->LODIndex : 0
749 Объявляет — int32 NumValidMeshes = 0;
751 Перебор — for (UStaticMeshComponent* Component : StaticMeshComponents)
753   Если (Component != nullptr && Component->GetStaticMesh() != nullptr && Component->GetStaticMesh()->GetNumLODs() > (int32)PaintingMeshLODIndex)
755     Объявляет — uint32 BufferSize = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->GetVertexColorBufferSize(Component, PaintingMeshLODIndex, true);
757     Если (BufferSize > 0)
759       Операция — ++NumValidMeshes
764 Возвращает (NumValidMeshes != 0)
```

<a id="sym-475159"></a>

## UMeshPaintMode::CanPasteInstanceVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 767 · function

```
bool UMeshPaintMode::CanPasteInstanceVertexColors() const
```

AST · строки 767–772

```
769 Объявляет — const TArray<UStaticMeshComponent*> StaticMeshComponents = GetSelectedComponents<UStaticMeshComponent>();
770 Объявляет — const TArray<FPerComponentVertexColorData> CopiedColorsByComponent = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->GetCopiedColorsByComponent();
771 Возвращает GEditor->GetEditorSubsystem<UMeshPaintModeSubsystem>()->CanPasteInstanceVertexColors(StaticMeshComponents, CopiedColorsByComponent)
```

<a id="sym-475160"></a>

## UMeshPaintMode::CanCopyInstanceVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 774 · function

```
bool UMeshPaintMode::CanCopyInstanceVertexColors() const
```

AST · строки 774–785

```
776 Объявляет — const TArray<UStaticMeshComponent*> StaticMeshComponents = GetSelectedComponents<UStaticMeshComponent>();
777 Объявляет — int32 PaintingMeshLODIndex = 0;
778 Если (UMeshVertexPaintingToolProperties* VertexProperties = UMeshPaintMode::GetVertexToolProperties())
780   Записывает в PaintingMeshLODIndex значение VertexProperties->bPaintOnSpecificLOD ? VertexProperties->LODIndex : 0
783 Возвращает GEditor->GetEditorSubsystem<UMeshPaintModeSubsystem>()->CanCopyInstanceVertexColors(StaticMeshComponents, PaintingMeshLODIndex)
```

<a id="sym-475161"></a>

## UMeshPaintMode::CanPropagateVertexColorsToLODs

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 787 · function

```
bool UMeshPaintMode::CanPropagateVertexColorsToLODs() const
```

AST · строки 787–797

```
789 Объявляет — bool bPaintOnSpecificLOD = false;
790 Если (UMeshVertexPaintingToolProperties* VertexProperties = UMeshPaintMode::GetVertexToolProperties())
792   Записывает в bPaintOnSpecificLOD значение VertexProperties ? VertexProperties->bPaintOnSpecificLOD : false
795 Объявляет — const bool bSelectionContainsPerLODColors = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->SelectionContainsPerLODColors();
796 Возвращает bSelectionContainsPerLODColors || !bPaintOnSpecificLOD
```

<a id="sym-475162"></a>

## UMeshPaintMode::CopyInstanceVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 799 · function

```
void UMeshPaintMode::CopyInstanceVertexColors()
```

AST · строки 799–805

```
801 Объявляет — const TArray<UStaticMeshComponent*> StaticMeshComponents = GetSelectedComponents<UStaticMeshComponent>();
802 Объявляет — TArray<FPerComponentVertexColorData> CopiedColorsByComponent;
803 Вызывает GEditor->GetEditorSubsystem<UMeshPaintModeSubsystem>()->CopyVertexColors(StaticMeshComponents, CopiedColorsByComponent)
804 Вызывает GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->SetCopiedColorsByComponent(CopiedColorsByComponent)
```

<a id="sym-475163"></a>

## UMeshPaintMode::PasteInstanceVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 807 · function

```
void UMeshPaintMode::PasteInstanceVertexColors()
```

AST · строки 807–815

```
809 Объявляет — FScopedTransaction Transaction(LOCTEXT("LevelMeshPainter_TransactionPasteInstColors", "Pasting Per-Instance Vertex Colors"));
810 Объявляет — const TArray<UStaticMeshComponent*> StaticMeshComponents = GetSelectedComponents<UStaticMeshComponent>();
811 Объявляет — TArray<FPerComponentVertexColorData> CopiedColorsByComponent = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->GetCopiedColorsByComponent();
812 Вызывает GEditor->GetEditorSubsystem<UMeshPaintModeSubsystem>()->PasteVertexColors(StaticMeshComponents, CopiedColorsByComponent)
814 Записывает в bRecacheDataSizes значение true
```

<a id="sym-475164"></a>

## UMeshPaintMode::FixVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 817 · function

```
void UMeshPaintMode::FixVertexColors()
```

AST · строки 817–827

```
819 Объявляет — FScopedTransaction Transaction(LOCTEXT("LevelMeshPainter_TransactionFixInstColors", "Fixing Per-Instance Vertex Colors"));
820 Объявляет — const TArray<UStaticMeshComponent*> StaticMeshComponents = GetSelectedComponents<UStaticMeshComponent>();
821 Перебор — for (UStaticMeshComponent* Component : StaticMeshComponents)
823   Вызывает Component->FixupOverrideColorsIfNecessary()
826 Записывает в bRecacheDataSizes значение true
```

<a id="sym-475165"></a>

## UMeshPaintMode::CanFixVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 829 · function

```
bool UMeshPaintMode::CanFixVertexColors() const
```

AST · строки 829–840

```
831 Объявляет — const TArray<UStaticMeshComponent*> StaticMeshComponents = GetSelectedComponents<UStaticMeshComponent>();
832 Объявляет — bool bAnyMeshNeedsFixing = false;
834 Перебор — for (UStaticMeshComponent* Component : StaticMeshComponents)
836   Обновляет bAnyMeshNeedsFixing операцией |= с Component->RequiresOverrideVertexColorsFixup()
839 Возвращает bAnyMeshNeedsFixing
```

<a id="sym-475166"></a>

## UMeshPaintMode::RemoveInstanceVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 842 · function

```
void UMeshPaintMode::RemoveInstanceVertexColors()
```

AST · строки 842–852

```
844 Объявляет — FScopedTransaction Transaction(LOCTEXT("LevelMeshPainter_TransactionRemoveInstColors", "Removing Per-Instance Vertex Colors"));
845 Объявляет — const TArray<UStaticMeshComponent*> StaticMeshComponents = GetSelectedComponents<UStaticMeshComponent>();
846 Перебор — for (UStaticMeshComponent* Component : StaticMeshComponents)
848   Вызывает GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->RemoveComponentInstanceVertexColors(Component)
851 Записывает в bRecacheDataSizes значение true
```

<a id="sym-475167"></a>

## UMeshPaintMode::PropagateVertexColorsToLODs

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 855 · function

```
void UMeshPaintMode::PropagateVertexColorsToLODs()
```

AST · строки 855–906

```
858 Объявляет — bool bAbortChange = false;
859 Объявляет — UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>();
860 Объявляет — TArray<UMeshComponent*> PaintableComponents = MeshPaintingSubsystem->GetPaintableMeshComponents();
861 Объявляет — const bool bSelectionContainsPerLODColors = MeshPaintingSubsystem->SelectionContainsPerLODColors();
862 Если (bSelectionContainsPerLODColors)
865   Объявляет — FSuppressableWarningDialog::FSetupInfo SetupInfo(LOCTEXT("LooseLowersLODsVertexColorsPrompt_Message", "This operation copies vertex colors from LOD 0 to all other LODs in this instance, overwriting any existing vertex colors.\n\nAt least one LOD has custom vertex colors that will be lost."), LOCTEXT("LooseLowersLODsVertexColorsPrompt_Title", "Warning: Overwriting Vertex Colors on LODs"), "Warning_LooseLowersLODsVertexColorsPrompt");
868   Записывает в SetupInfo.ConfirmText значение LOCTEXT("LooseLowersLODsVertexColorsPrompt_ConfirmText", "Overwrite")
869   Записывает в SetupInfo.CancelText значение LOCTEXT("LooseLowersLODsVertexColorsPrompt_CancelText", "Cancel")
870   Записывает в SetupInfo.CheckBoxText значение LOCTEXT("LooseLowersLODsVertexColorsPrompt_CheckBoxText", "Always overwrite LODs without prompting")
872   Объявляет — FSuppressableWarningDialog LooseLowersLODsVertexColorsWarning(SetupInfo);
875   Если (LooseLowersLODsVertexColorsWarning.ShowModal() == FSuppressableWarningDialog::Cancel)
877     Записывает в bAbortChange значение true
879   Иначе
882     Вызывает MeshPaintingSubsystem->ClearSelectionLODColors()
883     Вызывает GEditor->GetEditorSubsystem<UMeshPaintModeSubsystem>()->RemovePerLODColors(PaintableComponents)
888 Если (bAbortChange)
890   Завершает вызов без значения
893 Перебор — for (UMeshComponent* SelectedComponent : PaintableComponents)
895   Если (SelectedComponent)
897     Объявляет — TSharedPtr<IMeshPaintComponentAdapter> MeshAdapter = MeshPaintingSubsystem->GetAdapterForComponent(SelectedComponent);
898     Вызывает GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->ApplyVertexColorsToAllLODs(*MeshAdapter, SelectedComponent)
899     Объявляет — FComponentReregisterContext ReregisterContext(SelectedComponent);
903 Записывает в bRecacheDataSizes значение true
905 Вызывает MeshPaintingSubsystem->Refresh()
```

<a id="sym-475168"></a>

## UMeshPaintMode::GetSelectedComponents

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 909 · function

```
TArray<ComponentClass * > UMeshPaintMode::GetSelectedComponents() const
```

AST · строки 909–959

```
911 Объявляет — FToolBuilderState SelectionState;
912 Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentSelectionState(SelectionState)
914 Объявляет — TArray<ComponentClass*> Components;
915 Цикл — for (int32 SelectionIndex = 0; SelectionIndex < SelectionState.SelectedComponents.Num(); ++SelectionIndex)
917   Объявляет — ComponentClass* SelectedComponent = Cast<ComponentClass>(SelectionState.SelectedComponents[SelectionIndex]);
918   Если (SelectedComponent)
920     Вызывает Components.AddUnique(SelectedComponent)
924 Если (Components.Num() == 0)
926   Перебор — for (AActor* SelectedActor : SelectionState.SelectedActors)
928     Если (SelectedActor)
931       Если (TIsDerivedFrom<ULandscapeNaniteComponent, ComponentClass>::Value)
935         Если (SelectedActor->IsA<ALandscapeProxy>())
937           Объявляет — TInlineComponentArray<ULandscapeNaniteComponent*> ActorComponents;
938           Вызывает SelectedActor->GetComponents(ActorComponents)
939           Перебор — for (ULandscapeNaniteComponent* Component : ActorComponents)
941             Вызывает Components.AddUnique(Component)
944           Переходит к следующей итерации — continue;
948       Объявляет — TInlineComponentArray<ComponentClass*> ActorComponents;
949       Вызывает SelectedActor->GetComponents(ActorComponents)
950       Перебор — for (ComponentClass* Component : ActorComponents)
952         Вызывает Components.AddUnique(Component)
958 Возвращает Components
```

<a id="sym-475169"></a>

## UMeshPaintMode::GetSelectedComponents

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 961 · prototype

```
TArray UMeshPaintMode::GetSelectedComponents() const
```

Реализация для этой записи пока не установлена.

<a id="sym-475170"></a>

## UMeshPaintMode::GetSelectedComponents

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 962 · prototype

```
TArray UMeshPaintMode::GetSelectedComponents() const
```

Реализация для этой записи пока не установлена.

<a id="sym-475171"></a>

## UMeshPaintMode::GetSelectedComponents

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 963 · prototype

```
TArray UMeshPaintMode::GetSelectedComponents() const
```

Реализация для этой записи пока не установлена.

<a id="sym-475172"></a>

## UMeshPaintMode::GetSelectedComponents

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 964 · prototype

```
TArray UMeshPaintMode::GetSelectedComponents() const
```

Реализация для этой записи пока не установлена.

<a id="sym-475173"></a>

## UMeshPaintMode::UpdateCachedDataSizes

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 966 · function

```
void UMeshPaintMode::UpdateCachedDataSizes()
```

AST · строки 966–988

```
968 Записывает в CachedVertexDataSize значение 0
969 Записывает в CachedMeshPaintTextureResourceSize значение 0
971 Объявляет — const bool bInstance = true;
972 Если (UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>())
974   Объявляет — const TArray<UMeshComponent*> MeshComponents = GetSelectedComponents<UMeshComponent>();
975   Перебор — for (UMeshComponent* MeshComponent : MeshComponents)
977     Объявляет — int32 NumLODs = MeshPaintingSubsystem->GetNumberOfLODs(MeshComponent);
978     Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
980       Обновляет CachedVertexDataSize операцией += с MeshPaintingSubsystem->GetVertexColorBufferSize(MeshComponent, LODIndex, bInstance)
983     Обновляет CachedMeshPaintTextureResourceSize операцией += с MeshPaintingSubsystem->GetMeshPaintTextureResourceSize(MeshComponent)
987 Записывает в bRecacheDataSizes значение false
```

<a id="sym-475174"></a>

## UMeshPaintMode::CycleMeshLODs

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 990 · function

```
void UMeshPaintMode::CycleMeshLODs(int32 Direction)
```

AST · строки 990–997

```
992 Если (UMeshVertexPaintingTool* VertexPaintingTool = Cast<UMeshVertexPaintingTool>(GetToolManager()->GetActiveTool(EToolSide::Left)))
994   Объявляет — FScopedTransaction Transaction(LOCTEXT("LevelMeshPainter_CycleLOD", "Changed Current LOD"));
995   Вызывает VertexPaintingTool->CycleMeshLODs(Direction)
```

<a id="sym-475175"></a>

## UMeshPaintMode::CycleTextures

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 999 · function

```
void UMeshPaintMode::CycleTextures(int32 Direction)
```

AST · строки 999–1006

```
1001 Если (UMeshTextureAssetPaintingTool* TexturePaintingTool = Cast<UMeshTextureAssetPaintingTool>(GetToolManager()->GetActiveTool(EToolSide::Left)))
1003   Объявляет — FScopedTransaction Transaction(LOCTEXT("LevelMeshPainter_CycleTexture", "Changed Current Texture"));
1004   Вызывает TexturePaintingTool->CycleTextures(Direction)
```

<a id="sym-475176"></a>

## UMeshPaintMode::CanCycleTextures

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1008 · function

```
bool UMeshPaintMode::CanCycleTextures() const
```

AST · строки 1008–1012

```
1010 Объявляет — UMeshTextureAssetPaintingTool* TexturePaintingTool = Cast<UMeshTextureAssetPaintingTool>(GetToolManager()->GetActiveTool(EToolSide::Left));
1011 Возвращает TexturePaintingTool != nullptr
```

<a id="sym-475177"></a>

## UMeshPaintMode::ChangeBrushRadius

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1014 · function

```
void UMeshPaintMode::ChangeBrushRadius(int32 Direction)
```

AST · строки 1014–1028

```
1016 Если (UBaseBrushTool* Tool = Cast<UBaseBrushTool>(GetToolManager()->GetActiveTool(EToolSide::Left)))
1018   Объявляет — FScopedTransaction Transaction(LOCTEXT("LevelMeshPainter_ChangeBrushRadius", "Changed Brush Radius"));
1019   Если (Direction > 0)
1021     Вызывает Tool->IncreaseBrushSizeAction()
1023   Иначе
1025     Вызывает Tool->DecreaseBrushSizeAction()
```

<a id="sym-475178"></a>

## UMeshPaintMode::ChangeBrushStrength

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1030 · function

```
void UMeshPaintMode::ChangeBrushStrength(int32 Direction)
```

AST · строки 1030–1044

```
1032 Если (UBaseBrushTool* Tool = Cast<UBaseBrushTool>(GetToolManager()->GetActiveTool(EToolSide::Left)))
1034   Объявляет — FScopedTransaction Transaction(LOCTEXT("LevelMeshPainter_ChangeBrushStrength", "Changed Brush Strength"));
1035   Если (Direction > 0)
1037     Вызывает Tool->IncreaseBrushStrengthAction()
1039   Иначе
1041     Вызывает Tool->DecreaseBrushStrengthAction()
```

<a id="sym-475179"></a>

## UMeshPaintMode::ChangeBrushFalloff

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1046 · function

```
void UMeshPaintMode::ChangeBrushFalloff(int32 Direction)
```

AST · строки 1046–1060

```
1048 Если (UBaseBrushTool* Tool = Cast<UBaseBrushTool>(GetToolManager()->GetActiveTool(EToolSide::Left)))
1050   Объявляет — FScopedTransaction Transaction(LOCTEXT("LevelMeshPainter_ChangeBrushFalloff", "Changed Brush Falloff"));
1051   Если (Direction > 0)
1053     Вызывает Tool->IncreaseBrushFalloffAction()
1055   Иначе
1057     Вызывает Tool->DecreaseBrushFalloffAction()
```

<a id="sym-475180"></a>

## UMeshPaintMode::CanChangeBrush

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1062 · function

```
bool UMeshPaintMode::CanChangeBrush() const
```

AST · строки 1062–1066

```
1064 Объявляет — UBaseBrushTool* Tool = Cast<UBaseBrushTool>(GetToolManager()->GetActiveTool(EToolSide::Left));
1065 Возвращает Tool != nullptr
```

<a id="sym-475181"></a>

## UMeshPaintMode::ActivateDefaultTool

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1068 · function

```
void UMeshPaintMode::ActivateDefaultTool()
```

AST · строки 1068–1083

```
1070 Объявляет — FName PaletteName = Toolkit->GetCurrentPalette();
1071 Если (PaletteName == UMeshPaintMode::MeshPaintMode_VertexColor || PaletteName == UMeshPaintMode::MeshPaintMode_VertexWeights)
1073   Вызывает GetInteractiveToolsContext()->StartTool(VertexSelectToolName)
1075 Если (PaletteName == UMeshPaintMode::MeshPaintMode_TextureColor)
1077   Вызывает GetInteractiveToolsContext()->StartTool(TextureColorSelectToolName)
1079 Если (PaletteName == UMeshPaintMode::MeshPaintMode_TextureAsset)
1081   Вызывает GetInteractiveToolsContext()->StartTool(TextureAssetSelectToolName)
```

<a id="sym-475182"></a>

## UMeshPaintMode::UpdateOnPaletteChange

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1085 · function

```
void UMeshPaintMode::UpdateOnPaletteChange(FName NewPaletteName)
```

AST · строки 1085–1126

```
1087 Вызывает UpdateSelectedMeshes()
1089 Объявляет — FString SwitchToToolPaint;
1090 Объявляет — FString SwitchToToolSelect;
1091 Если (NewPaletteName == UMeshPaintMode::MeshPaintMode_VertexColor)
1093   Записывает в SwitchToToolPaint значение VertexColorPaintToolName
1094   Записывает в SwitchToToolSelect значение VertexSelectToolName
1096 Иначе
1096   Если (NewPaletteName == UMeshPaintMode::MeshPaintMode_VertexWeights)
1098     Записывает в SwitchToToolPaint значение VertexWeightPaintToolName
1099     Записывает в SwitchToToolSelect значение VertexSelectToolName
1101   Иначе
1101     Если (NewPaletteName == UMeshPaintMode::MeshPaintMode_TextureColor)
1103       Записывает в SwitchToToolPaint значение TextureColorPaintToolName
1104       Записывает в SwitchToToolSelect значение TextureColorSelectToolName
1106     Иначе
1106       Если (NewPaletteName == UMeshPaintMode::MeshPaintMode_TextureAsset)
1108         Записывает в SwitchToToolPaint значение TextureAssetPaintToolName
1109         Записывает в SwitchToToolSelect значение TextureAssetSelectToolName
1112 Если (!SwitchToToolPaint.IsEmpty())
1115   Объявляет — const FString ActiveTool = GetToolManager()->GetActiveToolName(EToolSide::Mouse);
1116   Объявляет — const bool bInAnyPaintTool = (ActiveTool == VertexColorPaintToolName || ActiveTool == VertexWeightPaintToolName || ActiveTool == TextureColorPaintToolName || ActiveTool == TextureAssetPaintToolName);
1117   Объявляет — const bool bUsePaintTool = bInAnyPaintTool && GetInteractiveToolsContext()->CanStartTool(SwitchToToolPaint);
1118   Объявляет — const FString SwitchToTool = bUsePaintTool ? SwitchToToolPaint : SwitchToToolSelect;
1121   Если (SwitchToTool != ActiveTool)
1123     Вызывает GetInteractiveToolsContext()->StartTool(SwitchToTool)
```

<a id="sym-475183"></a>

## UMeshPaintMode::FillTexture

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1128 · function

```
void UMeshPaintMode::FillTexture()
```

AST · строки 1128–1134

```
1130 Если (UMeshTexturePaintingTool* TexturePaintingTool = Cast<UMeshTexturePaintingTool>(GetToolManager()->GetActiveTool(EToolSide::Left)))
1132   Вызывает TexturePaintingTool->FloodCurrentPaintTexture()
```

<a id="sym-475184"></a>

## UMeshPaintMode::OnResetViewMode

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1136 · function

```
void UMeshPaintMode::OnResetViewMode()
```

AST · строки 1136–1149

```
1139 Перебор — for (FEditorViewportClient* ViewportClient : GEditor->GetAllViewportClients())
1141   Если (!ViewportClient || ViewportClient->GetModeTools() != GetModeManager())
1143     Переходит к следующей итерации — continue;
1146   Вызывает GEditor->GetEditorSubsystem<UMeshPaintModeSubsystem>()->SetViewportColorMode(EMeshPaintActiveMode::VertexColor, EMeshPaintDataColorViewMode::Normal, ViewportClient, nullptr)
1147   Вызывает GEditor->GetEditorSubsystem<UMeshPaintModeSubsystem>()->SetRealtimeViewport(ViewportClient, false)
```

<a id="sym-475185"></a>

## UMeshPaintMode::IsInSelectTool

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1151 · function

```
bool UMeshPaintMode::IsInSelectTool() const
```

AST · строки 1151–1155

```
1153 Объявляет — FString ActiveTool = GetToolManager()->GetActiveToolName(EToolSide::Mouse);
1154 Возвращает ActiveTool == VertexSelectToolName || ActiveTool == TextureColorSelectToolName || ActiveTool == TextureAssetSelectToolName
```

<a id="sym-475186"></a>

## UMeshPaintMode::IsInPaintTool

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1157 · function

```
bool UMeshPaintMode::IsInPaintTool() const
```

AST · строки 1157–1161

```
1159 Объявляет — FString ActiveTool = GetToolManager()->GetActiveToolName(EToolSide::Mouse);
1160 Возвращает ActiveTool == VertexColorPaintToolName || ActiveTool == VertexWeightPaintToolName || ActiveTool == TextureColorPaintToolName || ActiveTool == TextureAssetPaintToolName
```

<a id="sym-475187"></a>

## UMeshPaintMode::SwapColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1163 · function

```
void UMeshPaintMode::SwapColors()
```

AST · строки 1163–1166

```
1165 Вызывает GEditor->GetEditorSubsystem<UMeshPaintModeSubsystem>()->SwapColors()
```

<a id="sym-475188"></a>

## UMeshPaintMode::CanSwapColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1168 · function

```
bool UMeshPaintMode::CanSwapColors() const
```

Возвращает результат IsInPaintTool без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1168–1171

```
1170 Возвращает IsInPaintTool()
```

<a id="sym-475189"></a>

## UMeshPaintMode::CanFillVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1173 · function

```
bool UMeshPaintMode::CanFillVertexColors() const
```

Возвращает результат IsInPaintTool без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1173–1176

```
1175 Возвращает IsInPaintTool()
```

<a id="sym-475190"></a>

## UMeshPaintMode::CanFillTexture

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1178 · function

```
bool UMeshPaintMode::CanFillTexture() const
```

Возвращает результат IsInPaintTool без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1178–1181

```
1180 Возвращает IsInPaintTool()
```

<a id="sym-475191"></a>

## UMeshPaintMode::SaveTexturePackages

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1183 · function

```
void UMeshPaintMode::SaveTexturePackages()
```

AST · строки 1183–1194

```
1185 Объявляет — TArray<UObject*> TexturesToSave;
1186 Если (UMeshTexturePaintingTool* TexturePaintingTool = Cast<UMeshTexturePaintingTool>(GetToolManager()->GetActiveTool(EToolSide::Left)))
1188   Вызывает TexturePaintingTool->GetModifiedTexturesToSave(TexturesToSave)
1190 Если (TexturesToSave.Num())
1192   Вызывает UPackageTools::SavePackagesForObjects(TexturesToSave)
```

<a id="sym-475192"></a>

## UMeshPaintMode::CanSaveTexturePackages

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1196 · function

```
bool UMeshPaintMode::CanSaveTexturePackages() const
```

AST · строки 1196–1204

```
1198 Объявляет — TArray<UObject*> TexturesToSave;
1199 Если (UMeshTexturePaintingTool* TexturePaintingTool = Cast<UMeshTexturePaintingTool>(GetToolManager()->GetActiveTool(EToolSide::Left)))
1201   Вызывает TexturePaintingTool->GetModifiedTexturesToSave(TexturesToSave)
1203 Возвращает TexturesToSave.Num() > 0
```

<a id="sym-475193"></a>

## UMeshPaintMode::AddMeshPaintTextures

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1206 · function

```
void UMeshPaintMode::AddMeshPaintTextures()
```

AST · строки 1206–1217

```
1208 Объявляет — FScopedTransaction Transaction(LOCTEXT("LevelMeshPainter_TransactionAddMeshPaintTexture", "Creating Mesh Paint Texture"));
1209 Объявляет — const TArray<UStaticMeshComponent*> StaticMeshComponents = GetSelectedComponents<UStaticMeshComponent>();
1210 Перебор — for (UStaticMeshComponent* Component : StaticMeshComponents)
1212   Вызывает GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->CreateComponentMeshPaintTexture(Component)
1215 Записывает в bRecacheDataSizes значение true
1216 Записывает в bRecacheValidForPaint значение true
```

<a id="sym-475194"></a>

## UMeshPaintMode::CanAddMeshPaintTextures

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1219 · function

```
bool UMeshPaintMode::CanAddMeshPaintTextures() const
```

AST · строки 1219–1233

```
1221 Если (IsInSelectTool())
1223   Объявляет — const TArray<UStaticMeshComponent*> StaticMeshComponents = GetSelectedComponents<UStaticMeshComponent>();
1224   Перебор — for (UStaticMeshComponent* Component : StaticMeshComponents)
1226     Если (Component->GetMeshPaintTexture() == nullptr && Component->CanMeshPaintTextureColors())
1228       Возвращает true
1232 Возвращает false
```

<a id="sym-475195"></a>

## UMeshPaintMode::RemoveMeshPaintTexture

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1235 · function

```
void UMeshPaintMode::RemoveMeshPaintTexture()
```

AST · строки 1235–1246

```
1237 Объявляет — FScopedTransaction Transaction(LOCTEXT("LevelMeshPainter_TransactionRemoveMeshPaintTexture", "Removing Mesh Paint Texture"));
1238 Объявляет — const TArray<UStaticMeshComponent*> StaticMeshComponents = GetSelectedComponents<UStaticMeshComponent>();
1239 Перебор — for (UStaticMeshComponent* Component : StaticMeshComponents)
1241   Вызывает GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->RemoveComponentMeshPaintTexture(Component)
1244 Записывает в bRecacheDataSizes значение true
1245 Записывает в bRecacheValidForPaint значение true
```

<a id="sym-475196"></a>

## UMeshPaintMode::CanRemoveMeshPaintTextures

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1248 · function

```
bool UMeshPaintMode::CanRemoveMeshPaintTextures() const
```

AST · строки 1248–1259

```
1250 Объявляет — const TArray<UStaticMeshComponent*> StaticMeshComponents = GetSelectedComponents<UStaticMeshComponent>();
1251 Перебор — for (UStaticMeshComponent* Component : StaticMeshComponents)
1253   Если (Component->GetMeshPaintTexture() != nullptr)
1255     Возвращает true
1258 Возвращает false
```

<a id="sym-475197"></a>

## UMeshPaintMode::CopyMeshPaintTexture

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1261 · function

```
void UMeshPaintMode::CopyMeshPaintTexture()
```

AST · строки 1261–1268

```
1263 Объявляет — const TArray<UStaticMeshComponent*> StaticMeshComponents = GetSelectedComponents<UStaticMeshComponent>();
1264 Если (StaticMeshComponents.Num() > 0)
1266   Вызывает GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->SetCopiedTexture(StaticMeshComponents[0]->GetMeshPaintTexture())
```

<a id="sym-475198"></a>

## UMeshPaintMode::CanCopyMeshPaintTexture

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1270 · function

```
bool UMeshPaintMode::CanCopyMeshPaintTexture() const
```

AST · строки 1270–1278

```
1272 Объявляет — const TArray<UStaticMeshComponent*> StaticMeshComponents = GetSelectedComponents<UStaticMeshComponent>();
1273 Если (StaticMeshComponents.Num() == 1 && StaticMeshComponents[0]->GetMeshPaintTexture() != nullptr && StaticMeshComponents[0]->CanMeshPaintTextureColors())
1275   Возвращает true
1277 Возвращает false
```

<a id="sym-475199"></a>

## UMeshPaintMode::Copy

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1280 · function

```
void UMeshPaintMode::Copy()
```

AST · строки 1280–1291

```
1282 Объявляет — FName PaletteName = Toolkit->GetCurrentPalette();
1283 Если (PaletteName == UMeshPaintMode::MeshPaintMode_VertexColor || PaletteName == UMeshPaintMode::MeshPaintMode_VertexWeights)
1285   Вызывает CopyInstanceVertexColors()
1287 Иначе
1287   Если (PaletteName == UMeshPaintMode::MeshPaintMode_TextureColor)
1289     Вызывает CopyMeshPaintTexture()
```

<a id="sym-475200"></a>

## UMeshPaintMode::CanCopy

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1293 · function

```
bool UMeshPaintMode::CanCopy() const
```

AST · строки 1293–1305

```
1295 Объявляет — FName PaletteName = Toolkit->GetCurrentPalette();
1296 Если (PaletteName == UMeshPaintMode::MeshPaintMode_VertexColor || PaletteName == UMeshPaintMode::MeshPaintMode_VertexWeights)
1298   Возвращает CanCopyInstanceVertexColors()
1300 Иначе
1300   Если (PaletteName == UMeshPaintMode::MeshPaintMode_TextureColor)
1302     Возвращает CanCopyMeshPaintTexture()
1304 Возвращает false
```

<a id="sym-475201"></a>

## UMeshPaintMode::PasteMeshPaintTexture

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1307 · function

```
void UMeshPaintMode::PasteMeshPaintTexture()
```

AST · строки 1307–1321

```
1309 Объявляет — FScopedTransaction Transaction(LOCTEXT("LevelMeshPainter_TransactionPasteMeshPaintTexture", "Pasting Texture Colors"));
1310 Объявляет — FImage const& Image = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->GetCopiedTexture();
1311 Объявляет — const TArray<UStaticMeshComponent*> StaticMeshComponents = GetSelectedComponents<UStaticMeshComponent>();
1312 Перебор — for (UStaticMeshComponent* Component : StaticMeshComponents)
1314   Вызывает GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->CreateComponentMeshPaintTexture(Component, Image)
1317 Записывает в bRecacheDataSizes значение true
1318 Записывает в bRecacheValidForPaint значение true
1320 Вызывает GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->Refresh()
```

<a id="sym-475202"></a>

## UMeshPaintMode::CanPasteMeshPaintTexture

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1323 · function

```
bool UMeshPaintMode::CanPasteMeshPaintTexture() const
```

AST · строки 1323–1339

```
1325 Объявляет — FImage const& Image = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->GetCopiedTexture();
1326 Если (Image.GetNumPixels() == 0)
1328   Возвращает false
1330 Объявляет — const TArray<UStaticMeshComponent*> StaticMeshComponents = GetSelectedComponents<UStaticMeshComponent>();
1331 Перебор — for (UStaticMeshComponent* Component : StaticMeshComponents)
1333   Если (Component->CanMeshPaintTextureColors())
1335     Возвращает true
1338 Возвращает false
```

<a id="sym-475203"></a>

## UMeshPaintMode::Paste

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1341 · function

```
void UMeshPaintMode::Paste()
```

AST · строки 1341–1352

```
1343 Объявляет — FName PaletteName = Toolkit->GetCurrentPalette();
1344 Если (PaletteName == UMeshPaintMode::MeshPaintMode_VertexColor || PaletteName == UMeshPaintMode::MeshPaintMode_VertexWeights)
1346   Вызывает PasteInstanceVertexColors()
1348 Иначе
1348   Если (PaletteName == UMeshPaintMode::MeshPaintMode_TextureColor)
1350     Вызывает PasteMeshPaintTexture()
```

<a id="sym-475204"></a>

## UMeshPaintMode::CanPaste

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1354 · function

```
bool UMeshPaintMode::CanPaste() const
```

AST · строки 1354–1366

```
1356 Объявляет — FName PaletteName = Toolkit->GetCurrentPalette();
1357 Если (PaletteName == UMeshPaintMode::MeshPaintMode_VertexColor || PaletteName == UMeshPaintMode::MeshPaintMode_VertexWeights)
1359   Возвращает CanPasteInstanceVertexColors()
1361 Иначе
1361   Если (PaletteName == UMeshPaintMode::MeshPaintMode_TextureColor)
1363     Возвращает CanPasteMeshPaintTexture()
1365 Возвращает false
```

<a id="sym-475205"></a>

## UMeshPaintMode::CanImportVertexColorsFromFile

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1368 · function

```
bool UMeshPaintMode::CanImportVertexColorsFromFile() const
```

AST · строки 1368–1372

```
1370 Объявляет — FName PaletteName = Toolkit->GetCurrentPalette();
1371 Возвращает PaletteName == UMeshPaintMode::MeshPaintMode_VertexColor || PaletteName == UMeshPaintMode::MeshPaintMode_VertexWeights
```

<a id="sym-475206"></a>

## UMeshPaintMode::ImportVertexColorsFromMeshPaintTexture

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1374 · function

```
void UMeshPaintMode::ImportVertexColorsFromMeshPaintTexture()
```

AST · строки 1374–1384

```
1376 Объявляет — FScopedTransaction Transaction(LOCTEXT("LevelMeshPainter_TransactionImportVertexColorFromTextureColor", "Importing Vertex Colors From Mesh Paint Textures"));
1377 Объявляет — const TArray<UMeshComponent*> MeshComponents = GetSelectedComponents<UMeshComponent>();
1378 Перебор — for (UMeshComponent* Component : MeshComponents)
1380   Вызывает GEditor->GetEditorSubsystem<UMeshPaintModeSubsystem>()->ImportVertexColorsFromMeshPaintTexture(Component)
1383 Записывает в bRecacheDataSizes значение true
```

<a id="sym-475207"></a>

## UMeshPaintMode::CanImportVertexColorsFromMeshPaintTexture

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1386 · function

```
bool UMeshPaintMode::CanImportVertexColorsFromMeshPaintTexture() const
```

AST · строки 1386–1397

```
1388 Объявляет — const TArray<UMeshComponent*> MeshComponents = GetSelectedComponents<UMeshComponent>();
1389 Перебор — for (UMeshComponent* Component : MeshComponents)
1391   Если (Component->GetMeshPaintTexture() != nullptr)
1393     Возвращает true
1396 Возвращает false
```

<a id="sym-475208"></a>

## UMeshPaintMode::ImportMeshPaintTextureFromVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1399 · function

```
void UMeshPaintMode::ImportMeshPaintTextureFromVertexColors()
```

AST · строки 1399–1412

```
1401 Объявляет — FScopedTransaction Transaction(LOCTEXT("LevelMeshPainter_TransactionImportTextureColorFromVertexColor", "Importing Mesh Paint Textures From Vertex Colors"));
1402 Объявляет — const TArray<UMeshComponent*> MeshComponents = GetSelectedComponents<UMeshComponent>();
1403 Перебор — for (UMeshComponent* Component : MeshComponents)
1405   Вызывает GEditor->GetEditorSubsystem<UMeshPaintModeSubsystem>()->ImportMeshPaintTextureFromVertexColors(Component)
1408 Записывает в bRecacheDataSizes значение true
1409 Записывает в bRecacheValidForPaint значение true
1411 Вызывает GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->Refresh()
```

<a id="sym-475209"></a>

## UMeshPaintMode::CanImportMeshPaintTextureFromVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1414 · function

```
bool UMeshPaintMode::CanImportMeshPaintTextureFromVertexColors() const
```

AST · строки 1414–1425

```
1416 Объявляет — const TArray<UStaticMeshComponent*> StaticMeshComponents = GetSelectedComponents<UStaticMeshComponent>();
1417 Перебор — for (UStaticMeshComponent* Component : StaticMeshComponents)
1419   Если (Component->CanMeshPaintTextureColors())
1421     Возвращает true
1424 Возвращает false
```

<a id="sym-475210"></a>

## UMeshPaintMode::FixTextureColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1427 · function

```
void UMeshPaintMode::FixTextureColors()
```

AST · строки 1427–1435

```
1429 Объявляет — FScopedTransaction Transaction(LOCTEXT("LevelMeshPainter_TransactionFixTextureColors", "Fixing Per-Instance Texture Colors"));
1430 Вызывает GEditor->GetEditorSubsystem<UMeshPaintModeSubsystem>()->FixTextureColors(GetSelectedComponents<UMeshComponent>())
1432 Записывает в bRecacheDataSizes значение true
1434 Вызывает GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->Refresh()
```

<a id="sym-475211"></a>

## UMeshPaintMode::CanFixTextureColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1437 · function

```
bool UMeshPaintMode::CanFixTextureColors() const
```

AST · строки 1437–1440

```
1439 Возвращает GEditor->GetEditorSubsystem<UMeshPaintModeSubsystem>()->CanFixTextureColors(GetSelectedComponents<UMeshComponent>())
```

<a id="sym-475212"></a>

## UMeshPaintMode::CanCycleMeshLODs

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1442 · function

```
bool UMeshPaintMode::CanCycleMeshLODs() const
```

AST · строки 1442–1446

```
1444 Объявляет — FName PaletteName = Toolkit->GetCurrentPalette();
1445 Возвращает PaletteName == UMeshPaintMode::MeshPaintMode_VertexColor || PaletteName == UMeshPaintMode::MeshPaintMode_VertexWeights
```

<a id="sym-475213"></a>

## UMeshPaintMode::GetSelectionWarning

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.cpp, строка 1448 · function

```
bool UMeshPaintMode::GetSelectionWarning(FText & OutMessage) const
```

AST · строки 1448–1491

```
1450 Объявляет — FToolBuilderState SelectionState;
1451 Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentSelectionState(SelectionState)
1453 Объявляет — FString ActiveTool = GetToolManager()->GetActiveToolName(EToolSide::Mouse);
1454 Если (ActiveTool == VertexSelectToolName || ActiveTool == VertexColorPaintToolName || ActiveTool == VertexWeightPaintToolName)
1456   Перебор — for (UStaticMeshComponent* StaticMeshComponent : GetSelectedComponents<UStaticMeshComponent>())
1458     Если (!StaticMeshComponent->CanMeshPaintVertexColors())
1460       Записывает в OutMessage значение LOCTEXT("LevelMeshPainter_NaniteVertexPaintWarning", "Part of the selection cannot be vertex painted because it has disabled vertex paint or because it is currently rendered with nanite.")
1461       Возвращает true
1465 Если (ActiveTool == TextureColorSelectToolName || ActiveTool == TextureColorPaintToolName)
1467   Если (CanAddMeshPaintTextures())
1469     Записывает в OutMessage значение LOCTEXT("LevelMeshPainter_AddMeshPaintTextureWarning", "Part of the selection has no Mesh Paint Texture and cannot be painted. Use the Add button to fix.")
1470     Возвращает true
1474 Перебор — for (AActor* SelectedActor : SelectionState.SelectedActors)
1476   Если (SelectedActor)
1478     Если (SelectedActor->IsA<ALandscapeProxy>())
1480       Объявляет — TInlineComponentArray<ULandscapeNaniteComponent*> NaniteComponents;
1481       Вызывает SelectedActor->GetComponents<ULandscapeNaniteComponent>(NaniteComponents)
1482       Если (NaniteComponents.Num() == 0)
1484         Записывает в OutMessage значение LOCTEXT("LevelMeshPainter_NaniteLandscapeWarning", "Part of the selected landscape has no nanite mesh and cannot be painted.")
1485         Возвращает true
1490 Возвращает false
```

<a id="sym-475214"></a>

## UMeshPaintMode::UMeshPaintMode

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 30 · prototype

```
UMeshPaintMode::UMeshPaintMode()
```

[Разбор связанной реализации](symbols-0476.md#sym-475131)

<a id="sym-475215"></a>

## UMeshPaintMode::Enter

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 32 · prototype

```
void UMeshPaintMode::Enter()
```

[Разбор связанной реализации](symbols-0476.md#sym-475132)

<a id="sym-475216"></a>

## UMeshPaintMode::Exit

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 33 · prototype

```
void UMeshPaintMode::Exit()
```

[Разбор связанной реализации](symbols-0476.md#sym-475134)

<a id="sym-475217"></a>

## UMeshPaintMode::CreateToolkit

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 34 · prototype

```
void UMeshPaintMode::CreateToolkit()
```

[Разбор связанной реализации](symbols-0476.md#sym-475135)

<a id="sym-475218"></a>

## UMeshPaintMode::Tick

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 35 · prototype

```
void UMeshPaintMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-0476.md#sym-475136)

<a id="sym-475219"></a>

## UMeshPaintMode::HandleClick

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 36 · prototype

```
bool UMeshPaintMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-0476.md#sym-475137)

<a id="sym-475220"></a>

## UMeshPaintMode::GetModeCommands

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 37 · prototype

```
TMap<FName,TArray<TSharedPtr<FUICommandInfo>>> UMeshPaintMode::GetModeCommands() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475138)

<a id="sym-475221"></a>

## UMeshPaintMode::GetToolProperties

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 39 · prototype

```
UMeshPaintingToolProperties * UMeshPaintMode::GetToolProperties()
```

[Разбор связанной реализации](symbols-0476.md#sym-475124)

<a id="sym-475222"></a>

## UMeshPaintMode::GetVertexToolProperties

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 40 · prototype

```
UMeshVertexPaintingToolProperties * UMeshPaintMode::GetVertexToolProperties()
```

[Разбор связанной реализации](symbols-0476.md#sym-475125)

<a id="sym-475223"></a>

## UMeshPaintMode::GetVertexColorToolProperties

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 41 · prototype

```
UMeshVertexColorPaintingToolProperties * UMeshPaintMode::GetVertexColorToolProperties()
```

[Разбор связанной реализации](symbols-0476.md#sym-475126)

<a id="sym-475224"></a>

## UMeshPaintMode::GetVertexWeightToolProperties

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 42 · prototype

```
UMeshVertexWeightPaintingToolProperties * UMeshPaintMode::GetVertexWeightToolProperties()
```

[Разбор связанной реализации](symbols-0476.md#sym-475127)

<a id="sym-475225"></a>

## UMeshPaintMode::GetTextureToolProperties

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 43 · prototype

```
UMeshTexturePaintingToolProperties * UMeshPaintMode::GetTextureToolProperties()
```

[Разбор связанной реализации](symbols-0476.md#sym-475128)

<a id="sym-475226"></a>

## UMeshPaintMode::GetTextureColorToolProperties

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 44 · prototype

```
UMeshTextureColorPaintingToolProperties * UMeshPaintMode::GetTextureColorToolProperties()
```

[Разбор связанной реализации](symbols-0476.md#sym-475129)

<a id="sym-475227"></a>

## UMeshPaintMode::GetTextureAssetToolProperties

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 45 · prototype

```
UMeshTextureAssetPaintingToolProperties * UMeshPaintMode::GetTextureAssetToolProperties()
```

[Разбор связанной реализации](symbols-0476.md#sym-475130)

<a id="sym-475228"></a>

## UMeshPaintMode::GetMeshPaintMode

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 46 · prototype

```
UMeshPaintMode * UMeshPaintMode::GetMeshPaintMode()
```

[Разбор связанной реализации](symbols-0476.md#sym-475121)

<a id="sym-475229"></a>

## UMeshPaintMode::GetValidPaletteName

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 47 · prototype

```
FName UMeshPaintMode::GetValidPaletteName(const FName InName)
```

[Разбор связанной реализации](symbols-0476.md#sym-475122)

<a id="sym-475230"></a>

## UMeshPaintMode::GetSelectedComponents

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 63 · prototype

```
TArray<ComponentClass * > UMeshPaintMode::GetSelectedComponents() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475168)

Комментарий исходника

```
Returns the instance of ComponentClass found in the current Editor selection
```

<a id="sym-475231"></a>

## UMeshPaintMode::GetVertexDataSizeInBytes

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 66 · function

```
uint32 UMeshPaintMode::GetVertexDataSizeInBytes() const
```

AST · строки 66–66

```
66 Возвращает CachedVertexDataSize
```

<a id="sym-475232"></a>

## UMeshPaintMode::GetMeshPaintTextureResourceSizeInBytes

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 68 · function

```
uint32 UMeshPaintMode::GetMeshPaintTextureResourceSizeInBytes() const
```

AST · строки 68–68

```
68 Возвращает CachedMeshPaintTextureResourceSize
```

<a id="sym-475233"></a>

## UMeshPaintMode::GetSelectionWarning

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 71 · prototype

```
bool UMeshPaintMode::GetSelectionWarning(FText & OutMessage) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475213)

Комментарий исходника

```
Returns true and fills the message if there is the current selection is not in an expectd state for the current painting mode.
```

<a id="sym-475234"></a>

## UMeshPaintMode::BindCommands

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 75 · prototype

```
void UMeshPaintMode::BindCommands()
```

[Разбор связанной реализации](symbols-0476.md#sym-475139)

Комментарий исходника

```
Binds UI commands to actions for the mesh paint mode
```

<a id="sym-475235"></a>

## UMeshPaintMode::OnToolStarted

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 78 · prototype

```
void UMeshPaintMode::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0476.md#sym-475140)

Комментарий исходника

```
UEdMode interface
```

<a id="sym-475236"></a>

## UMeshPaintMode::OnToolEnded

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 79 · prototype

```
void UMeshPaintMode::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0476.md#sym-475143)

<a id="sym-475237"></a>

## UMeshPaintMode::ActorSelectionChangeNotify

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 80 · prototype

```
void UMeshPaintMode::ActorSelectionChangeNotify()
```

[Разбор связанной реализации](symbols-0476.md#sym-475144)

<a id="sym-475238"></a>

## UMeshPaintMode::ElementSelectionChangeNotify

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 81 · prototype

```
void UMeshPaintMode::ElementSelectionChangeNotify()
```

[Разбор связанной реализации](symbols-0476.md#sym-475145)

<a id="sym-475239"></a>

## UMeshPaintMode::ActorPropChangeNotify

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 82 · prototype

```
void UMeshPaintMode::ActorPropChangeNotify()
```

[Разбор связанной реализации](symbols-0476.md#sym-475146)

<a id="sym-475240"></a>

## UMeshPaintMode::ActivateDefaultTool

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 83 · prototype

```
void UMeshPaintMode::ActivateDefaultTool()
```

[Разбор связанной реализации](symbols-0476.md#sym-475181)

<a id="sym-475241"></a>

## UMeshPaintMode::UpdateOnPaletteChange

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 84 · prototype

```
void UMeshPaintMode::UpdateOnPaletteChange(FName NewPalette)
```

[Разбор связанной реализации](symbols-0476.md#sym-475182)

<a id="sym-475242"></a>

## UMeshPaintMode::UpdateSelectedMeshes

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 88 · prototype

```
void UMeshPaintMode::UpdateSelectedMeshes()
```

[Разбор связанной реализации](symbols-0476.md#sym-475147)

<a id="sym-475243"></a>

## UMeshPaintMode::UpdateOnMaterialChange

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 89 · prototype

```
void UMeshPaintMode::UpdateOnMaterialChange(bool bInvalidateHitProxies)
```

[Разбор связанной реализации](symbols-0476.md#sym-475149)

<a id="sym-475244"></a>

## UMeshPaintMode::UpdateOnPostCompile

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 90 · prototype

```
void UMeshPaintMode::UpdateOnPostCompile(const TArray<struct FAssetCompileData> & Data)
```

[Разбор связанной реализации](symbols-0476.md#sym-475150)

<a id="sym-475245"></a>

## UMeshPaintMode::OnObjectsReplaced

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 91 · prototype

```
void UMeshPaintMode::OnObjectsReplaced(const TMap<UObject *,UObject * > & InOldToNewInstanceMap)
```

[Разбор связанной реализации](symbols-0476.md#sym-475151)

<a id="sym-475246"></a>

## UMeshPaintMode::OnResetViewMode

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 92 · prototype

```
void UMeshPaintMode::OnResetViewMode()
```

[Разбор связанной реализации](symbols-0476.md#sym-475184)

<a id="sym-475247"></a>

## UMeshPaintMode::OnVertexPaintFinished

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 93 · prototype

```
void UMeshPaintMode::OnVertexPaintFinished()
```

[Разбор связанной реализации](symbols-0476.md#sym-475141)

<a id="sym-475248"></a>

## UMeshPaintMode::OnTextureColorVertexPaintFinished

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 94 · prototype

```
void UMeshPaintMode::OnTextureColorVertexPaintFinished(UMeshComponent * MeshComponent)
```

[Разбор связанной реализации](symbols-0476.md#sym-475142)

<a id="sym-475249"></a>

## UMeshPaintMode::UpdateCachedDataSizes

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 96 · prototype

```
void UMeshPaintMode::UpdateCachedDataSizes()
```

[Разбор связанной реализации](symbols-0476.md#sym-475173)

<a id="sym-475250"></a>

## UMeshPaintMode::EndPaintToolIfNoLongerValid

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 97 · prototype

```
void UMeshPaintMode::EndPaintToolIfNoLongerValid()
```

[Разбор связанной реализации](symbols-0476.md#sym-475148)

<a id="sym-475251"></a>

## UMeshPaintMode::IsInSelectTool

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 99 · prototype

```
bool UMeshPaintMode::IsInSelectTool() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475185)

<a id="sym-475252"></a>

## UMeshPaintMode::IsInPaintTool

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 100 · prototype

```
bool UMeshPaintMode::IsInPaintTool() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475186)

<a id="sym-475253"></a>

## UMeshPaintMode::SwapColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 103 · prototype

```
void UMeshPaintMode::SwapColors()
```

[Разбор связанной реализации](symbols-0476.md#sym-475187)

Комментарий исходника

```
Start command bindings
```

<a id="sym-475254"></a>

## UMeshPaintMode::CanSwapColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 104 · prototype

```
bool UMeshPaintMode::CanSwapColors() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475188)

<a id="sym-475255"></a>

## UMeshPaintMode::FillVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 105 · prototype

```
void UMeshPaintMode::FillVertexColors()
```

[Разбор связанной реализации](symbols-0476.md#sym-475152)

<a id="sym-475256"></a>

## UMeshPaintMode::CanFillVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 106 · prototype

```
bool UMeshPaintMode::CanFillVertexColors() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475189)

<a id="sym-475257"></a>

## UMeshPaintMode::FillTexture

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 107 · prototype

```
void UMeshPaintMode::FillTexture()
```

[Разбор связанной реализации](symbols-0476.md#sym-475183)

<a id="sym-475258"></a>

## UMeshPaintMode::CanFillTexture

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 108 · prototype

```
bool UMeshPaintMode::CanFillTexture() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475190)

<a id="sym-475259"></a>

## UMeshPaintMode::PropagateVertexColorsToMesh

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 109 · prototype

```
void UMeshPaintMode::PropagateVertexColorsToMesh()
```

[Разбор связанной реализации](symbols-0476.md#sym-475153)

<a id="sym-475260"></a>

## UMeshPaintMode::CanPropagateVertexColorsToMesh

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 110 · prototype

```
bool UMeshPaintMode::CanPropagateVertexColorsToMesh() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475154)

<a id="sym-475261"></a>

## UMeshPaintMode::PropagateVertexColorsToLODs

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 111 · prototype

```
void UMeshPaintMode::PropagateVertexColorsToLODs()
```

[Разбор связанной реализации](symbols-0476.md#sym-475167)

<a id="sym-475262"></a>

## UMeshPaintMode::CanPropagateVertexColorsToLODs

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 112 · prototype

```
bool UMeshPaintMode::CanPropagateVertexColorsToLODs() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475161)

<a id="sym-475263"></a>

## UMeshPaintMode::SaveVertexColorsToAssets

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 113 · prototype

```
void UMeshPaintMode::SaveVertexColorsToAssets()
```

[Разбор связанной реализации](symbols-0476.md#sym-475156)

<a id="sym-475264"></a>

## UMeshPaintMode::CanSaveVertexColorsToAssets

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 114 · prototype

```
bool UMeshPaintMode::CanSaveVertexColorsToAssets() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475157)

<a id="sym-475265"></a>

## UMeshPaintMode::SaveTexturePackages

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 115 · prototype

```
void UMeshPaintMode::SaveTexturePackages()
```

[Разбор связанной реализации](symbols-0476.md#sym-475191)

<a id="sym-475266"></a>

## UMeshPaintMode::CanSaveTexturePackages

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 116 · prototype

```
bool UMeshPaintMode::CanSaveTexturePackages() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475192)

<a id="sym-475267"></a>

## UMeshPaintMode::AddMeshPaintTextures

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 117 · prototype

```
void UMeshPaintMode::AddMeshPaintTextures()
```

[Разбор связанной реализации](symbols-0476.md#sym-475193)

<a id="sym-475268"></a>

## UMeshPaintMode::CanAddMeshPaintTextures

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 118 · prototype

```
bool UMeshPaintMode::CanAddMeshPaintTextures() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475194)

<a id="sym-475269"></a>

## UMeshPaintMode::RemoveInstanceVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 119 · prototype

```
void UMeshPaintMode::RemoveInstanceVertexColors()
```

[Разбор связанной реализации](symbols-0476.md#sym-475166)

<a id="sym-475270"></a>

## UMeshPaintMode::CanRemoveInstanceVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 120 · prototype

```
bool UMeshPaintMode::CanRemoveInstanceVertexColors() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475158)

<a id="sym-475271"></a>

## UMeshPaintMode::RemoveMeshPaintTexture

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 121 · prototype

```
void UMeshPaintMode::RemoveMeshPaintTexture()
```

[Разбор связанной реализации](symbols-0476.md#sym-475195)

<a id="sym-475272"></a>

## UMeshPaintMode::CanRemoveMeshPaintTextures

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 122 · prototype

```
bool UMeshPaintMode::CanRemoveMeshPaintTextures() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475196)

<a id="sym-475273"></a>

## UMeshPaintMode::CopyInstanceVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 123 · prototype

```
void UMeshPaintMode::CopyInstanceVertexColors()
```

[Разбор связанной реализации](symbols-0476.md#sym-475162)

<a id="sym-475274"></a>

## UMeshPaintMode::CanCopyInstanceVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 124 · prototype

```
bool UMeshPaintMode::CanCopyInstanceVertexColors() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475160)

<a id="sym-475275"></a>

## UMeshPaintMode::CopyMeshPaintTexture

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 125 · prototype

```
void UMeshPaintMode::CopyMeshPaintTexture()
```

[Разбор связанной реализации](symbols-0476.md#sym-475197)

<a id="sym-475276"></a>

## UMeshPaintMode::CanCopyMeshPaintTexture

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 126 · prototype

```
bool UMeshPaintMode::CanCopyMeshPaintTexture() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475198)

<a id="sym-475277"></a>

## UMeshPaintMode::Copy

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 127 · prototype

```
void UMeshPaintMode::Copy()
```

[Разбор связанной реализации](symbols-0476.md#sym-475199)

<a id="sym-475278"></a>

## UMeshPaintMode::CanCopy

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 128 · prototype

```
bool UMeshPaintMode::CanCopy() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475200)

<a id="sym-475279"></a>

## UMeshPaintMode::PasteInstanceVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 129 · prototype

```
void UMeshPaintMode::PasteInstanceVertexColors()
```

[Разбор связанной реализации](symbols-0476.md#sym-475163)

<a id="sym-475280"></a>

## UMeshPaintMode::CanPasteInstanceVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 130 · prototype

```
bool UMeshPaintMode::CanPasteInstanceVertexColors() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475159)

<a id="sym-475281"></a>

## UMeshPaintMode::PasteMeshPaintTexture

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 131 · prototype

```
void UMeshPaintMode::PasteMeshPaintTexture()
```

[Разбор связанной реализации](symbols-0476.md#sym-475201)

<a id="sym-475282"></a>

## UMeshPaintMode::CanPasteMeshPaintTexture

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 132 · prototype

```
bool UMeshPaintMode::CanPasteMeshPaintTexture() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475202)

<a id="sym-475283"></a>

## UMeshPaintMode::Paste

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 133 · prototype

```
void UMeshPaintMode::Paste()
```

[Разбор связанной реализации](symbols-0476.md#sym-475203)

<a id="sym-475284"></a>

## UMeshPaintMode::CanPaste

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 134 · prototype

```
bool UMeshPaintMode::CanPaste() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475204)

<a id="sym-475285"></a>

## UMeshPaintMode::ImportVertexColorsFromFile

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 135 · prototype

```
void UMeshPaintMode::ImportVertexColorsFromFile()
```

[Разбор связанной реализации](symbols-0476.md#sym-475155)

<a id="sym-475286"></a>

## UMeshPaintMode::CanImportVertexColorsFromFile

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 136 · prototype

```
bool UMeshPaintMode::CanImportVertexColorsFromFile() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475205)

<a id="sym-475287"></a>

## UMeshPaintMode::ImportVertexColorsFromMeshPaintTexture

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 137 · prototype

```
void UMeshPaintMode::ImportVertexColorsFromMeshPaintTexture()
```

[Разбор связанной реализации](symbols-0476.md#sym-475206)

<a id="sym-475288"></a>

## UMeshPaintMode::CanImportVertexColorsFromMeshPaintTexture

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 138 · prototype

```
bool UMeshPaintMode::CanImportVertexColorsFromMeshPaintTexture() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475207)

<a id="sym-475289"></a>

## UMeshPaintMode::ImportMeshPaintTextureFromVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 139 · prototype

```
void UMeshPaintMode::ImportMeshPaintTextureFromVertexColors()
```

[Разбор связанной реализации](symbols-0476.md#sym-475208)

<a id="sym-475290"></a>

## UMeshPaintMode::CanImportMeshPaintTextureFromVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 140 · prototype

```
bool UMeshPaintMode::CanImportMeshPaintTextureFromVertexColors() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475209)

<a id="sym-475291"></a>

## UMeshPaintMode::FixVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 141 · prototype

```
void UMeshPaintMode::FixVertexColors()
```

[Разбор связанной реализации](symbols-0476.md#sym-475164)

<a id="sym-475292"></a>

## UMeshPaintMode::CanFixVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 142 · prototype

```
bool UMeshPaintMode::CanFixVertexColors() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475165)

<a id="sym-475293"></a>

## UMeshPaintMode::FixTextureColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 143 · prototype

```
void UMeshPaintMode::FixTextureColors()
```

[Разбор связанной реализации](symbols-0476.md#sym-475210)

<a id="sym-475294"></a>

## UMeshPaintMode::CanFixTextureColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 144 · prototype

```
bool UMeshPaintMode::CanFixTextureColors() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475211)

<a id="sym-475295"></a>

## UMeshPaintMode::CycleMeshLODs

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 145 · prototype

```
void UMeshPaintMode::CycleMeshLODs(int32 Direction)
```

[Разбор связанной реализации](symbols-0476.md#sym-475174)

<a id="sym-475296"></a>

## UMeshPaintMode::CanCycleMeshLODs

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 146 · prototype

```
bool UMeshPaintMode::CanCycleMeshLODs() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475212)

<a id="sym-475297"></a>

## UMeshPaintMode::CycleTextures

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 147 · prototype

```
void UMeshPaintMode::CycleTextures(int32 Direction)
```

[Разбор связанной реализации](symbols-0476.md#sym-475175)

<a id="sym-475298"></a>

## UMeshPaintMode::CanCycleTextures

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 148 · prototype

```
bool UMeshPaintMode::CanCycleTextures() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475176)

<a id="sym-475299"></a>

## UMeshPaintMode::ChangeBrushRadius

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 149 · prototype

```
void UMeshPaintMode::ChangeBrushRadius(int32 Direction)
```

[Разбор связанной реализации](symbols-0476.md#sym-475177)

<a id="sym-475300"></a>

## UMeshPaintMode::ChangeBrushStrength

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 150 · prototype

```
void UMeshPaintMode::ChangeBrushStrength(int32 Direction)
```

[Разбор связанной реализации](symbols-0476.md#sym-475178)

<a id="sym-475301"></a>

## UMeshPaintMode::ChangeBrushFalloff

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 151 · prototype

```
void UMeshPaintMode::ChangeBrushFalloff(int32 Direction)
```

[Разбор связанной реализации](symbols-0476.md#sym-475179)

<a id="sym-475302"></a>

## UMeshPaintMode::CanChangeBrush

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintMode.h, строка 152 · prototype

```
bool UMeshPaintMode::CanChangeBrush() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475180)

<a id="sym-475303"></a>

## FMeshPaintingToolActionCommands::GetToolDefaultObjectList

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeCommands.cpp, строка 11 · function

```
void FMeshPaintingToolActionCommands::GetToolDefaultObjectList(TArray<UInteractiveTool * > & ToolCDOs)
```

AST · строки 11–15

```
13 Вызывает ToolCDOs.Add(GetMutableDefault<USingleSelectionTool>())
14 Вызывает ToolCDOs.Add(GetMutableDefault<UMeshVertexColorPaintingTool>())
```

<a id="sym-475304"></a>

## FMeshPaintingToolActionCommands::RegisterAllToolActions

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeCommands.cpp, строка 17 · function

```
void FMeshPaintingToolActionCommands::RegisterAllToolActions()
```

Передаёт управление FMeshPaintingToolActionCommands::Register без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает FMeshPaintingToolActionCommands::Register()
```

<a id="sym-475305"></a>

## FMeshPaintingToolActionCommands::UnregisterAllToolActions

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeCommands.cpp, строка 22 · function

```
void FMeshPaintingToolActionCommands::UnregisterAllToolActions()
```

Передаёт управление FMeshPaintingToolActionCommands::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает FMeshPaintingToolActionCommands::Unregister()
```

<a id="sym-475306"></a>

## FMeshPaintingToolActionCommands::UpdateToolCommandBinding

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeCommands.cpp, строка 27 · function

```
void FMeshPaintingToolActionCommands::UpdateToolCommandBinding(UInteractiveTool * Tool,TSharedPtr<FUICommandList> UICommandList,bool bUnbind)
```

AST · строки 27–33

```
29 Если (FMeshPaintingToolActionCommands::IsRegistered())
31   Операция — !bUnbind ? FMeshPaintingToolActionCommands::Get().BindCommandsForCurrentTool(UICommandList, Tool) : FMeshPaintingToolActionCommands::Get().UnbindActiveCommands(UICommandList)
```

<a id="sym-475307"></a>

## FMeshPaintEditorModeCommands::RegisterCommands

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeCommands.cpp, строка 35 · function

```
void FMeshPaintEditorModeCommands::RegisterCommands()
```

AST · строки 35–91

```
37 Вызывает UI_COMMAND(SelectVertex, "Select", "Select the mesh for vertex painting", EUserInterfaceActionType::ToggleButton, FInputChord())
38 Вызывает UI_COMMAND(SelectTextureColor, "Select", "Select the mesh for texture color painting", EUserInterfaceActionType::ToggleButton, FInputChord())
39 Вызывает UI_COMMAND(SelectTextureAsset, "Select", "Select the mesh for texture asset painting", EUserInterfaceActionType::ToggleButton, FInputChord())
40 Вызывает UI_COMMAND(PaintVertexColor, "Paint", "Paint the mesh vertex colors", EUserInterfaceActionType::ToggleButton, FInputChord())
41 Вызывает UI_COMMAND(PaintVertexWeight, "Paint", "Paint the mesh vertex weights", EUserInterfaceActionType::ToggleButton, FInputChord())
42 Вызывает UI_COMMAND(PaintTextureColor, "Paint", "Paint the mesh texture colors", EUserInterfaceActionType::ToggleButton, FInputChord())
43 Вызывает UI_COMMAND(PaintTextureAsset, "Paint", "Paint texture assets used by the mesh material", EUserInterfaceActionType::ToggleButton, FInputChord())
44 Вызывает UI_COMMAND(SwapColor, "Swap", "Switches the foreground and background colors used for painting", EUserInterfaceActionType::Button, FInputChord(EKeys::X))
45 Вызывает UI_COMMAND(FillVertex, "Fill", "Fills the selected meshes with the paint color", EUserInterfaceActionType::Button, FInputChord())
46 Вызывает UI_COMMAND(FillTexture, "Fill", "Fills the selected textures with the paint color", EUserInterfaceActionType::Button, FInputChord())
47 Вызывает UI_COMMAND(PropagateMesh, "ToMesh", "Applies per instance vertex colors to the source meshes", EUserInterfaceActionType::Button, FInputChord())
48 Вызывает UI_COMMAND(PropagateLODs, "ToLODs", "Applies the vertex colors from LOD0 to all LOD levels", EUserInterfaceActionType::Button, FInputChord())
49 Вызывает UI_COMMAND(SaveVertex, "Save", "Saves the source meshes for the selected mesh components", EUserInterfaceActionType::Button, FInputChord())
50 Вызывает UI_COMMAND(SaveTexture, "Save", "Saves the modified textures for the selected mesh components", EUserInterfaceActionType::Button, FInputChord())
51 Вызывает UI_COMMAND(Add, "Add", "Adds mesh paint textures to the selected mesh components to enable painting", EUserInterfaceActionType::Button, FInputChord())
52 Вызывает UI_COMMAND(RemoveVertex, "Remove", "Removes any vertex colors from the selected mesh components", EUserInterfaceActionType::Button, FInputChord())
53 Вызывает UI_COMMAND(RemoveTexture, "Remove", "Removes any mesh paint textures from the selected mesh components", EUserInterfaceActionType::Button, FInputChord())
54 Вызывает UI_COMMAND(Copy, "Copy", "Copies colors from the selected mesh components", EUserInterfaceActionType::Button, FInputChord())
55 Вызывает UI_COMMAND(Paste, "Paste", "Pastes colors on the selected mesh components", EUserInterfaceActionType::Button, FInputChord())
56 Вызывает UI_COMMAND(Import, "Import", "Imports vertex colors from a TGA texture file to the selected meshes", EUserInterfaceActionType::Button, FInputChord())
57 Вызывает UI_COMMAND(GetVertexColors, "Vertex", "Imports texture colors from vertex colors on the selected mesh components", EUserInterfaceActionType::Button, FInputChord())
58 Вызывает UI_COMMAND(GetTextureColors, "Texture", "Imports vertex colors from texture colors on the selected mesh components", EUserInterfaceActionType::Button, FInputChord())
59 Вызывает UI_COMMAND(FixVertex, "Fix", "Applies any required color data fixes to the selected mesh components", EUserInterfaceActionType::Button, FInputChord())
60 Вызывает UI_COMMAND(FixTexture, "Fix", "Applies any pending resolution change of texture color painting", EUserInterfaceActionType::Button, FInputChord())
61 Вызывает UI_COMMAND(PreviousLOD, "Previous LOD", "Cycles to the previous possible mesh LOD to paint on", EUserInterfaceActionType::Button, FInputChord(EKeys::B))
62 Вызывает UI_COMMAND(NextLOD, "Next LOD", "Cycles to the next possible mesh LOD to paint on", EUserInterfaceActionType::Button, FInputChord(EKeys::N))
63 Вызывает UI_COMMAND(PreviousTexture, "Previous Texture", "Cycle To previous texture", EUserInterfaceActionType::Button, FInputChord(EKeys::Comma))
64 Вызывает UI_COMMAND(NextTexture, "Next Texture", "Cycle To next texture", EUserInterfaceActionType::Button, FInputChord(EKeys::Period))
65 Вызывает UI_COMMAND(IncreaseBrushRadius, "Increase Brush Radius", "Increase brush radius by a percentage of its current size.", EUserInterfaceActionType::Button, FInputChord(EKeys::RightBracket))
66 Вызывает UI_COMMAND(DecreaseBrushRadius, "Decrease Brush Size", "Decrease brush radius by a percentage of its current size.", EUserInterfaceActionType::Button, FInputChord(EKeys::LeftBracket))
67 Вызывает UI_COMMAND(IncreaseBrushStrength, "Increase Brush Strength", "Increase brush strength by a fixed increment.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::RightBracket))
68 Вызывает UI_COMMAND(DecreaseBrushStrength, "Decrease Brush Strength", "Decrease brush strength by a fixed increment.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::LeftBracket))
69 Вызывает UI_COMMAND(IncreaseBrushFalloff, "Increase Brush Falloff", "Increase brush falloff by a fixed increment.", EUserInterfaceActionType::Button, FInputChord(FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::RightBracket)))
70 Вызывает UI_COMMAND(DecreaseBrushFalloff, "Decrease Brush Falloff", "Decrease brush falloff by a fixed increment.", EUserInterfaceActionType::Button, FInputChord(FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::LeftBracket)))
72 Объявляет — TArray<TSharedPtr<FUICommandInfo>> VertexColorCommands = { SelectVertex, PaintVertexColor, SwapColor, FillVertex, PropagateLODs, PropagateMesh, SaveVertex, RemoveVertex, Copy, Paste, Import, GetTextureColors, FixVertex };
75 Вызывает Commands.Add(UMeshPaintMode::MeshPaintMode_VertexColor, VertexColorCommands)
77 Объявляет — TArray<TSharedPtr<FUICommandInfo>> VertexWeightCommands = { SelectVertex, PaintVertexWeight, FillVertex, PropagateLODs, PropagateMesh, SaveVertex, RemoveVertex, Copy, Paste, Import, FixVertex };
80 Вызывает Commands.Add(UMeshPaintMode::MeshPaintMode_VertexWeights, VertexWeightCommands)
82 Объявляет — TArray<TSharedPtr<FUICommandInfo>> TextureColorCommands = { SelectTextureColor, PaintTextureColor, SwapColor, FillTexture, SaveTexture, Add, RemoveTexture, Copy, Paste, GetVertexColors, FixTexture };
85 Вызывает Commands.Add(UMeshPaintMode::MeshPaintMode_TextureColor, TextureColorCommands)
87 Объявляет — TArray<TSharedPtr<FUICommandInfo>> TextureAssetCommands = { SelectTextureAsset, PaintTextureAsset, SwapColor, FillTexture, SaveTexture };
90 Вызывает Commands.Add(UMeshPaintMode::MeshPaintMode_TextureAsset, TextureAssetCommands)
```

<a id="sym-475308"></a>

## UMeshPaintModeSubsystem::SetViewportColorMode

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeHelpers.cpp, строка 56 · function

```
void UMeshPaintModeSubsystem::SetViewportColorMode(EMeshPaintActiveMode ActiveMode,EMeshPaintDataColorViewMode ColorViewMode,FEditorViewportClient * ViewportClient,UInteractiveTool const * ActiveTool)
```

AST · строки 56–146

```
58 Если (ViewportClient->IsPerspective())
63   Если (ColorViewMode == EMeshPaintDataColorViewMode::Normal)
65     Если (ViewportClient->EngineShowFlags.VertexColors)
68       Вызывает ViewportClient->EngineShowFlags.SetVertexColors(false)
69       Записывает в ViewportClient->CurrentNaniteVisualizationMode значение NAME_None
72       Вызывает ApplyViewMode(ViewportClient->GetViewMode(), ViewportClient->IsPerspective(), ViewportClient->EngineShowFlags)
74       Вызывает MeshPaintVisualize::SetPaintMode(EMeshPaintVisualizePaintMode::VertexColor)
75       Вызывает MeshPaintVisualize::SetShowMode(EMeshPaintVisualizeShowMode::ShowAll)
76       Вызывает MeshPaintVisualize::SetChannelMode(EVertexColorViewMode::Color)
77       Вызывает MeshPaintVisualize::SetTextureAsset(nullptr)
80   Иначе
82     Вызывает ViewportClient->EngineShowFlags.SetVertexColors(true)
84     Вызывает MeshPaintVisualize::SetShowMode(EMeshPaintVisualizeShowMode::ShowSelected)
86     Выбор ветви — switch (ColorViewMode)
88       Ветка EMeshPaintDataColorViewMode::RGB
89         Вызывает MeshPaintVisualize::SetChannelMode(EVertexColorViewMode::Color)
90         Выходит из ближайшего цикла или switch — break;
91       Ветка EMeshPaintDataColorViewMode::Alpha
92         Вызывает MeshPaintVisualize::SetChannelMode(EVertexColorViewMode::Alpha)
93         Выходит из ближайшего цикла или switch — break;
94       Ветка EMeshPaintDataColorViewMode::Red
95         Вызывает MeshPaintVisualize::SetChannelMode(EVertexColorViewMode::Red)
96         Выходит из ближайшего цикла или switch — break;
97       Ветка EMeshPaintDataColorViewMode::Green
98         Вызывает MeshPaintVisualize::SetChannelMode(EVertexColorViewMode::Green)
99         Выходит из ближайшего цикла или switch — break;
100       Ветка EMeshPaintDataColorViewMode::Blue
101         Вызывает MeshPaintVisualize::SetChannelMode(EVertexColorViewMode::Blue)
102         Выходит из ближайшего цикла или switch — break;
105     Объявляет — UTexture* SelectedTexture = nullptr;
106     Объявляет — int32 UVChannel = 0;
108     Если (ActiveMode == EMeshPaintActiveMode::Texture)
110       Объявляет — UMeshTextureAssetPaintingTool const* TextureTool = Cast<UMeshTextureAssetPaintingTool>(ActiveTool);
111       Если (TextureTool != nullptr)
113         Записывает в SelectedTexture значение TextureTool->GetSelectedPaintTextureWithOverride()
114         Записывает в UVChannel значение TextureTool->GetSelectedUVChannel(nullptr)
118     Объявляет — static FName NAME_VertexColor("VertexColor");
119     Объявляет — static FName NAME_MeshPaintTexture("MeshPaintTexture");
121     Выбор ветви — switch (ActiveMode)
123       Ветка EMeshPaintActiveMode::VertexColor
124       Ветка EMeshPaintActiveMode::VertexWeights
125         Вызывает MeshPaintVisualize::SetPaintMode(EMeshPaintVisualizePaintMode::VertexColor)
126         Вызывает ViewportClient->EngineShowFlags.SetVisualizeNanite(true)
127         Записывает в ViewportClient->CurrentNaniteVisualizationMode значение NAME_VertexColor
128         Выходит из ближайшего цикла или switch — break;
129       Ветка EMeshPaintActiveMode::TextureColor
130         Вызывает MeshPaintVisualize::SetPaintMode(EMeshPaintVisualizePaintMode::TextureColor)
131         Вызывает ViewportClient->EngineShowFlags.SetVisualizeNanite(true)
132         Записывает в ViewportClient->CurrentNaniteVisualizationMode значение NAME_MeshPaintTexture
133         Выходит из ближайшего цикла или switch — break;
134       Ветка EMeshPaintActiveMode::Texture
135         Вызывает MeshPaintVisualize::SetPaintMode(EMeshPaintVisualizePaintMode::TextureAsset)
136         Вызывает ViewportClient->EngineShowFlags.SetVisualizeNanite(SelectedTexture != nullptr)
137         Записывает в ViewportClient->CurrentNaniteVisualizationMode значение SelectedTexture != nullptr ? NAME_MeshPaintTexture : NAME_None
138         Выходит из ближайшего цикла или switch — break;
141     Вызывает MeshPaintVisualize::SetTextureAsset(SelectedTexture)
142     Вызывает MeshPaintVisualize::SetTextureCoordinateIndex(UVChannel)
```

<a id="sym-475309"></a>

## UMeshPaintModeSubsystem::SetRealtimeViewport

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeHelpers.cpp, строка 148 · function

```
void UMeshPaintModeSubsystem::SetRealtimeViewport(FEditorViewportClient * ViewportClient,bool bRealtime)
```

AST · строки 148–171

```
150 Если (ViewportClient != nullptr)
152   Если (ViewportClient->IsPerspective())
154     Объявляет — static const FText SystemDisplayName = NSLOCTEXT("MeshPaint", "RealtimeOverrideMessage_MeshPaint", "Mesh Paint");
155     Если (bRealtime)
157       Если (!ViewportClient->HasRealtimeOverride(SystemDisplayName))
159         Вызывает ViewportClient->AddRealtimeOverride(bRealtime, SystemDisplayName)
162     Иначе
164       Если (ViewportClient->HasRealtimeOverride(SystemDisplayName))
166         Вызывает ViewportClient->RemoveRealtimeOverride(SystemDisplayName)
```

<a id="sym-475310"></a>

## UMeshPaintModeSubsystem::ImportVertexColorsFromTexture

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeHelpers.cpp, строка 174 · function

```
void UMeshPaintModeSubsystem::ImportVertexColorsFromTexture(UMeshComponent * MeshComponent)
```

AST · строки 174–278

```
176 Вызывает checkf(MeshComponent != nullptr, TEXT("Invalid mesh component ptr"))
179 Объявляет — FString ChosenFilename("");
180 Объявляет — FString ExtensionStr;
181 Обновляет ExtensionStr операцией += с TEXT("TGA Files|*.tga|")
183 Объявляет — FString PromptTitle("Pick TGA Texture File");
186 Объявляет — TArray<FString> Filenames;
187 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
188 Объявляет — bool bOpen = false;
189 Если (DesktopPlatform)
191   Записывает в bOpen значение DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), PromptTitle, TEXT(""), TEXT(""), *ExtensionStr, EFileDialogFlags::None, Filenames )
202 Если (bOpen && Filenames.Num() == 1)
205   Объявляет — const FString FileName = Filenames[0];
206   Объявляет — UTexture2D* ColorTexture = ImportObject<UTexture2D>(GEngine, NAME_None, RF_Public, *FileName, nullptr, nullptr, TEXT("NOMIPMAPS=1 NOCOMPRESSION=1"));
208   Если (ColorTexture && ColorTexture->Source.GetFormat() == TSF_BGRA8)
211     Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(FText::FromString(TEXT("Vertex Color Import Options"))) .SizingRule(ESizingRule::Autosized);
215     Объявляет — TSharedPtr<SImportVertexColorOptionsWindow> OptionsWindow = SNew(SImportVertexColorOptionsWindow).WidgetWindow(Window) .WidgetWindow(Window) .Component(MeshComponent) .FullPath(FText::FromString(ChosenFilename));
220     Вызывает Window->SetContent ( OptionsWindow->AsShared() )
225     Объявляет — TSharedPtr<SWindow> ParentWindow;
226     Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
228       Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
229       Записывает в ParentWindow значение MainFrame.GetParentWindow()
231     Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
233     Если (OptionsWindow->ShouldImport())
236       Объявляет — UImportVertexColorOptions* Options = OptionsWindow->GetOptions();
238       Если (MeshComponent->IsA<UStaticMeshComponent>())
240         Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(MeshComponent);
241         Если (StaticMeshComponent)
243           Если (Options->bImportToInstance)
246             Вызывает ImportVertexColorsToStaticMeshComponent(StaticMeshComponent, Options, ColorTexture)
248           Иначе
250             Если (StaticMeshComponent->GetStaticMesh())
252               Вызывает ImportVertexColorsToStaticMesh(StaticMeshComponent->GetStaticMesh(), Options, ColorTexture)
257       Иначе
257         Если (MeshComponent->IsA<USkeletalMeshComponent>())
259           Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(MeshComponent);
261           Если (SkeletalMeshComponent->GetSkeletalMeshAsset())
264             Вызывает ImportVertexColorsToSkeletalMesh(SkeletalMeshComponent->GetSkeletalMeshAsset(), Options, ColorTexture)
269   Иначе
269     Если (!ColorTexture)
273     Иначе
273       Если (ColorTexture && ColorTexture->Source.GetFormat() != TSF_BGRA8)
```

<a id="sym-475311"></a>

## UMeshPaintModeSubsystem::ImportVertexColorsFromMeshPaintTexture

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeHelpers.cpp, строка 280 · function

```
void UMeshPaintModeSubsystem::ImportVertexColorsFromMeshPaintTexture(UMeshComponent * MeshComponent)
```

AST · строки 280–298

```
282 Если (UTexture2D* Texture = Cast<UTexture2D>(MeshComponent->GetMeshPaintTexture()))
284   Ветка препроцессора — #if WITH_EDITOR
287     Вызывает Texture->BlockOnAnyAsyncBuild()
290   Объявляет — UImportVertexColorOptions* Options = NewObject<UImportVertexColorOptions>();
291   Записывает в Options->UVIndex значение MeshComponent->GetMeshPaintTextureCoordinateIndex()
293   Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(MeshComponent))
295     Вызывает ImportVertexColorsToStaticMeshComponent(StaticMeshComponent, Options, Texture)
```

<a id="sym-475312"></a>

## UMeshPaintModeSubsystem::ImportMeshPaintTextureFromVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeHelpers.cpp, строка 300 · function

```
void UMeshPaintModeSubsystem::ImportMeshPaintTextureFromVertexColors(UMeshComponent * MeshComponent)
```

AST · строки 300–367

```
302 Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(MeshComponent);
303 Если (StaticMeshComponent == nullptr)
305   Завершает вызов без значения
308 Объявляет — UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
309 Если (StaticMesh == nullptr)
311   Завершает вызов без значения
314 Объявляет — const int32 LodIndex = 0;
316 Объявляет — FStaticMeshComponentLODInfo* InstanceMeshLODInfo = StaticMeshComponent->LODData.IsValidIndex(LodIndex) ? &StaticMeshComponent->LODData[LodIndex] : nullptr;
317 Объявляет — const bool bHasPerInstanceVertexColors = InstanceMeshLODInfo != nullptr && InstanceMeshLODInfo->OverrideVertexColors != nullptr;
319 Объявляет — UE::Geometry::FStaticMeshLODResourcesToDynamicMesh::ConversionOptions ConversionOptions;
320 Записывает в ConversionOptions.bWantTangents значение false
321 Записывает в ConversionOptions.bWantMaterialIDs значение false
323 Объявляет — UE::Geometry::FDynamicMesh3 DynamicMesh;
324 Объявляет — UE::Geometry::FStaticMeshLODResourcesToDynamicMesh Converter;
325 Вызывает Converter.Convert( &StaticMesh->GetRenderData()->LODResources[LodIndex], ConversionOptions, DynamicMesh, bHasPerInstanceVertexColors, [InstanceMeshLODInfo](int32 Index) { return InstanceMeshLODInfo->OverrideVertexColors->VertexColor(Index); })
335 Объявляет — const int32 TextureSize = StaticMeshComponent->GetMeshPaintTextureResolution();
337 Объявляет — const UE::Geometry::FDynamicMeshAABBTree3 DetailSpatial(&DynamicMesh);
338 Объявляет — UE::Geometry::FMeshBakerDynamicMeshSampler DetailSampler(&DynamicMesh, &DetailSpatial);
340 Объявляет — TSharedPtr<UE::Geometry::FMeshPropertyMapEvaluator, ESPMode::ThreadSafe> PropertyEval = MakeShared<UE::Geometry::FMeshPropertyMapEvaluator, ESPMode::ThreadSafe>();
341 Записывает в PropertyEval->Property значение UE::Geometry::EMeshPropertyMapType::VertexColor
343 Объявляет — UE::Geometry::FMeshMapBaker Baker;
344 Вызывает Baker.SetTargetMesh(&DynamicMesh)
345 Вызывает Baker.SetDetailSampler(&DetailSampler)
346 Вызывает Baker.AddEvaluator(PropertyEval)
347 Вызывает Baker.SetTargetMeshUVLayer(StaticMeshComponent->GetMeshPaintTextureCoordinateIndex())
348 Вызывает Baker.SetDimensions(UE::Geometry::FImageDimensions(TextureSize, TextureSize))
349 Вызывает Baker.SetProjectionDistance(3.0f)
350 Вызывает Baker.SetSamplesPerPixel(1)
351 Вызывает Baker.SetFilter(UE::Geometry::FMeshMapBaker::EBakeFilterType::BSpline)
352 Вызывает Baker.SetGutterEnabled(true)
353 Вызывает Baker.SetGutterSize(4)
354 Вызывает Baker.Bake()
356 Объявляет — FImageView ResultImage((FLinearColor*)Baker.GetBakeResults(0)[0]->GetImageBuffer().GetData(), TextureSize, TextureSize);
357 Объявляет — FImage ConvertedImage;
358 Вызывает ResultImage.CopyTo(ConvertedImage, ERawImageFormat::BGRA8, EGammaSpace::sRGB)
360 Объявляет — UMeshPaintVirtualTexture* NewTexture = NewObject<UMeshPaintVirtualTexture>(StaticMeshComponent);
361 Вызывает NewTexture->Source.Init(ConvertedImage)
362 Записывает в NewTexture->OwningComponent значение MakeWeakObjectPtr(StaticMeshComponent)
363 Вызывает NewTexture->UpdateResource()
365 Вызывает StaticMeshComponent->Modify()
366 Вызывает StaticMeshComponent->SetMeshPaintTexture(NewTexture)
```

<a id="sym-475313"></a>

## UMeshPaintModeSubsystem::ImportMeshPaintTextureFromVertexColors::__anonae0e484c0102

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeHelpers.cpp, строка 331 · function

```
UMeshPaintModeSubsystem::ImportMeshPaintTextureFromVertexColors::__anonae0e484c0102(int32 Index)
```

Лямбда AST · строки 331–333

```
330 Захват лямбды — [InstanceMeshLODInfo]
332 Возвращает InstanceMeshLODInfo->OverrideVertexColors->VertexColor(Index)
```

<a id="sym-475314"></a>

## UMeshPaintModeSubsystem::ImportVertexColorsToSkeletalMesh

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeHelpers.cpp, строка 370 · function

```
void UMeshPaintModeSubsystem::ImportVertexColorsToSkeletalMesh(USkeletalMesh * SkeletalMesh,const UImportVertexColorOptions * Options,UTexture2D * Texture)
```

AST · строки 370–454

```
372 Вызывает checkf(SkeletalMesh && Options && Texture, TEXT("Invalid ptr"))
376 Объявляет — TArray64<uint8> SrcMipData;
377 Вызывает verify( Texture->Source.GetMipData(SrcMipData, 0) )
378 Объявляет — const uint8* MipData = SrcMipData.GetData();
380 Объявляет — TUniquePtr< FSkinnedMeshComponentRecreateRenderStateContext > RecreateRenderStateContext;
381 Объявляет — FSkeletalMeshRenderData* Resource = SkeletalMesh->GetResourceForRendering();
382 Объявляет — const int32 ImportLOD = Options->LODIndex;
383 Объявляет — const int32 UVIndex = Options->UVIndex;
384 Объявляет — const FColor ColorMask = Options->CreateColorMask();
385 Если (Resource && Resource->LODRenderData.IsValidIndex(ImportLOD))
387   Записывает в RecreateRenderStateContext значение MakeUnique<FSkinnedMeshComponentRecreateRenderStateContext>(SkeletalMesh)
388   Вызывает SkeletalMesh->Modify()
389   Вызывает SkeletalMesh->ReleaseResources()
390   Вызывает SkeletalMesh->ReleaseResourcesFence.Wait()
392   Объявляет — FSkeletalMeshLODRenderData& LODData = Resource->LODRenderData[ImportLOD];
394   Если (LODData.StaticVertexBuffers.ColorVertexBuffer.GetNumVertices() == 0)
396     Вызывает LODData.StaticVertexBuffers.ColorVertexBuffer.InitFromSingleColor(FColor::White, LODData.GetNumVertices())
397     Вызывает BeginInitResource(&LODData.StaticVertexBuffers.ColorVertexBuffer)
400   Цикл — for (uint32 VertexIndex = 0; VertexIndex < LODData.GetNumVertices(); ++VertexIndex)
402     Объявляет — const FVector2D UV = FVector2D(LODData.StaticVertexBuffers.StaticMeshVertexBuffer.GetVertexUV(VertexIndex, UVIndex));
403     Записывает в LODData.StaticVertexBuffers.ColorVertexBuffer.VertexColor(VertexIndex) значение GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->PickVertexColorFromTextureData(MipData, UV, Texture, ColorMask)
406   Вызывает SkeletalMesh->InitResources()
410 Вызывает checkf(SkeletalMesh->GetImportedModel()->LODModels.IsValidIndex(ImportLOD), TEXT("Invalid Imported Model index for vertex painting"))
411 Объявляет — FSkeletalMeshLODModel& LODModel = SkeletalMesh->GetImportedModel()->LODModels[ImportLOD];
412 Объявляет — const uint32 NumVertices = LODModel.NumVertices;
413 Цикл — for (uint32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
415   Объявляет — int32 SectionIndex = INDEX_NONE;
416   Объявляет — int32 SectionVertexIndex = INDEX_NONE;
417   Вызывает LODModel.GetSectionFromVertexIndex(VertexIndex, SectionIndex, SectionVertexIndex)
419   Объявляет — const FVector2D UV = FVector2D(LODModel.Sections[SectionIndex].SoftVertices[SectionVertexIndex].UVs[UVIndex]);
420   Записывает в LODModel.Sections[SectionIndex].SoftVertices[SectionVertexIndex].Color значение GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->PickVertexColorFromTextureData(MipData, UV, Texture, ColorMask)
424 Если (SkeletalMesh->GetAssetImportData())
426   Объявляет — UFbxSkeletalMeshImportData* ImportData = Cast<UFbxSkeletalMeshImportData>(SkeletalMesh->GetAssetImportData());
427   Если (ImportData && ImportData->VertexColorImportOption != EVertexColorImportOption::Ignore)
429     Вызывает ImportData->SetFlags(RF_Transactional)
430     Вызывает ImportData->Modify()
431     Записывает в ImportData->VertexColorImportOption значение EVertexColorImportOption::Ignore
434   Объявляет — UInterchangeAssetImportData* InterchangeAssetImportData = Cast<UInterchangeAssetImportData>(SkeletalMesh->GetAssetImportData());
435   Если (InterchangeAssetImportData)
437     Объявляет — TArray<UObject*> Pipelines = InterchangeAssetImportData->GetPipelines();
438     Перебор — for (UObject* PipelineBase : Pipelines)
440       Объявляет — UInterchangeGenericAssetsPipeline* GenericAssetPipeline = Cast<UInterchangeGenericAssetsPipeline>(PipelineBase);
442       Если (GenericAssetPipeline)
444         Если (GenericAssetPipeline->CommonMeshesProperties && GenericAssetPipeline->CommonMeshesProperties->VertexColorImportOption != EInterchangeVertexColorImportOption::IVCIO_Ignore)
446           Вызывает GenericAssetPipeline->SetFlags(RF_Transactional)
447           Вызывает GenericAssetPipeline->Modify()
448           Записывает в GenericAssetPipeline->CommonMeshesProperties->VertexColorImportOption значение EInterchangeVertexColorImportOption::IVCIO_Ignore
```

<a id="sym-475315"></a>

## UMeshPaintModeSubsystem::RetrieveViewportPaintRays

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeHelpers.cpp, строка 457 · function

```
bool UMeshPaintModeSubsystem::RetrieveViewportPaintRays(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI,TArray<FPaintRay> & OutPaintRays)
```

AST · строки 457–494

```
459 Вызывает checkf(View && Viewport && PDI, TEXT("Invalid Viewport data"))
460 Объявляет — FEditorViewportClient* ViewportClient = (FEditorViewportClient*)Viewport->GetClient();
461 Вызывает checkf(ViewportClient != nullptr, TEXT("Unable to retrieve viewport client"))
463 Если (ViewportClient->IsPerspective())
468   Если (Viewport->IsCursorVisible())
470     Если (!PDI->IsHitTesting())
473       Объявляет — FIntPoint MousePosition;
474       Вызывает Viewport->GetMousePos(MousePosition)
477       Если ((MousePosition.X >= 0 && MousePosition.Y >= 0 && MousePosition.X < (int32)Viewport->GetSizeXY().X && MousePosition.Y < (int32)Viewport->GetSizeXY().Y))
480         Объявляет — FViewportCursorLocation MouseViewportRay(View, ViewportClient, MousePosition.X, MousePosition.Y);
482         Объявляет — FPaintRay& NewPaintRay = *new(OutPaintRays) FPaintRay();
483         Записывает в NewPaintRay.CameraLocation значение View->ViewMatrices.GetViewOrigin()
484         Записывает в NewPaintRay.RayStart значение MouseViewportRay.GetOrigin()
485         Записывает в NewPaintRay.RayDirection значение MouseViewportRay.GetDirection()
486         Записывает в NewPaintRay.ViewportInteractor значение nullptr
493 Возвращает false
```

<a id="sym-475316"></a>

## UMeshPaintModeSubsystem::ImportVertexColorsToStaticMesh

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeHelpers.cpp, строка 497 · function

```
void UMeshPaintModeSubsystem::ImportVertexColorsToStaticMesh(UStaticMesh * StaticMesh,const UImportVertexColorOptions * Options,UTexture2D * Texture)
```

AST · строки 497–541

```
499 Вызывает checkf(StaticMesh && Options && Texture, TEXT("Invalid ptr"))
503 Объявляет — TArray64<uint8> SrcMipData;
504 Вызывает verify( Texture->Source.GetMipData(SrcMipData, 0) )
505 Объявляет — const uint8* MipData = SrcMipData.GetData();
507 Объявляет — TUniquePtr< FStaticMeshComponentRecreateRenderStateContext > RecreateRenderStateContext = MakeUnique<FStaticMeshComponentRecreateRenderStateContext>(StaticMesh);
508 Объявляет — const int32 ImportLOD = Options->LODIndex;
509 Объявляет — FStaticMeshLODResources& LODModel = StaticMesh->GetRenderData()->LODResources[ImportLOD];
512 Вызывает StaticMesh->Modify()
515 Вызывает StaticMesh->ReleaseResources()
519 Вызывает StaticMesh->ReleaseResourcesFence.Wait()
521 Если (LODModel.VertexBuffers.ColorVertexBuffer.GetNumVertices() == 0)
524   Вызывает LODModel.VertexBuffers.ColorVertexBuffer.InitFromSingleColor(FColor::White, LODModel.GetNumVertices())
527   Вызывает BeginInitResource(&LODModel.VertexBuffers.ColorVertexBuffer)
530 Объявляет — const int32 UVIndex = Options->UVIndex;
531 Объявляет — const FColor ColorMask = Options->CreateColorMask();
532 Цикл — for (uint32 VertexIndex = 0; VertexIndex < LODModel.VertexBuffers.StaticMeshVertexBuffer.GetNumVertices(); ++VertexIndex)
534   Объявляет — const FVector2D UV = FVector2D(LODModel.VertexBuffers.StaticMeshVertexBuffer.GetVertexUV(VertexIndex, UVIndex));
535   Записывает в LODModel.VertexBuffers.ColorVertexBuffer.VertexColor(VertexIndex) значение GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->PickVertexColorFromTextureData(MipData, UV, Texture, ColorMask)
540 Вызывает StaticMesh->InitResources()
```

<a id="sym-475317"></a>

## UMeshPaintModeSubsystem::ImportVertexColorsToStaticMeshComponent

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeHelpers.cpp, строка 543 · function

```
void UMeshPaintModeSubsystem::ImportVertexColorsToStaticMeshComponent(UStaticMeshComponent * StaticMeshComponent,const UImportVertexColorOptions * Options,UTexture2D * Texture)
```

AST · строки 543–612

```
545 Вызывает checkf(StaticMeshComponent && Options && Texture, TEXT("Invalid ptr"))
549 Объявляет — TArray64<uint8> SrcMipData;
550 Вызывает verify( Texture->Source.GetMipData(SrcMipData, 0) )
551 Объявляет — const uint8* MipData = SrcMipData.GetData();
553 Объявляет — TUniquePtr< FComponentReregisterContext > ComponentReregisterContext;
554 Объявляет — const UStaticMesh* Mesh = StaticMeshComponent->GetStaticMesh();
555 Если (Mesh)
557   Записывает в ComponentReregisterContext значение MakeUnique<FComponentReregisterContext>(StaticMeshComponent)
558   Вызывает StaticMeshComponent->Modify()
560   Объявляет — const int32 ImportLOD = Options->LODIndex;
561   Объявляет — const FStaticMeshLODResources& LODModel = Mesh->GetRenderData()->LODResources[ImportLOD];
563   Если (!StaticMeshComponent->LODData.IsValidIndex(ImportLOD))
565     Вызывает StaticMeshComponent->SetLODDataCount(ImportLOD + 1, StaticMeshComponent->LODData.Num())
568   Объявляет — FStaticMeshComponentLODInfo& InstanceMeshLODInfo = StaticMeshComponent->LODData[ImportLOD];
570   Если (InstanceMeshLODInfo.OverrideVertexColors)
572     Вызывает InstanceMeshLODInfo.ReleaseOverrideVertexColorsAndBlock()
576   Записывает в InstanceMeshLODInfo.OverrideVertexColors значение new FColorVertexBuffer
578   Если ((int32)LODModel.VertexBuffers.ColorVertexBuffer.GetNumVertices() == LODModel.GetNumVertices())
581     Вызывает InstanceMeshLODInfo.OverrideVertexColors->InitFromColorArray(&LODModel.VertexBuffers.ColorVertexBuffer.VertexColor(0), LODModel.GetNumVertices())
583   Иначе
586     Вызывает InstanceMeshLODInfo.OverrideVertexColors->InitFromSingleColor(FColor::White, LODModel.GetNumVertices())
589   Если (ImportLOD > 0)
591     Записывает в StaticMeshComponent->bCustomOverrideVertexColorPerLOD значение true
594   Объявляет — const int32 UVIndex = Options->UVIndex;
595   Объявляет — const FColor ColorMask = Options->CreateColorMask();
596   Цикл — for (uint32 VertexIndex = 0; VertexIndex < LODModel.VertexBuffers.StaticMeshVertexBuffer.GetNumVertices(); ++VertexIndex)
598     Объявляет — const FVector2D UV = FVector2D(LODModel.VertexBuffers.StaticMeshVertexBuffer.GetVertexUV(VertexIndex, UVIndex));
599     Записывает в InstanceMeshLODInfo.OverrideVertexColors->VertexColor(VertexIndex) значение GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->PickVertexColorFromTextureData(MipData, UV, Texture, ColorMask)
603   Вызывает InstanceMeshLODInfo.PaintedVertices.Empty()
604   Вызывает StaticMeshComponent->CachePaintedDataIfNecessary()
606   Вызывает BeginInitResource(InstanceMeshLODInfo.OverrideVertexColors)
608 Иначе
```

<a id="sym-475318"></a>

## UMeshPaintModeSubsystem::PropagateVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeHelpers.cpp, строка 614 · function

```
void UMeshPaintModeSubsystem::PropagateVertexColors(const TArray<UStaticMeshComponent * > StaticMeshComponents)
```

AST · строки 614–647

```
616 Объявляет — bool SomePaintWasPropagated = false;
617 Объявляет — TUniquePtr< FComponentReregisterContext > ComponentReregisterContext;
618 Перебор — for (UStaticMeshComponent* Component : StaticMeshComponents)
620   Вызывает checkf(Component != nullptr, TEXT("Invalid Static Mesh Component"))
621   Объявляет — UStaticMesh* Mesh = Component->GetStaticMesh();
622   Цикл — for (int32 LODIndex = 0; LODIndex < Mesh->GetRenderData()->LODResources.Num(); LODIndex++)
625     Если (Component->LODData.IsValidIndex(LODIndex))
627       Объявляет — FStaticMeshComponentLODInfo& InstanceMeshLODInfo = Component->LODData[LODIndex];
628       Если (InstanceMeshLODInfo.OverrideVertexColors)
630         Вызывает Mesh->Modify()
632         Если (GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->PropagateColorsToRawMesh(Mesh, LODIndex, InstanceMeshLODInfo))
634           Записывает в SomePaintWasPropagated значение true
640   Если (SomePaintWasPropagated)
642     Записывает в ComponentReregisterContext значение MakeUnique<FComponentReregisterContext>(Component)
643     Вызывает GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->RemoveComponentInstanceVertexColors(Component)
644     Вызывает Mesh->Build()
```

<a id="sym-475319"></a>

## UMeshPaintModeSubsystem::CanPropagateVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeHelpers.cpp, строка 649 · function

```
bool UMeshPaintModeSubsystem::CanPropagateVertexColors(TArray<UStaticMeshComponent * > & StaticMeshComponents,TArray<UStaticMesh * > & StaticMeshes,int32 NumInstanceVertexColorBytes)
```

AST · строки 649–686

```
651 Объявляет — bool bValid = StaticMeshComponents.Num() > 0;
652 Перебор — for (const UStaticMeshComponent* Component : StaticMeshComponents)
654   Объявляет — UStaticMesh* StaticMesh = Component->GetStaticMesh();
656   Объявляет — const bool bDuplicateSelection = StaticMesh != nullptr && StaticMeshes.Contains(StaticMesh);
658   Если (bDuplicateSelection)
660     Записывает в bValid значение false
661     Выходит из ближайшего цикла или switch — break;
664   Если (StaticMesh != nullptr)
667     Если (StaticMesh->GetOutermost()->bIsCookedForEditor)
669       Записывает в bValid значение false
670       Выходит из ближайшего цикла или switch — break;
673     Вызывает StaticMeshes.AddUnique(StaticMesh)
676   Объявляет — int32 CachedLODIndex = 0;
677   Если (UMeshVertexColorPaintingTool* ColorPaintingTool = Cast<UMeshVertexColorPaintingTool>(UMeshPaintMode::GetMeshPaintMode()->GetToolManager()->GetActiveTool(EToolSide::Left)))
679     Записывает в CachedLODIndex значение ColorPaintingTool->GetCachedLODIndex()
682   Вызывает GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->GetInstanceColorDataInfo(Component, CachedLODIndex, NumInstanceVertexColorBytes)
685 Возвращает bValid && (NumInstanceVertexColorBytes > 0)
```

<a id="sym-475320"></a>

## UMeshPaintModeSubsystem::CopyVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeHelpers.cpp, строка 688 · function

```
void UMeshPaintModeSubsystem::CopyVertexColors(const TArray<UStaticMeshComponent * > StaticMeshComponents,TArray<FPerComponentVertexColorData> & CopiedVertexColors)
```

AST · строки 688–733

```
690 Перебор — for (UStaticMeshComponent* Component : StaticMeshComponents)
693   Вызывает checkf(Component != nullptr, TEXT("Invalid Static Mesh Component"))
694   Объявляет — const UStaticMesh* StaticMesh = Component->GetStaticMesh();
695   Вызывает ensure(StaticMesh != nullptr)
696   Если (StaticMesh)
699     Объявляет — FPerComponentVertexColorData ComponentData(StaticMesh, Component->GetBlueprintCreatedComponentIndex());
700     Объявляет — const int32 NumLODs = StaticMesh->GetNumLODs();
701     Вызывает ComponentData.PerLODVertexColorData.AddDefaulted(NumLODs)
704     Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
706       Объявляет — FPerLODVertexColorData& LODData = ComponentData.PerLODVertexColorData[LODIndex];
708       Объявляет — TArray<FColor> ColorData;
709       Объявляет — TArray<FVector> VertexData;
711       Если (Component->LODData.IsValidIndex(LODIndex) && (Component->LODData[LODIndex].OverrideVertexColors != nullptr))
713         Записывает в ColorData значение GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->GetInstanceColorDataForLOD(Component, LODIndex)
715       Иначе
717         Записывает в ColorData значение GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->GetColorDataForLOD(StaticMesh, LODIndex)
719       Записывает в VertexData значение GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->GetVerticesForLOD(StaticMesh, LODIndex)
721       Объявляет — const bool bValidColorData = VertexData.Num() == ColorData.Num();
722       Цикл — for (int32 VertexIndex = 0; VertexIndex < VertexData.Num(); ++VertexIndex)
724         Объявляет — const FColor& Color = bValidColorData ? ColorData[VertexIndex] : FColor::White;
725         Вызывает LODData.ColorsByIndex.Add(Color)
726         Вызывает LODData.ColorsByPosition.Add(VertexData[VertexIndex], Color)
730     Вызывает CopiedVertexColors.Add(ComponentData)
```

<a id="sym-475321"></a>

## UMeshPaintModeSubsystem::CanCopyInstanceVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeHelpers.cpp, строка 735 · function

```
bool UMeshPaintModeSubsystem::CanCopyInstanceVertexColors(const TArray<UStaticMeshComponent * > & StaticMeshComponents,int32 PaintingMeshLODIndex)
```

AST · строки 735–776

```
738 Объявляет — TArray<const UStaticMesh*> ContainedMeshes;
740 Объявляет — bool bValidSelection = true;
741 Перебор — for (UStaticMeshComponent* Component : StaticMeshComponents)
743   Вызывает checkf(Component != nullptr, TEXT("Invalid Static Mesh Component"))
744   Если (Component->GetStaticMesh() != nullptr)
746     Объявляет — const UStaticMesh* StaticMesh = Component->GetStaticMesh();
747     Если (!ContainedMeshes.Contains(StaticMesh))
749       Вызывает ContainedMeshes.Add(StaticMesh)
751     Иначе
753       Записывает в bValidSelection значение false
754       Выходит из ближайшего цикла или switch — break;
759 Объявляет — int32 NumValidMeshes = 0;
761 Перебор — for (UStaticMeshComponent* Component : StaticMeshComponents)
763   Вызывает checkf(Component != nullptr, TEXT("Invalid Static Mesh Component"))
764   Если (Component->GetStaticMesh() != nullptr && Component->GetStaticMesh()->GetNumLODs() > (int32)PaintingMeshLODIndex)
766     Объявляет — uint32 BufferSize = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->GetVertexColorBufferSize(Component, PaintingMeshLODIndex, true);
768     Если (BufferSize > 0)
770       Операция — ++NumValidMeshes
775 Возвращает bValidSelection && (NumValidMeshes != 0)
```

<a id="sym-475322"></a>

## UMeshPaintModeSubsystem::PasteVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeHelpers.cpp, строка 778 · function

```
void UMeshPaintModeSubsystem::PasteVertexColors(const TArray<UStaticMeshComponent * > & StaticMeshComponents,TArray<FPerComponentVertexColorData> & CopiedColorsByComponent)
```

AST · строки 778–852

```
780 Перебор — for (UStaticMeshComponent* Component : StaticMeshComponents)
782   Объявляет — TUniquePtr< FComponentReregisterContext > ComponentReregisterContext;
783   Вызывает checkf(Component != nullptr, TEXT("Invalid Static Mesh Component"))
784   Объявляет — UStaticMesh* Mesh = Component->GetStaticMesh();
785   Если (Mesh && Mesh->GetNumLODs() > 0)
788     Объявляет — const int32 BlueprintCreatedComponentIndex = Component->GetBlueprintCreatedComponentIndex();
789     Объявляет — FPerComponentVertexColorData* PasteColors = CopiedColorsByComponent.FindByPredicate([=](const FPerComponentVertexColorData& ComponentData) { return (ComponentData.OriginalMesh.Get() == Mesh && ComponentData.ComponentIndex == BlueprintCreatedComponentIndex); });
794     Если (PasteColors)
796       Записывает в ComponentReregisterContext значение MakeUnique<FComponentReregisterContext>(Component)
798       Объявляет — const int32 NumLods = Mesh->GetNumLODs();
799       Вызывает Component->SetFlags(RF_Transactional)
800       Вызывает Component->Modify()
801       Вызывает Component->SetLODDataCount(NumLods, NumLods)
803       Вызывает GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->RemoveComponentInstanceVertexColors(Component)
806       Цикл — for (int32 LODIndex = 0; LODIndex < NumLods; ++LODIndex)
808         Объявляет — FStaticMeshLODResources& LodRenderData = Mesh->GetRenderData()->LODResources[LODIndex];
809         Объявляет — FStaticMeshComponentLODInfo& ComponentLodInfo = Component->LODData[LODIndex];
811         Объявляет — const int32 NumLodsInCopyBuffer = PasteColors->PerLODVertexColorData.Num();
812         Если (LODIndex >= NumLodsInCopyBuffer)
816           Вызывает GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->SetInstanceColorDataForLOD(Component, LODIndex, FColor::White, FColor::White)
818         Иначе
820           Объявляет — FPerLODVertexColorData& LODData = PasteColors->PerLODVertexColorData[LODIndex];
821           Объявляет — const int32 NumLODVertices = LodRenderData.GetNumVertices();
823           Если (NumLODVertices == LODData.ColorsByIndex.Num())
825             Вызывает GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->SetInstanceColorDataForLOD(Component, LODIndex, LODData.ColorsByIndex)
827           Иначе
830             Объявляет — TArray<FColor> PositionMatchedColors;
831             Вызывает PositionMatchedColors.Empty(NumLODVertices)
833             Цикл — for (int32 VertexIndex = 0; VertexIndex < NumLODVertices; ++VertexIndex)
836               Объявляет — const FVector& Vertex = (FVector)LodRenderData.VertexBuffers.PositionVertexBuffer.VertexPosition(VertexIndex);
837               Объявляет — const FColor* FoundColor = LODData.ColorsByPosition.Find(Vertex);
838               Вызывает PositionMatchedColors.Add(FoundColor ? *FoundColor : FColor::White)
841             Вызывает GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->SetInstanceColorDataForLOD(Component, LODIndex, PositionMatchedColors)
847       Вызывает Component->CachePaintedDataIfNecessary()
848       Записывает в Component->StaticMeshDerivedDataKey значение Mesh->GetRenderData()->DerivedDataKey
```

<a id="sym-475323"></a>

## UMeshPaintModeSubsystem::PasteVertexColors::__anonae0e484c0202

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeHelpers.cpp, строка 790 · function

```
UMeshPaintModeSubsystem::PasteVertexColors::__anonae0e484c0202(const FPerComponentVertexColorData& ComponentData)
```

Лямбда AST · строки 790–792

```
789 Захват лямбды — [=]
791 Возвращает (ComponentData.OriginalMesh.Get() == Mesh && ComponentData.ComponentIndex == BlueprintCreatedComponentIndex)
```

<a id="sym-475324"></a>

## UMeshPaintModeSubsystem::CanPasteInstanceVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeHelpers.cpp, строка 854 · function

```
bool UMeshPaintModeSubsystem::CanPasteInstanceVertexColors(const TArray<UStaticMeshComponent * > & StaticMeshComponents,const TArray<FPerComponentVertexColorData> & CopiedColorsByComponent)
```

AST · строки 854–880

```
856 Объявляет — bool bValidForPasting = false;
858 Перебор — for (UStaticMeshComponent* Component : StaticMeshComponents)
860   Вызывает checkf(Component != nullptr, TEXT("Invalid Static Mesh Component"))
861   Объявляет — UStaticMesh* Mesh = Component->GetStaticMesh();
862   Если (Mesh && Mesh->GetNumLODs() > 0)
865     Объявляет — const int32 BlueprintCreatedComponentIndex = Component->GetBlueprintCreatedComponentIndex();
866     Объявляет — const FPerComponentVertexColorData* PasteColors = CopiedColorsByComponent.FindByPredicate([=](const FPerComponentVertexColorData& ComponentData) { return (ComponentData.OriginalMesh.Get() == Mesh && ComponentData.ComponentIndex == BlueprintCreatedComponentIndex); });
871     Если (PasteColors)
873       Записывает в bValidForPasting значение true
874       Выходит из ближайшего цикла или switch — break;
879 Возвращает bValidForPasting
```

<a id="sym-475325"></a>

## UMeshPaintModeSubsystem::CanPasteInstanceVertexColors::__anonae0e484c0302

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeHelpers.cpp, строка 867 · function

```
UMeshPaintModeSubsystem::CanPasteInstanceVertexColors::__anonae0e484c0302(const FPerComponentVertexColorData& ComponentData)
```

Лямбда AST · строки 867–869

```
866 Захват лямбды — [=]
868 Возвращает (ComponentData.OriginalMesh.Get() == Mesh && ComponentData.ComponentIndex == BlueprintCreatedComponentIndex)
```

<a id="sym-475326"></a>

## UMeshPaintModeSubsystem::RemovePerLODColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeHelpers.cpp, строка 882 · function

```
void UMeshPaintModeSubsystem::RemovePerLODColors(const TArray<UMeshComponent * > & PaintableComponents)
```

AST · строки 882–915

```
885 Перебор — for (UMeshComponent* SelectedComponent : PaintableComponents)
887   Объявляет — UStaticMeshComponent *StaticMeshComponent = Cast<UStaticMeshComponent>(SelectedComponent);
888   Если (StaticMeshComponent && StaticMeshComponent->GetStaticMesh())
891     Вызывает StaticMeshComponent->Modify()
896     Если (StaticMeshComponent->IsRenderStateCreated())
899       Объявляет — FComponentReregisterContext ComponentReregisterContext(StaticMeshComponent);
901       Цикл — for (int32 LODIndex = 1; LODIndex < StaticMeshComponent->LODData.Num(); ++LODIndex)
903         Вызывает StaticMeshComponent->RemoveInstanceVertexColorsFromLOD(LODIndex)
906     Иначе
908       Цикл — for (int32 LODIndex = 1; LODIndex < StaticMeshComponent->LODData.Num(); ++LODIndex)
910         Вызывает StaticMeshComponent->RemoveInstanceVertexColorsFromLOD(LODIndex)
```

<a id="sym-475327"></a>

## UMeshPaintModeSubsystem::CanFixTextureColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeHelpers.cpp, строка 917 · function

```
bool UMeshPaintModeSubsystem::CanFixTextureColors(const TArray<UMeshComponent * > & Components)
```

AST · строки 917–936

```
919 Перебор — for (UMeshComponent* Component : Components)
921   Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component))
923     Если (UTexture* Texture = StaticMeshComponent->GetMeshPaintTexture())
925       Если (StaticMeshComponent->CanMeshPaintTextureColors())
927         Если (StaticMeshComponent->GetMeshPaintTextureResolution() != Texture->Source.GetSizeX())
929           Возвращает true
935 Возвращает false
```

<a id="sym-475328"></a>

## UMeshPaintModeSubsystem::FixTextureColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeHelpers.cpp, строка 938 · function

```
void UMeshPaintModeSubsystem::FixTextureColors(const TArray<UMeshComponent * > & Components)
```

AST · строки 938–963

```
940 Перебор — for (UMeshComponent* Component : Components)
942   Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component))
944     Если (UTexture* Texture = StaticMeshComponent->GetMeshPaintTexture())
946       Объявляет — int32 TextureResolution = StaticMeshComponent->GetMeshPaintTextureResolution();
947       Если (TextureResolution != Texture->Source.GetSizeX())
949         Объявляет — FImage Image;
950         Если (Texture->Source.GetMipImage(Image, 0))
952           Объявляет — FImage ResizedImage(TextureResolution, TextureResolution, Image.NumSlices, Image.Format, Image.GammaSpace);
953           Вызывает FImageCore::ResizeImage(Image, ResizedImage)
955           Вызывает Texture->Modify()
956           Вызывает Texture->Source.Init(ResizedImage)
957           Вызывает Texture->PostEditChange()
```

<a id="sym-475329"></a>

## UMeshPaintModeSubsystem::SwapColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeHelpers.cpp, строка 965 · function

```
void UMeshPaintModeSubsystem::SwapColors()
```

AST · строки 965–975

```
967 Если (UMeshPaintingToolProperties* Settings = UMeshPaintMode::GetToolProperties())
969   Вызывает Settings->Modify()
971   Объявляет — FLinearColor TempPaintColor = Settings->PaintColor;
972   Записывает в Settings->PaintColor значение Settings->EraseColor
973   Записывает в Settings->EraseColor значение TempPaintColor
```

<a id="sym-475330"></a>

## FMeshPaintModeToolkit::~FMeshPaintModeToolkit

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeToolkit.cpp, строка 10 · function

```
FMeshPaintModeToolkit::~FMeshPaintModeToolkit()
```

AST · строки 10–13

```
12 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext()->OnToolNotificationMessage.RemoveAll(this)
```

<a id="sym-475331"></a>

## FMeshPaintModeToolkit::Init

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeToolkit.cpp, строка 15 · function

```
void FMeshPaintModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

AST · строки 15–20

```
17 Вызывает FModeToolkit::Init(InitToolkitHost, InOwningMode)
19 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext()->OnToolNotificationMessage.AddSP(this, &FMeshPaintModeToolkit::SetActiveToolMessage)
```

<a id="sym-475332"></a>

## FMeshPaintModeToolkit::GetToolkitFName

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeToolkit.cpp, строка 22 · function

```
FName FMeshPaintModeToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами  "MeshPaintMode" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает FName( "MeshPaintMode" )
```

<a id="sym-475333"></a>

## FMeshPaintModeToolkit::GetBaseToolkitName

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeToolkit.cpp, строка 27 · function

```
FText FMeshPaintModeToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами  "ToolkitName", "Mesh Paint Mode" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает LOCTEXT( "ToolkitName", "Mesh Paint Mode" )
```

<a id="sym-475334"></a>

## FMeshPaintModeToolkit::GetToolPaletteNames

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeToolkit.cpp, строка 32 · function

```
void FMeshPaintModeToolkit::GetToolPaletteNames(TArray<FName> & PaletteNames) const
```

AST · строки 32–38

```
34 Вызывает PaletteNames.Add(UMeshPaintMode::MeshPaintMode_VertexColor)
35 Вызывает PaletteNames.Add(UMeshPaintMode::MeshPaintMode_VertexWeights)
36 Вызывает PaletteNames.Add(UMeshPaintMode::MeshPaintMode_TextureColor)
37 Вызывает PaletteNames.Add(UMeshPaintMode::MeshPaintMode_TextureAsset)
```

<a id="sym-475335"></a>

## FMeshPaintModeToolkit::GetToolPaletteDisplayName

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeToolkit.cpp, строка 41 · function

```
FText FMeshPaintModeToolkit::GetToolPaletteDisplayName(FName Palette) const
```

AST · строки 41–60

```
43 Если (Palette == UMeshPaintMode::MeshPaintMode_VertexColor)
45   Возвращает LOCTEXT("MeshPaintMode_VertexColor", "Vertex\nColor")
47 Если (Palette == UMeshPaintMode::MeshPaintMode_VertexWeights)
49   Возвращает LOCTEXT("MeshPaintMode_VertexWeights", "Vertex\nWeights")
51 Если (Palette == UMeshPaintMode::MeshPaintMode_TextureColor)
53   Возвращает LOCTEXT("MeshPaintMode_TextureColor", "Texture\nColor")
55 Если (Palette == UMeshPaintMode::MeshPaintMode_TextureAsset)
57   Возвращает LOCTEXT("MeshPaintMode_TextureAsset", "Textures")
59 Возвращает FText()
```

<a id="sym-475336"></a>

## FMeshPaintModeToolkit::GetActiveToolDisplayName

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeToolkit.cpp, строка 62 · function

```
FText FMeshPaintModeToolkit::GetActiveToolDisplayName() const
```

AST · строки 62–70

```
64 Если (UInteractiveTool* ActiveTool = GetScriptableEditorMode()->GetToolManager()->GetActiveTool(EToolSide::Left))
66   Возвращает ActiveTool->GetClass()->GetDisplayNameText()
69 Возвращает LOCTEXT("MeshPaintNoActiveTool", "Mesh Paint")
```

<a id="sym-475337"></a>

## FMeshPaintModeToolkit::GetActiveToolMessage

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeToolkit.cpp, строка 72 · function

```
FText FMeshPaintModeToolkit::GetActiveToolMessage() const
```

AST · строки 72–79

```
74 Если (UInteractiveTool* ActiveTool = GetScriptableEditorMode()->GetToolManager()->GetActiveTool(EToolSide::Left))
76   Возвращает ActiveToolMessageCache
78 Возвращает LOCTEXT("MeshPaintDefaultMessage", "Select a mesh.")
```

<a id="sym-475338"></a>

## FMeshPaintModeToolkit::SetActiveToolMessage

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeToolkit.cpp, строка 81 · function

```
void FMeshPaintModeToolkit::SetActiveToolMessage(const FText & Message)
```

Выполняет присваивание ActiveToolMessageCache из Message. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–84

```
83 Записывает в ActiveToolMessageCache значение Message
```

<a id="sym-475339"></a>

## FMeshPaintModeToolkit::FMeshPaintModeToolkit

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeToolkit.h, строка 14 · function

```
FMeshPaintModeToolkit::FMeshPaintModeToolkit()
```

AST · строки 14–15

```
15 Пустое тело функции.
```

<a id="sym-475340"></a>

## FMeshPaintModeToolkit::~FMeshPaintModeToolkit

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeToolkit.h, строка 17 · prototype

```
FMeshPaintModeToolkit::~FMeshPaintModeToolkit()
```

[Разбор связанной реализации](symbols-0476.md#sym-475330)

<a id="sym-475341"></a>

## FMeshPaintModeToolkit::Init

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeToolkit.h, строка 20 · prototype

```
void FMeshPaintModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

[Разбор связанной реализации](symbols-0476.md#sym-475331)

Комментарий исходника

```
FModeToolkit interface
```

<a id="sym-475342"></a>

## FMeshPaintModeToolkit::GetToolkitFName

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeToolkit.h, строка 23 · prototype

```
FName FMeshPaintModeToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475332)

Комментарий исходника

```
IToolkit overrides
```

<a id="sym-475343"></a>

## FMeshPaintModeToolkit::GetBaseToolkitName

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeToolkit.h, строка 24 · prototype

```
FText FMeshPaintModeToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475333)

<a id="sym-475344"></a>

## FMeshPaintModeToolkit::GetToolPaletteNames

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeToolkit.h, строка 25 · prototype

```
void FMeshPaintModeToolkit::GetToolPaletteNames(TArray<FName> & PaletteNames) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475334)

<a id="sym-475345"></a>

## FMeshPaintModeToolkit::GetToolPaletteDisplayName

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeToolkit.h, строка 26 · prototype

```
FText FMeshPaintModeToolkit::GetToolPaletteDisplayName(FName Palette) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475335)

<a id="sym-475346"></a>

## FMeshPaintModeToolkit::GetActiveToolDisplayName

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeToolkit.h, строка 28 · prototype

```
FText FMeshPaintModeToolkit::GetActiveToolDisplayName() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475336)

<a id="sym-475347"></a>

## FMeshPaintModeToolkit::GetActiveToolMessage

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeToolkit.h, строка 29 · prototype

```
FText FMeshPaintModeToolkit::GetActiveToolMessage() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475337)

<a id="sym-475348"></a>

## FMeshPaintModeToolkit::SetActiveToolMessage

Plugins/MeshPainting/Source/MeshPaintEditorMode/Private/MeshPaintModeToolkit.h, строка 31 · prototype

```
void FMeshPaintModeToolkit::SetActiveToolMessage(const FText &)
```

[Разбор связанной реализации](symbols-0476.md#sym-475338)

<a id="sym-475349"></a>

## FMeshPaintEditorModeCommands::FMeshPaintEditorModeCommands

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeCommands.h, строка 13 · function

```
FMeshPaintEditorModeCommands::FMeshPaintEditorModeCommands()
```

AST · строки 13–20

```
13 Инициализирует — : TCommands<FMeshPaintEditorModeCommands> ( "MeshPaint", NSLOCTEXT("MeshPaintEditorMode", "MeshPaintingModeCommands", "Mesh Painting Mode"), NAME_None, FAppStyle::GetAppStyleSetName() )
20 Пустое тело функции.
```

<a id="sym-475350"></a>

## FMeshPaintEditorModeCommands::RegisterCommands

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeCommands.h, строка 25 · prototype

```
void FMeshPaintEditorModeCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0476.md#sym-475307)

Комментарий исходника

```
Initialize commands
```

<a id="sym-475351"></a>

## FMeshPaintEditorModeCommands::GetCommands

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeCommands.h, строка 27 · function

```
TMap<FName,TArray<TSharedPtr<FUICommandInfo>>> FMeshPaintEditorModeCommands::GetCommands()
```

AST · строки 27–30

```
29 Возвращает FMeshPaintEditorModeCommands::Get().Commands
```

<a id="sym-475352"></a>

## FMeshPaintingToolActionCommands::FMeshPaintingToolActionCommands

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeCommands.h, строка 79 · function

```
FMeshPaintingToolActionCommands::FMeshPaintingToolActionCommands()
```

AST · строки 79–87

```
79 Инициализирует — : TInteractiveToolCommands<FMeshPaintingToolActionCommands>( "MeshPaintingTools", // Context name for fast lookup NSLOCTEXT("MeshPaintEditorMode", "MeshPaintingToolsCommands", "Mesh Painting Tools"), // Localized context name for displaying NAME_None, // Parent FAppStyle::GetAppStyleSetName() // Icon Style Set )
86 Пустое тело функции.
```

<a id="sym-475353"></a>

## FMeshPaintingToolActionCommands::GetToolDefaultObjectList

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeCommands.h, строка 89 · prototype

```
void FMeshPaintingToolActionCommands::GetToolDefaultObjectList(TArray<UInteractiveTool * > & ToolCDOs)
```

[Разбор связанной реализации](symbols-0476.md#sym-475303)

<a id="sym-475354"></a>

## FMeshPaintingToolActionCommands::RegisterAllToolActions

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeCommands.h, строка 99 · prototype

```
void FMeshPaintingToolActionCommands::RegisterAllToolActions()
```

[Разбор связанной реализации](symbols-0476.md#sym-475304)

Комментарий исходника

```
Register all Tool command sets. Call this in module startup
```

<a id="sym-475355"></a>

## FMeshPaintingToolActionCommands::UnregisterAllToolActions

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeCommands.h, строка 104 · prototype

```
void FMeshPaintingToolActionCommands::UnregisterAllToolActions()
```

[Разбор связанной реализации](symbols-0476.md#sym-475305)

Комментарий исходника

```
Unregister all Tool command sets. Call this from module shutdown.
```

<a id="sym-475356"></a>

## FMeshPaintingToolActionCommands::UpdateToolCommandBinding

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeCommands.h, строка 111 · prototype

```
void FMeshPaintingToolActionCommands::UpdateToolCommandBinding(UInteractiveTool * Tool,TSharedPtr<FUICommandList> UICommandList,bool bUnbind=false)
```

[Разбор связанной реализации](symbols-0476.md#sym-475306)

Комментарий исходника

```
Add or remove commands relevant to Tool to the given UICommandList.
Call this when the active tool changes (eg on ToolManager.OnToolStarted / OnToolEnded)
@param bUnbind if true, commands are removed, otherwise added
```

<a id="sym-475357"></a>

## UMeshPaintModeSubsystem::SetViewportColorMode

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeHelpers.h, строка 45 · prototype

```
UE_API void UMeshPaintModeSubsystem::SetViewportColorMode(EMeshPaintActiveMode ActiveMode,EMeshPaintDataColorViewMode ColorViewMode,FEditorViewportClient * ViewportClient,UInteractiveTool const * ActiveTool)
```

[Разбор связанной реализации](symbols-0476.md#sym-475308)

Комментарий исходника

```
Forces the Viewport Client to render using the given Viewport Color ViewMode
```

<a id="sym-475358"></a>

## UMeshPaintModeSubsystem::SetRealtimeViewport

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeHelpers.h, строка 48 · prototype

```
UE_API void UMeshPaintModeSubsystem::SetRealtimeViewport(FEditorViewportClient * ViewportClient,bool bRealtime)
```

[Разбор связанной реализации](symbols-0476.md#sym-475309)

Комментарий исходника

```
Sets whether or not the viewport should be real time rendered
```

<a id="sym-475359"></a>

## UMeshPaintModeSubsystem::ImportVertexColorsFromTexture

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeHelpers.h, строка 52 · prototype

```
UE_API void UMeshPaintModeSubsystem::ImportVertexColorsFromTexture(UMeshComponent * MeshComponent)
```

[Разбор связанной реализации](symbols-0476.md#sym-475310)

Комментарий исходника

```
Helper function to import Vertex Colors from a Texture to the specified MeshComponent (makes use of SImportVertexColorsOptions Widget)
```

<a id="sym-475360"></a>

## UMeshPaintModeSubsystem::ImportVertexColorsToSkeletalMesh

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeHelpers.h, строка 55 · prototype

```
UE_API void UMeshPaintModeSubsystem::ImportVertexColorsToSkeletalMesh(USkeletalMesh * SkeletalMesh,const UImportVertexColorOptions * Options,UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-0476.md#sym-475314)

Комментарий исходника

```
Imports vertex colors from a Texture to the specified Skeletal Mesh according to user-set options
```

<a id="sym-475361"></a>

## UMeshPaintModeSubsystem::ImportVertexColorsFromMeshPaintTexture

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeHelpers.h, строка 58 · prototype

```
UE_API void UMeshPaintModeSubsystem::ImportVertexColorsFromMeshPaintTexture(UMeshComponent * MeshComponent)
```

[Разбор связанной реализации](symbols-0476.md#sym-475311)

Комментарий исходника

```
Helper function to import Vertex Colors from a the MeshPaintTexture on the mesh component
```

<a id="sym-475362"></a>

## UMeshPaintModeSubsystem::ImportMeshPaintTextureFromVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeHelpers.h, строка 61 · prototype

```
UE_API void UMeshPaintModeSubsystem::ImportMeshPaintTextureFromVertexColors(UMeshComponent * MeshComponent)
```

[Разбор связанной реализации](symbols-0476.md#sym-475312)

Комментарий исходника

```
Helper function to import the MeshPaintTexture on the mesh component from the vertex colors
```

<a id="sym-475363"></a>

## UMeshPaintModeSubsystem::RetrieveViewportPaintRays

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeHelpers.h, строка 72 · prototype

```
UE_API bool UMeshPaintModeSubsystem::RetrieveViewportPaintRays(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI,TArray<FPaintRay> & OutPaintRays)
```

[Разбор связанной реализации](symbols-0476.md#sym-475315)

<a id="sym-475364"></a>

## UMeshPaintModeSubsystem::ImportVertexColorsToStaticMesh

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeHelpers.h, строка 75 · prototype

```
UE_API void UMeshPaintModeSubsystem::ImportVertexColorsToStaticMesh(UStaticMesh * StaticMesh,const UImportVertexColorOptions * Options,UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-0476.md#sym-475316)

Комментарий исходника

```
Imports vertex colors from a Texture to the specified Static Mesh according to user-set options
```

<a id="sym-475365"></a>

## UMeshPaintModeSubsystem::ImportVertexColorsToStaticMeshComponent

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeHelpers.h, строка 78 · prototype

```
UE_API void UMeshPaintModeSubsystem::ImportVertexColorsToStaticMeshComponent(UStaticMeshComponent * StaticMeshComponent,const UImportVertexColorOptions * Options,UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-0476.md#sym-475317)

Комментарий исходника

```
Imports vertex colors from a Texture to the specified Static Mesh Component according to user-set options
```

<a id="sym-475366"></a>

## UMeshPaintModeSubsystem::PropagateVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeHelpers.h, строка 80 · prototype

```
UE_API void UMeshPaintModeSubsystem::PropagateVertexColors(const TArray<UStaticMeshComponent * > StaticMeshComponents)
```

[Разбор связанной реализации](symbols-0476.md#sym-475318)

<a id="sym-475367"></a>

## UMeshPaintModeSubsystem::CanPropagateVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeHelpers.h, строка 81 · prototype

```
UE_API bool UMeshPaintModeSubsystem::CanPropagateVertexColors(TArray<UStaticMeshComponent * > & StaticMeshComponents,TArray<UStaticMesh * > & StaticMeshes,int32 NumInstanceVertexColorBytes)
```

[Разбор связанной реализации](symbols-0476.md#sym-475319)

<a id="sym-475368"></a>

## UMeshPaintModeSubsystem::CopyVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeHelpers.h, строка 82 · prototype

```
UE_API void UMeshPaintModeSubsystem::CopyVertexColors(const TArray<UStaticMeshComponent * > StaticMeshComponents,TArray<FPerComponentVertexColorData> & CopiedVertexColors)
```

[Разбор связанной реализации](symbols-0476.md#sym-475320)

<a id="sym-475369"></a>

## UMeshPaintModeSubsystem::CanCopyInstanceVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeHelpers.h, строка 83 · prototype

```
UE_API bool UMeshPaintModeSubsystem::CanCopyInstanceVertexColors(const TArray<UStaticMeshComponent * > & StaticMeshComponents,int32 PaintingMeshLODIndex)
```

[Разбор связанной реализации](symbols-0476.md#sym-475321)

<a id="sym-475370"></a>

## UMeshPaintModeSubsystem::PasteVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeHelpers.h, строка 84 · prototype

```
UE_API void UMeshPaintModeSubsystem::PasteVertexColors(const TArray<UStaticMeshComponent * > & StaticMeshComponents,TArray<FPerComponentVertexColorData> & CopiedColorsByComponent)
```

[Разбор связанной реализации](symbols-0476.md#sym-475322)

<a id="sym-475371"></a>

## UMeshPaintModeSubsystem::CanPasteInstanceVertexColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeHelpers.h, строка 85 · prototype

```
UE_API bool UMeshPaintModeSubsystem::CanPasteInstanceVertexColors(const TArray<UStaticMeshComponent * > & StaticMeshComponents,const TArray<FPerComponentVertexColorData> & CopiedColorsByComponent)
```

[Разбор связанной реализации](symbols-0476.md#sym-475324)

<a id="sym-475372"></a>

## UMeshPaintModeSubsystem::RemovePerLODColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeHelpers.h, строка 86 · prototype

```
UE_API void UMeshPaintModeSubsystem::RemovePerLODColors(const TArray<UMeshComponent * > & PaintableComponents)
```

[Разбор связанной реализации](symbols-0476.md#sym-475326)

<a id="sym-475373"></a>

## UMeshPaintModeSubsystem::CanFixTextureColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeHelpers.h, строка 88 · prototype

```
UE_API bool UMeshPaintModeSubsystem::CanFixTextureColors(const TArray<UMeshComponent * > & Components)
```

[Разбор связанной реализации](symbols-0476.md#sym-475327)

<a id="sym-475374"></a>

## UMeshPaintModeSubsystem::FixTextureColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeHelpers.h, строка 89 · prototype

```
UE_API void UMeshPaintModeSubsystem::FixTextureColors(const TArray<UMeshComponent * > & Components)
```

[Разбор связанной реализации](symbols-0476.md#sym-475328)

<a id="sym-475375"></a>

## UMeshPaintModeSubsystem::SwapColors

Plugins/MeshPainting/Source/MeshPaintEditorMode/Public/MeshPaintModeHelpers.h, строка 91 · prototype

```
UE_API void UMeshPaintModeSubsystem::SwapColors()
```

[Разбор связанной реализации](symbols-0476.md#sym-475329)

<a id="sym-475376"></a>

## FBaseMeshPaintComponentAdapter::Initialize

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/BaseMeshPaintComponentAdapter.cpp, строка 8 · function

```
bool FBaseMeshPaintComponentAdapter::Initialize()
```

AST · строки 8–15

```
10 Объявляет — bool bInit = InitializeVertexData() && BuildOctree();
11 Объявляет — FIndexMeshArrayAdapterd TempAdapter(&MeshVertices, &MeshIndices);
12 Записывает в Adapter значение TempAdapter
13 Записывает в AABBTree значение MakeUnique<UE::Geometry::TMeshAABBTree3<const FIndexMeshArrayAdapterd>>(&Adapter)
14 Возвращает bInit
```

<a id="sym-475377"></a>

## FBaseMeshPaintComponentAdapter::BuildOctree

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/BaseMeshPaintComponentAdapter.cpp, строка 17 · function

```
bool FBaseMeshPaintComponentAdapter::BuildOctree()
```

AST · строки 17–63

```
19 Объявляет — bool bValidOctree = false;
21 Если (MeshVertices.Num() > 0 && MeshIndices.Num() > 0)
23   Записывает в bValidOctree значение true
26   Объявляет — FBox Bounds(ForceInit);
27   Перебор — for (const FVector& Vertex : MeshVertices)
29     Обновляет Bounds операцией += с Vertex
32   Записывает в MeshTriOctree значение MakeUnique<FMeshPaintTriangleOctree>(Bounds.GetCenter(), Bounds.GetExtent().GetMax())
34   Объявляет — const uint32 NumIndexBufferIndices = MeshIndices.Num();
35   Вызывает check(NumIndexBufferIndices % 3 == 0)
36   Объявляет — const uint32 NumTriangles = NumIndexBufferIndices / 3;
38   Цикл — for (uint32 TriIndex = 0; TriIndex < NumTriangles; ++TriIndex)
41     Объявляет — FMeshPaintTriangle MeshTri;
42     Записывает в MeshTri.Vertices[0] значение MeshVertices[MeshIndices[TriIndex * 3 + 0]]
43     Записывает в MeshTri.Vertices[1] значение MeshVertices[MeshIndices[TriIndex * 3 + 1]]
44     Записывает в MeshTri.Vertices[2] значение MeshVertices[MeshIndices[TriIndex * 3 + 2]]
45     Записывает в MeshTri.Normal значение FVector::CrossProduct(MeshTri.Vertices[1] - MeshTri.Vertices[0], MeshTri.Vertices[2] - MeshTri.Vertices[0]).GetSafeNormal()
46     Записывает в MeshTri.Index значение TriIndex
48     Объявляет — FBox TriBox;
49     Записывает в TriBox.Min.X значение FMath::Min3(MeshTri.Vertices[0].X, MeshTri.Vertices[1].X, MeshTri.Vertices[2].X)
50     Записывает в TriBox.Min.Y значение FMath::Min3(MeshTri.Vertices[0].Y, MeshTri.Vertices[1].Y, MeshTri.Vertices[2].Y)
51     Записывает в TriBox.Min.Z значение FMath::Min3(MeshTri.Vertices[0].Z, MeshTri.Vertices[1].Z, MeshTri.Vertices[2].Z)
53     Записывает в TriBox.Max.X значение FMath::Max3(MeshTri.Vertices[0].X, MeshTri.Vertices[1].X, MeshTri.Vertices[2].X)
54     Записывает в TriBox.Max.Y значение FMath::Max3(MeshTri.Vertices[0].Y, MeshTri.Vertices[1].Y, MeshTri.Vertices[2].Y)
55     Записывает в TriBox.Max.Z значение FMath::Max3(MeshTri.Vertices[0].Z, MeshTri.Vertices[1].Z, MeshTri.Vertices[2].Z)
57     Записывает в MeshTri.BoxCenterAndExtent значение FBoxCenterAndExtent(TriBox)
58     Вызывает MeshTriOctree->AddElement(MeshTri)
62 Возвращает bValidOctree
```

<a id="sym-475378"></a>

## FBaseMeshPaintComponentAdapter::GetMeshVertices

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/BaseMeshPaintComponentAdapter.cpp, строка 65 · function

```
const TArray<FVector> & FBaseMeshPaintComponentAdapter::GetMeshVertices() const
```

Границы Ctags · строки 65–68

```
67 Возвращает MeshVertices
```

<a id="sym-475379"></a>

## FBaseMeshPaintComponentAdapter::GetMeshIndices

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/BaseMeshPaintComponentAdapter.cpp, строка 70 · function

```
const TArray<uint32> & FBaseMeshPaintComponentAdapter::GetMeshIndices() const
```

Границы Ctags · строки 70–73

```
72 Возвращает MeshIndices
```

<a id="sym-475380"></a>

## FBaseMeshPaintComponentAdapter::GetVertexPosition

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/BaseMeshPaintComponentAdapter.cpp, строка 75 · function

```
void FBaseMeshPaintComponentAdapter::GetVertexPosition(int32 VertexIndex,FVector & OutVertex) const
```

AST · строки 75–78

```
77 Записывает в OutVertex значение MeshVertices[VertexIndex]
```

<a id="sym-475381"></a>

## FBaseMeshPaintComponentAdapter::SphereIntersectTriangles

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/BaseMeshPaintComponentAdapter.cpp, строка 80 · function

```
TArray<uint32> FBaseMeshPaintComponentAdapter::SphereIntersectTriangles(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing) const
```

AST · строки 80–98

```
82 Объявляет — TArray<uint32> OutTriangles;
86 Объявляет — const float SquaredRadiusBias = ComponentSpaceSquaredBrushRadius * 0.025f;
88 Вызывает MeshTriOctree->FindElementsWithBoundsTest(FBoxCenterAndExtent(ComponentSpaceBrushPosition, FVector(FMath::Sqrt(ComponentSpaceSquaredBrushRadius + SquaredRadiusBias))), [&OutTriangles, bOnlyFrontFacing, &ComponentSpaceCameraPosition](const FMeshPaintTriangle& CurrentTri) { const float SignedPlaneDist = FVector::PointPlaneDist(ComponentSpaceCameraPosition, CurrentTri.Vertices[0], CurrentTri.Normal); if (!bOnlyFrontFacing || SignedPlaneDist < 0.0f) { OutTriangles.Add(CurrentTri.Index); } })
97 Возвращает OutTriangles
```

<a id="sym-475382"></a>

## FBaseMeshPaintComponentAdapter::SphereIntersectTriangles::__anon0c079ebf0102

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/BaseMeshPaintComponentAdapter.cpp, строка 89 · function

```
FBaseMeshPaintComponentAdapter::SphereIntersectTriangles::__anon0c079ebf0102(const FMeshPaintTriangle& CurrentTri)
```

Лямбда AST · строки 89–95

```
88 Захват лямбды — [&OutTriangles, bOnlyFrontFacing, &ComponentSpaceCameraPosition]
90 Объявляет — const float SignedPlaneDist = FVector::PointPlaneDist(ComponentSpaceCameraPosition, CurrentTri.Vertices[0], CurrentTri.Normal);
91 Если (!bOnlyFrontFacing || SignedPlaneDist < 0.0f)
93   Вызывает OutTriangles.Add(CurrentTri.Index)
```

<a id="sym-475383"></a>

## FBaseMeshPaintComponentAdapter::GetInfluencedVertexIndices

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/BaseMeshPaintComponentAdapter.cpp, строка 100 · function

```
void FBaseMeshPaintComponentAdapter::GetInfluencedVertexIndices(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing,TSet<int32> & InfluencedVertices) const
```

AST · строки 100–125

```
103 Объявляет — const TArray<uint32> InfluencedTriangles = SphereIntersectTriangles( ComponentSpaceSquaredBrushRadius, ComponentSpaceBrushPosition, ComponentSpaceCameraPosition, bOnlyFrontFacing);
110 Объявляет — const int32 NumIndexBufferIndices = MeshIndices.Num();
111 Вызывает check(NumIndexBufferIndices % 3 == 0)
113 Вызывает InfluencedVertices.Reserve(InfluencedTriangles.Num())
114 Перебор — for (const int32 InfluencedTriangle : InfluencedTriangles)
116   Цикл — for (int32 Index = 0; Index < 3; ++Index)
118     Объявляет — const FVector& VertexPosition = MeshVertices[MeshIndices[InfluencedTriangle * 3 + Index]];
119     Если ((VertexPosition - ComponentSpaceBrushPosition).SizeSquared() <= ComponentSpaceSquaredBrushRadius)
121       Вызывает InfluencedVertices.Add(MeshIndices[InfluencedTriangle * 3 + Index])
```

<a id="sym-475384"></a>

## FBaseMeshPaintComponentAdapter::GetInfluencedVertexData

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/BaseMeshPaintComponentAdapter.cpp, строка 127 · function

```
void FBaseMeshPaintComponentAdapter::GetInfluencedVertexData(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing,TArray<TPair<int32,FVector>> & OutData) const
```

AST · строки 127–155

```
130 Объявляет — TArray<uint32> InfluencedTriangles = SphereIntersectTriangles( ComponentSpaceSquaredBrushRadius, ComponentSpaceBrushPosition, ComponentSpaceCameraPosition, bOnlyFrontFacing);
137 Объявляет — const int32 NumIndexBufferIndices = MeshIndices.Num();
138 Вызывает check(NumIndexBufferIndices % 3 == 0)
140 Вызывает OutData.Reserve(InfluencedTriangles.Num() * 3)
141 Перебор — for(int32 InfluencedTriangle : InfluencedTriangles)
143   Цикл — for(int32 Index = 0; Index < 3; ++Index)
145     Объявляет — const FVector& VertexPosition = MeshVertices[MeshIndices[InfluencedTriangle * 3 + Index]];
146     Если ((VertexPosition - ComponentSpaceBrushPosition).SizeSquared() <= ComponentSpaceSquaredBrushRadius)
148       Вызывает OutData.AddDefaulted()
149       Объявляет — TPair<int32, FVector>& OutPair = OutData.Last();
150       Записывает в OutPair.Key значение MeshIndices[InfluencedTriangle * 3 + Index]
151       Записывает в OutPair.Value значение MeshVertices[OutPair.Key]
```

<a id="sym-475385"></a>

## FBaseMeshPaintComponentAdapter::SphereIntersectVertices

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/BaseMeshPaintComponentAdapter.cpp, строка 157 · function

```
TArray<FVector> FBaseMeshPaintComponentAdapter::SphereIntersectVertices(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing) const
```

AST · строки 157–183

```
160 Объявляет — const TArray<uint32> IntersectedTriangles = SphereIntersectTriangles(ComponentSpaceSquaredBrushRadius, ComponentSpaceBrushPosition, ComponentSpaceCameraPosition, bOnlyFrontFacing);
162 Объявляет — TSet<int32> InfluencedVertices;
163 Вызывает InfluencedVertices.Reserve(IntersectedTriangles.Num())
164 Перебор — for (int32 IntersectedTriangle : IntersectedTriangles)
166   Вызывает InfluencedVertices.Add(MeshIndices[IntersectedTriangle * 3 + 0])
167   Вызывает InfluencedVertices.Add(MeshIndices[IntersectedTriangle * 3 + 1])
168   Вызывает InfluencedVertices.Add(MeshIndices[IntersectedTriangle * 3 + 2])
171 Объявляет — TArray<FVector> InRangeVertices;
172 Вызывает InRangeVertices.Empty(MeshVertices.Num())
173 Перебор — for (int32 VertexIndex : InfluencedVertices)
175   Объявляет — const FVector& Vertex = MeshVertices[VertexIndex];
176   Если (FVector::DistSquared(ComponentSpaceBrushPosition, Vertex) <= ComponentSpaceSquaredBrushRadius)
178     Вызывает InRangeVertices.Add(Vertex)
182 Возвращает InRangeVertices
```

<a id="sym-475386"></a>

## FBaseMeshPaintComponentAdapter::RayIntersectAdapter

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/BaseMeshPaintComponentAdapter.cpp, строка 185 · function

```
bool FBaseMeshPaintComponentAdapter::RayIntersectAdapter(UE::Geometry::FIndex3i & HitTriangle,FVector & HitPosition,const FVector Start,const FVector End) const
```

AST · строки 185–199

```
187 Объявляет — int32 HitTriangleID;
188 Объявляет — double NearestT;
189 Объявляет — FVector3d Direction((FVector3d)End - (FVector3d)Start);
190 Вызывает UE::Geometry::Normalize(Direction)
191 Объявляет — FRay3d Ray((FVector3d)Start, Direction);
192 Объявляет — bool bHit = AABBTree->FindNearestHitTriangle(Ray, NearestT, HitTriangleID);
193 Если (bHit)
195   Записывает в HitPosition значение (FVector)Ray.PointAt(NearestT)
196   Записывает в HitTriangle значение Adapter.GetTriangle(HitTriangleID)
198 Возвращает bHit
```

<a id="sym-475387"></a>

## IsTextureSuitableForTexturePainting

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/IMeshPaintComponentAdapter.cpp, строка 24 · function

```
bool IsTextureSuitableForTexturePainting(const TWeakObjectPtr<UTexture> TexturePtr)
```

AST · строки 24–33

```
26 Возвращает (TexturePtr.Get() != nullptr && !TexturePtr->IsNormalMap() && !TexturePtr->HasHDRSource() && // Currently HDR textures are not supported to paint on. TexturePtr->Source.IsValid() && TexturePtr->Source.GetFormat() != TSF_G16 && // Currently 16 bit textures are not supported to paint on. TexturePtr->Source.GetBytesPerPixel() > 0 && // Textures' sources must have a known count of bytes per pixel (TexturePtr->Source.GetBytesPerPixel() <= UTexturePaintToolset::GetMaxSupportedBytesPerPixelForPainting()))
```

<a id="sym-475388"></a>

## AddPaintableTextureFromMaterialExpression

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/IMeshPaintComponentAdapter.cpp, строка 35 · function

```
void AddPaintableTextureFromMaterialExpression(UMaterialInterface const * InMaterial,UMaterialExpressionTextureBase const * InExpression,int32 & OutDefaultIndex,TArray<struct FPaintableTexture> & InOutTextureList)
```

AST · строки 35–75

```
37 Если (InExpression == nullptr || !IsTextureSuitableForTexturePainting(InExpression->Texture))
39   Завершает вызов без значения
43 Объявляет — FPaintableTexture PaintableTexture(InExpression->Texture, 0);
47 Если (UMaterialExpressionTextureSample const* TextureSampleExpression = Cast<UMaterialExpressionTextureSample>(InExpression))
49   Если (UMaterialExpressionTextureCoordinate const* TextureCoordsExpression = Cast<UMaterialExpressionTextureCoordinate>(TextureSampleExpression->Coordinates.Expression))
52     Записывает в PaintableTexture.UVChannelIndex значение TextureCoordsExpression->CoordinateIndex
54   Иначе
56     Записывает в PaintableTexture.UVChannelIndex значение TextureSampleExpression->ConstCoordinate
60   Если (UMaterialExpressionTextureSampleParameter const* TextureSampleParameterExpression = Cast<UMaterialExpressionTextureSampleParameter>(TextureSampleExpression))
63     Вызывает InMaterial->GetTextureParameterValue(TextureSampleParameterExpression->ParameterName, PaintableTexture.Texture)
68 Объявляет — const int32 TextureIndex = InOutTextureList.AddUnique(PaintableTexture);
71 Если ((OutDefaultIndex == INDEX_NONE) && InExpression->IsDefaultMeshpaintTexture)
73   Записывает в OutDefaultIndex значение TextureIndex
```

<a id="sym-475389"></a>

## IMeshPaintComponentAdapter::DefaultQueryPaintableTextures

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/IMeshPaintComponentAdapter.cpp, строка 77 · function

```
void IMeshPaintComponentAdapter::DefaultQueryPaintableTextures(int32 MaterialIndex,const UMeshComponent * MeshComponent,int32 & OutDefaultIndex,TArray<struct FPaintableTexture> & InOutTextureList)
```

AST · строки 77–147

```
79 Записывает в OutDefaultIndex значение INDEX_NONE
82 Объявляет — UMaterialInterface const* Material = MeshComponent->GetMaterial(MaterialIndex);
84 Цикл с условием — while (Material != nullptr)
86   Если (Material != NULL)
89     Перебор — for (UMaterialExpression* MaterialExpression : Material->GetMaterial()->GetExpressions())
91       Если (UMaterialExpressionTextureBase* TextureExpression = Cast<UMaterialExpressionTextureBase>(MaterialExpression))
93         Вызывает AddPaintableTextureFromMaterialExpression(Material, TextureExpression, OutDefaultIndex, InOutTextureList)
98     Объявляет — TArray<UMaterialFunctionInterface*> MaterialFunctions;
99     Вызывает Material->GetDependentFunctions(MaterialFunctions)
100     Перебор — for (UMaterialFunctionInterface* MaterialFunction : MaterialFunctions)
102       Перебор — for (UMaterialExpression* MaterialExpression : MaterialFunction->GetExpressions())
104         Если (UMaterialExpressionTextureBase* TextureExpression = Cast<UMaterialExpressionTextureBase>(MaterialExpression))
106           Вызывает AddPaintableTextureFromMaterialExpression(Material, TextureExpression, OutDefaultIndex, InOutTextureList)
113   Объявляет — TMap<FMaterialParameterInfo, FMaterialParameterMetadata> ParameterValues;
114   Вызывает Material->GetAllParametersOfType(EMaterialParameterType::Texture, ParameterValues)
116   Перебор — for (auto& ParameterElem : ParameterValues)
118     Объявляет — const TWeakObjectPtr<UTexture> TexturePtr = ParameterElem.Value.Value.Texture;
120     Если (IsTextureSuitableForTexturePainting(TexturePtr))
122       Объявляет — FPaintableTexture PaintableTexture;
125       Записывает в PaintableTexture значение FPaintableTexture(TexturePtr.Get(), 0)
126       Вызывает InOutTextureList.AddUnique(PaintableTexture)
130   Если (UMaterialInstance const* MaterialInstance = Cast<UMaterialInstance>(Material))
132     Записывает в Material значение MaterialInstance->Parent ? Cast<UMaterialInstance>(MaterialInstance->Parent) : nullptr
134   Иначе
137     Выходит из ближайшего цикла или switch — break;
142 Если (UTexture* MeshPaintTexture = MeshComponent->GetMeshPaintTexture())
144   Объявляет — const int32 CoordinateIndex = MeshComponent->GetMeshPaintTextureCoordinateIndex();
145   Вызывает InOutTextureList.AddUnique(FPaintableTexture(MeshPaintTexture, CoordinateIndex, true))
```

<a id="sym-475390"></a>

## IMeshPaintComponentAdapter::ApplyOrRemoveTextureOverride

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/IMeshPaintComponentAdapter.cpp, строка 149 · function

```
void IMeshPaintComponentAdapter::ApplyOrRemoveTextureOverride(UTexture * SourceTexture,UTexture * OverrideTexture) const
```

AST · строки 149–153

```
151 Объявляет — FMaterialUpdateContext MaterialUpdateContext;
152 Вызывает ApplyOrRemoveTextureOverride(SourceTexture, OverrideTexture, MaterialUpdateContext)
```

<a id="sym-475391"></a>

## UE::MeshPaintingToolset::Private::FGlobalTextureOverrideState::DuplicateOverrideOwnership

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/IMeshPaintComponentAdapter.cpp, строка 170 · function

```
void UE::MeshPaintingToolset::Private::FGlobalTextureOverrideState::DuplicateOverrideOwnership(const FDefaultTextureOverride * Current,const FDefaultTextureOverride * To)
```

AST · строки 170–183

```
172 Объявляет — TSet<FOverrideKey, DefaultKeyFuncs<FOverrideKey>, TInlineSetAllocator<2>>* Overrides = DefaultTextureOverrideToOverrides.Find(Current);
173 Если (Overrides)
175   Перебор — for (const FOverrideKey& Pair : *Overrides)
177     Обновляет OverridesData.Find(Pair)->Count операцией += с 1
181   Вызывает DefaultTextureOverrideToOverrides.Add(To, TSet<FOverrideKey>(*Overrides))
```

<a id="sym-475392"></a>

## UE::MeshPaintingToolset::Private::FGlobalTextureOverrideState::TransferOverrideOwnership

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/IMeshPaintComponentAdapter.cpp, строка 185 · function

```
void UE::MeshPaintingToolset::Private::FGlobalTextureOverrideState::TransferOverrideOwnership(const FDefaultTextureOverride * Current,const FDefaultTextureOverride * To)
```

AST · строки 185–192

```
187 Объявляет — TSet<FOverrideKey, DefaultKeyFuncs<FOverrideKey>, TInlineSetAllocator<2>> Overrides;
188 Если (DefaultTextureOverrideToOverrides.RemoveAndCopyValue(Current, Overrides))
190   Вызывает DefaultTextureOverrideToOverrides.Add(To, MoveTemp(Overrides))
```

<a id="sym-475393"></a>

## UE::MeshPaintingToolset::Private::FGlobalTextureOverrideState::RegisterMaterialOverride

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/IMeshPaintComponentAdapter.cpp, строка 194 · function

```
void UE::MeshPaintingToolset::Private::FGlobalTextureOverrideState::RegisterMaterialOverride(const FDefaultTextureOverride * Requester,UMaterialInterface * Material,const UTexture * SourceTexture,UTexture * OverrrideTexture,const ERHIFeatureLevel::Type FeatureLevel,bool & bOutUpdated)
```

AST · строки 194–228

```
196 Объявляет — TSet<FOverrideKey, DefaultKeyFuncs<FOverrideKey>, TInlineSetAllocator<2>>& Overrides = DefaultTextureOverrideToOverrides.FindOrAdd(Requester);
198 Объявляет — FOverrideKey Pair = FOverrideKey(TWeakObjectPtr<UMaterialInterface>(Material), TWeakObjectPtr<const UTexture>(SourceTexture));
199 Объявляет — uint32 PairHash = GetTypeHash(Pair);
201 Вызывает Overrides.AddByHash(PairHash, Pair)
203 Объявляет — FOverrideData& OverrideData = OverridesData.FindOrAddByHash(PairHash, Pair);
205 Объявляет — bool bFeatureLevelAlreadyOverriden = false;
206 Объявляет — uint32 FeatureLevelHash = GetTypeHash(FeatureLevel);
207 Вызывает OverrideData.OverridenFeatureLevels.AddByHash(FeatureLevelHash, FeatureLevel, &bFeatureLevelAlreadyOverriden)
209 Если (OverrideData.Count == 0 || OverrideData.OverrideTexture != OverrrideTexture)
211   Записывает в OverrideData.OverrideTexture значение OverrrideTexture
213   Перебор — for (const ERHIFeatureLevel::Type LevelToUpdate : OverrideData.OverridenFeatureLevels)
215     Вызывает Material->OverrideTexture(SourceTexture, OverrrideTexture, LevelToUpdate)
216     Записывает в bOutUpdated значение true
219   Вызывает AddMaterialTracking(Pair)
221 Иначе
221   Если (!bFeatureLevelAlreadyOverriden)
223     Вызывает OverrideData.OverridenFeatureLevels.AddByHash(FeatureLevelHash, FeatureLevel)
224     Вызывает Material->OverrideTexture(SourceTexture, OverrrideTexture, FeatureLevel)
227 Обновляет OverrideData.Count операцией += с 1
```

<a id="sym-475394"></a>

## UE::MeshPaintingToolset::Private::FGlobalTextureOverrideState::RemoveMaterialOverride

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/IMeshPaintComponentAdapter.cpp, строка 230 · function

```
void UE::MeshPaintingToolset::Private::FGlobalTextureOverrideState::RemoveMaterialOverride(const FDefaultTextureOverride * Requester,UMaterialInterface * Material,const UTexture * SourceTexture,bool & bOutUpdated)
```

AST · строки 230–256

```
232 Если (TSet<FOverrideKey, DefaultKeyFuncs<FOverrideKey>, TInlineSetAllocator<2>>* Override = DefaultTextureOverrideToOverrides.Find(Requester))
234   Объявляет — FOverrideKey Pair = FOverrideKey(TWeakObjectPtr<UMaterialInterface>(Material), TWeakObjectPtr<const UTexture>(SourceTexture));
235   Объявляет — uint32 PairHash = GetTypeHash(Pair);
237   Если (Override->RemoveByHash(PairHash, Pair) > 0)
239     Если (FOverrideData* OverrideData = OverridesData.FindByHash(PairHash, Pair))
241       Обновляет OverrideData->Count операцией -= с 1
242       Если (OverrideData->Count == 0)
244         Перебор — for (const ERHIFeatureLevel::Type FeatureLevel : OverrideData->OverridenFeatureLevels)
246           Вызывает Material->OverrideTexture(SourceTexture, nullptr, FeatureLevel)
247           Записывает в bOutUpdated значение true
250         Вызывает OverridesData.RemoveByHash(PairHash, Pair)
251         Вызывает RemoveMaterialTracking(Pair)
```

<a id="sym-475395"></a>

## UE::MeshPaintingToolset::Private::FGlobalTextureOverrideState::FreeOverrideOwnership

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/IMeshPaintComponentAdapter.cpp, строка 258 · function

```
void UE::MeshPaintingToolset::Private::FGlobalTextureOverrideState::FreeOverrideOwnership(const FDefaultTextureOverride * Requester)
```

AST · строки 258–288

```
260 Объявляет — TSet<FOverrideKey, DefaultKeyFuncs<FOverrideKey>, TInlineSetAllocator<2>> Overrides;
261 Если (DefaultTextureOverrideToOverrides.RemoveAndCopyValue(Requester, Overrides))
263   Перебор — for (const FOverrideKey& Override : Overrides)
265     Объявляет — uint32 OverrideHash = GetTypeHash(Override);
266     Если (FOverrideData* OverrideData = OverridesData.FindByHash(OverrideHash, Override))
268       Обновляет OverrideData->Count операцией -= с 1
269       Если (OverrideData->Count == 0)
271         Если (UMaterialInterface* Material = Override.Key.Get())
273           Если (const UTexture* SourceTexture = Override.Value.Get())
275             Перебор — for (const ERHIFeatureLevel::Type LevelToUpdate : OverrideData->OverridenFeatureLevels)
277               Вызывает Material->OverrideTexture(SourceTexture, nullptr, LevelToUpdate)
282         Вызывает OverridesData.RemoveByHash(OverrideHash, Override)
283         Вызывает RemoveMaterialTracking(Override)
```

<a id="sym-475396"></a>

## UE::MeshPaintingToolset::Private::FGlobalTextureOverrideState::AddMaterialTracking

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/IMeshPaintComponentAdapter.cpp, строка 290 · function

```
void UE::MeshPaintingToolset::Private::FGlobalTextureOverrideState::AddMaterialTracking(const FOverrideKey & Override)
```

AST · строки 290–300

```
292 Если (MaterialsAndTexturesOverriden.IsEmpty())
294   Записывает в OnObjectModifiedDelegateHandle значение FCoreUObjectDelegates::OnObjectModified.AddStatic(&FGlobalTextureOverrideState::OnObjectModified)
295   Записывает в PostEditDelegateHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddStatic(&FGlobalTextureOverrideState::OnObjectPropertyChanged)
298 Объявляет — TSet<TWeakObjectPtr<const UTexture>, DefaultKeyFuncs<TWeakObjectPtr<const UTexture>>, TInlineSetAllocator<2>>& Textures = MaterialsAndTexturesOverriden.FindOrAdd(Override.Key);
299 Вызывает Textures.Add(Override.Value)
```

<a id="sym-475397"></a>

## UE::MeshPaintingToolset::Private::FGlobalTextureOverrideState::RemoveMaterialTracking

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/IMeshPaintComponentAdapter.cpp, строка 302 · function

```
void UE::MeshPaintingToolset::Private::FGlobalTextureOverrideState::RemoveMaterialTracking(const FOverrideKey & Override)
```

AST · строки 302–318

```
304 Объявляет — uint32 MaterialHash = GetTypeHash(Override.Key);
305 Если (TSet<TWeakObjectPtr<const UTexture>, DefaultKeyFuncs<TWeakObjectPtr<const UTexture>>, TInlineSetAllocator<2>>* Textures = MaterialsAndTexturesOverriden.FindByHash(MaterialHash, Override.Key))
307   Вызывает Textures->Remove(Override.Value)
308   Если (Textures->IsEmpty())
310     Вызывает MaterialsAndTexturesOverriden.RemoveByHash(MaterialHash, Override.Key)
311     Если (MaterialsAndTexturesOverriden.IsEmpty())
313       Вызывает FCoreUObjectDelegates::OnObjectModified.Remove(OnObjectModifiedDelegateHandle)
314       Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(PostEditDelegateHandle)
```

<a id="sym-475398"></a>

## UE::MeshPaintingToolset::Private::FGlobalTextureOverrideState::OnObjectModified

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/IMeshPaintComponentAdapter.cpp, строка 320 · function

```
void UE::MeshPaintingToolset::Private::FGlobalTextureOverrideState::OnObjectModified(UObject * Object)
```

AST · строки 320–345

```
322 Если (UMaterialInterface* Material = Cast<UMaterialInterface>(Object))
324   Объявляет — FOverrideKey Override;
325   Записывает в Override.Key значение Material
326   Если (const TSet<TWeakObjectPtr<const UTexture>, DefaultKeyFuncs<TWeakObjectPtr<const UTexture>>, TInlineSetAllocator<2>>* Textures = MaterialsAndTexturesOverriden.Find(Override.Key))
328     Перебор — for (const TWeakObjectPtr<const UTexture>& Texture : *Textures)
330       Если (const UTexture* RawTexturePtr = Texture.Get())
332         Записывает в Override.Value значение Texture
333         Если (FOverrideData* OverrideData = OverridesData.Find(Override))
335           Перебор — for (const ERHIFeatureLevel::Type FeatureLevel : OverrideData->OverridenFeatureLevels)
338             Вызывает Material->OverrideTexture(RawTexturePtr, nullptr, FeatureLevel)
```

<a id="sym-475399"></a>

## UE::MeshPaintingToolset::Private::FGlobalTextureOverrideState::OnObjectPropertyChanged

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/IMeshPaintComponentAdapter.cpp, строка 347 · function

```
void UE::MeshPaintingToolset::Private::FGlobalTextureOverrideState::OnObjectPropertyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 347–378

```
349 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
351   Если (UMaterialInterface* Material = Cast<UMaterialInterface>(Object))
353     Объявляет — FOverrideKey Override;
354     Записывает в Override.Key значение Material
355     Если (const TSet<TWeakObjectPtr<const UTexture>, DefaultKeyFuncs<TWeakObjectPtr<const UTexture>>, TInlineSetAllocator<2>>* Textures = MaterialsAndTexturesOverriden.Find(Override.Key))
357       Перебор — for (const TWeakObjectPtr<const UTexture>& Texture : *Textures)
359         Если (const UTexture* RawTexturePtr = Texture.Get())
361           Записывает в Override.Value значение Texture
362           Если (FOverrideData* OverrideData = OverridesData.Find(Override))
364             Если (UTexture* OverrideTexture = OverrideData->OverrideTexture.Get())
366               Перебор — for (const ERHIFeatureLevel::Type FeatureLevel : OverrideData->OverridenFeatureLevels)
369                 Вызывает Material->OverrideTexture(RawTexturePtr, OverrideTexture, FeatureLevel)
```

<a id="sym-475400"></a>

## UE::MeshPaintingToolset::FDefaultTextureOverride::FDefaultTextureOverride

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/IMeshPaintComponentAdapter.cpp, строка 398 · function

```
UE::MeshPaintingToolset::FDefaultTextureOverride::FDefaultTextureOverride(const FDefaultTextureOverride & InOther)
```

AST с фрагментами · строки 398–401

```
400 Фрагмент с неоднозначным синтаксисом — operator=(InOther)
400 Операция — ;
```

<a id="sym-475401"></a>

## UE::MeshPaintingToolset::FDefaultTextureOverride::FDefaultTextureOverride

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/IMeshPaintComponentAdapter.cpp, строка 403 · function

```
UE::MeshPaintingToolset::FDefaultTextureOverride::FDefaultTextureOverride(FDefaultTextureOverride && InOther)
```

AST с фрагментами · строки 403–406

```
405 Фрагмент с неоднозначным синтаксисом — operator=(MoveTemp(InOther))
405 Операция — ;
```

<a id="sym-475402"></a>

## UE::MeshPaintingToolset::FDefaultTextureOverride::operator =

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/IMeshPaintComponentAdapter.cpp, строка 408 · function

```
FDefaultTextureOverride & UE::MeshPaintingToolset::FDefaultTextureOverride::operator =(const FDefaultTextureOverride & InOther)
```

Границы Ctags · строки 408–412

```
410 Вызывает Private::FGlobalTextureOverrideState::DuplicateOverrideOwnership(this, &InOther)
411 Возвращает *this
```

<a id="sym-475403"></a>

## UE::MeshPaintingToolset::FDefaultTextureOverride::operator =

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/IMeshPaintComponentAdapter.cpp, строка 414 · function

```
FDefaultTextureOverride & UE::MeshPaintingToolset::FDefaultTextureOverride::operator =(FDefaultTextureOverride && InOther)
```

Границы Ctags · строки 414–418

```
416 Вызывает Private::FGlobalTextureOverrideState::TransferOverrideOwnership(this, &InOther)
417 Возвращает *this
```

<a id="sym-475404"></a>

## UE::MeshPaintingToolset::FDefaultTextureOverride::ApplyOrRemoveTextureOverride

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/IMeshPaintComponentAdapter.cpp, строка 420 · function

```
void UE::MeshPaintingToolset::FDefaultTextureOverride::ApplyOrRemoveTextureOverride(UMeshComponent * InMeshComponent,UTexture * SourceTexture,UTexture * OverrideTexture,FMaterialUpdateContext & MaterialUpdateContext) const
```

AST · строки 420–479

```
422 Вызывает check(IsInGameThread())
424 Объявляет — const ERHIFeatureLevel::Type FeatureLevel = InMeshComponent->GetWorld()->GetFeatureLevel();
426 Объявляет — TSet<UMaterialInterface*> MaterialsToOverride;
429 Объявляет — FObjectCacheContextScope ObjectCacheScope;
430 Перебор — for (UMaterialInterface* Material : ObjectCacheScope.GetContext().GetMaterialsAffectedByTexture(SourceTexture))
433   Объявляет — UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(Material);
434   Цикл с условием — while (MaterialInstance)
436     Если (MaterialInstance->bHasStaticPermutationResource)
438       Выходит из ближайшего цикла или switch — break;
440     Записывает в MaterialInstance значение Cast<UMaterialInstance>(MaterialInstance->Parent)
442   Если (MaterialInstance)
444     Вызывает MaterialsToOverride.Add(MaterialInstance)
446   Иначе
446     Если (UMaterial* BaseMaterial = Material->GetMaterial())
448       Вызывает MaterialsToOverride.Add(BaseMaterial)
452 Перебор — for (UMaterialInterface* Material : MaterialsToOverride)
454   Объявляет — bool bMaterialUpdated = false;
456   Если (!OverrideTexture)
459     Вызывает Private::FGlobalTextureOverrideState::RemoveMaterialOverride(this, Material, SourceTexture, bMaterialUpdated)
461   Иначе
464     Вызывает Private::FGlobalTextureOverrideState::RegisterMaterialOverride(this, Material, SourceTexture, OverrideTexture, FeatureLevel, bMaterialUpdated)
467   Если (bMaterialUpdated)
469     Вызывает MaterialUpdateContext.AddMaterialInterface(Material)
475 Если (InMeshComponent->GetMeshPaintTexture() == SourceTexture || !OverrideTexture)
477   Вызывает InMeshComponent->SetMeshPaintTextureOverride(OverrideTexture)
```

<a id="sym-475405"></a>

## UE::MeshPaintingToolset::FDefaultTextureOverride::ApplyOrRemoveTextureOverride

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/IMeshPaintComponentAdapter.cpp, строка 481 · function

```
void UE::MeshPaintingToolset::FDefaultTextureOverride::ApplyOrRemoveTextureOverride(UMeshComponent * InMeshComponent,UTexture * SourceTexture,UTexture * OverrideTexture) const
```

AST · строки 481–485

```
483 Объявляет — FMaterialUpdateContext MaterialUpdateContext;
484 Вызывает ApplyOrRemoveTextureOverride(InMeshComponent, SourceTexture, OverrideTexture, MaterialUpdateContext)
```

<a id="sym-475406"></a>

## UE::MeshPaintingToolset::FDefaultTextureOverride::~FDefaultTextureOverride

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/IMeshPaintComponentAdapter.cpp, строка 488 · function

```
UE::MeshPaintingToolset::FDefaultTextureOverride::~FDefaultTextureOverride()
```

AST · строки 488–493

```
490 Вызывает check(IsInGameThread())
492 Вызывает Private::FGlobalTextureOverrideState::FreeOverrideOwnership(this)
```

<a id="sym-475407"></a>

## FMeshPaintComponentAdapterFactory::CreateAdapterForMesh

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintAdapterFactory.cpp, строка 8 · function

```
TSharedPtr<class IMeshPaintComponentAdapter> FMeshPaintComponentAdapterFactory::CreateAdapterForMesh(UMeshComponent * InComponent,int32 InPaintingMeshLODIndex)
```

AST · строки 8–23

```
10 Объявляет — TSharedPtr<IMeshPaintComponentAdapter> Result;
12 Перебор — for (const auto& Factory : FactoryList)
14   Записывает в Result значение Factory->Construct(InComponent, InPaintingMeshLODIndex)
16   Если (Result.IsValid())
18     Выходит из ближайшего цикла или switch — break;
22 Возвращает Result
```

<a id="sym-475408"></a>

## FMeshPaintComponentAdapterFactory::InitializeAdapterGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintAdapterFactory.cpp, строка 25 · function

```
void FMeshPaintComponentAdapterFactory::InitializeAdapterGlobals()
```

AST · строки 25–31

```
27 Перебор — for (const auto& Factory : FactoryList)
29   Вызывает Factory->InitializeAdapterGlobals()
```

<a id="sym-475409"></a>

## FMeshPaintComponentAdapterFactory::AddReferencedObjectsGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintAdapterFactory.cpp, строка 33 · function

```
void FMeshPaintComponentAdapterFactory::AddReferencedObjectsGlobals(FReferenceCollector & Collector)
```

AST · строки 33–39

```
35 Перебор — for (const auto& Factory : FactoryList)
37   Вызывает Factory->AddReferencedObjectsGlobals(Collector)
```

<a id="sym-475410"></a>

## FMeshPaintComponentAdapterFactory::CleanupGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintAdapterFactory.cpp, строка 41 · function

```
void FMeshPaintComponentAdapterFactory::CleanupGlobals()
```

AST · строки 41–47

```
43 Перебор — for (const auto& Factory : FactoryList)
45   Вызывает Factory->CleanupGlobals()
```

<a id="sym-475411"></a>

## UMeshPaintChannelSet::GetChannelDesc

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintChannelSet.cpp, строка 7 · function

```
FMeshPaintChannelDesc const * UMeshPaintChannelSet::GetChannelDesc(FName InChannelName) const
```

AST · строки 7–18

```
9 Перебор — for (FMeshPaintChannelDesc const& Channel : Channels)
11   Если (InChannelName == Channel.ChannelName)
13     Возвращает &Channel
17 Возвращает nullptr
```

<a id="sym-475412"></a>

## UMeshPaintChannelSet::GetChannelDesc

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintChannelSet.h, строка 58 · prototype

```
FMeshPaintChannelDesc const * UMeshPaintChannelSet::GetChannelDesc(FName InChannelName) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475411)

Комментарий исходника

```
Return a channel with the matching ChannelName. If none is found return nullptr.
```

<a id="sym-475413"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintGeometryCollectionAdapter.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMeshPaintGeometryCollectionComponentAdapter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-475414"></a>

## FMeshPaintGeometryCollectionComponentAdapter::Construct

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintGeometryCollectionAdapter.cpp, строка 15 · function

```
bool FMeshPaintGeometryCollectionComponentAdapter::Construct(UMeshComponent * InComponent,int32 InMeshLODIndex)
```

AST · строки 15–28

```
17 Записывает в GeometryCollectionComponent значение Cast<UGeometryCollectionComponent>(InComponent)
18 Если (HasValidGeometryCollection())
20   Записывает в GeometryCollectionChangedHandle значение GeometryCollectionComponent->RegisterOnGeometryCollectionPropertyChanged(UGeometryCollectionComponent::FOnGeometryCollectionPropertyChanged::CreateSP(this, &FMeshPaintGeometryCollectionComponentAdapter::OnGeometryCollectionChanged))
23   Объявляет — const bool bSuccess = Initialize();
24   Возвращает bSuccess
27 Возвращает false
```

<a id="sym-475415"></a>

## FMeshPaintGeometryCollectionComponentAdapter::~FMeshPaintGeometryCollectionComponentAdapter

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintGeometryCollectionAdapter.cpp, строка 30 · function

```
FMeshPaintGeometryCollectionComponentAdapter::~FMeshPaintGeometryCollectionComponentAdapter()
```

AST · строки 30–36

```
32 Если (GeometryCollectionComponent.IsValid())
34   Вызывает GeometryCollectionComponent->UnregisterOnGeometryCollectionPropertyChanged(GeometryCollectionChangedHandle)
```

<a id="sym-475416"></a>

## FMeshPaintGeometryCollectionComponentAdapter::GetGeometryCollectionObject

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintGeometryCollectionAdapter.cpp, строка 38 · function

```
UGeometryCollection * FMeshPaintGeometryCollectionComponentAdapter::GetGeometryCollectionObject() const
```

AST · строки 38–44

```
40 Вызывает checkSlow(GeometryCollectionComponent.IsValid())
43 Возвращает const_cast<UGeometryCollection*>(GeometryCollectionComponent->GetRestCollection())
```

<a id="sym-475417"></a>

## FMeshPaintGeometryCollectionComponentAdapter::OnGeometryCollectionChanged

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintGeometryCollectionAdapter.cpp, строка 46 · function

```
void FMeshPaintGeometryCollectionComponentAdapter::OnGeometryCollectionChanged()
```

AST · строки 46–55

```
49 Вызывает OnRemoved()
50 Если (HasValidGeometryCollection())
52   Вызывает Initialize()
53   Вызывает OnAdded()
```

<a id="sym-475418"></a>

## FMeshPaintGeometryCollectionComponentAdapter::Initialize

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintGeometryCollectionAdapter.cpp, строка 57 · function

```
bool FMeshPaintGeometryCollectionComponentAdapter::Initialize()
```

AST · строки 57–67

```
59 Объявляет — bool bInitializationResult = false;
61 Если (HasValidGeometryCollection())
63   Записывает в bInitializationResult значение FBaseMeshPaintComponentAdapter::Initialize()
66 Возвращает bInitializationResult
```

<a id="sym-475419"></a>

## FMeshPaintGeometryCollectionComponentAdapter::HasValidGeometryCollection

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintGeometryCollectionAdapter.cpp, строка 69 · function

```
bool FMeshPaintGeometryCollectionComponentAdapter::HasValidGeometryCollection() const
```

AST · строки 69–72

```
71 Возвращает GeometryCollectionComponent.IsValid() && GetGeometryCollectionObject() && GetGeometryCollectionObject()->GetGeometryCollection()
```

<a id="sym-475420"></a>

## FMeshPaintGeometryCollectionComponentAdapter::IsValid

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintGeometryCollectionAdapter.cpp, строка 74 · function

```
bool FMeshPaintGeometryCollectionComponentAdapter::IsValid() const
```

AST · строки 74–78

```
76 Возвращает GeometryCollectionComponent.IsValid() && GetGeometryCollectionObject() && GetGeometryCollectionObject()->GetGeometryCollection() // Pointers valid && GetGeometryCollectionObject()->GetGeometryCollection()->Vertex.Num() == MeshVertices.Num()
```

<a id="sym-475421"></a>

## FMeshPaintGeometryCollectionComponentAdapter::InitializeVertexData

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintGeometryCollectionAdapter.cpp, строка 80 · function

```
bool FMeshPaintGeometryCollectionComponentAdapter::InitializeVertexData()
```

AST · строки 80–114

```
83 Объявляет — FGeometryCollection* Collection = GetGeometryCollectionObject()->GetGeometryCollection().Get();
84 Объявляет — const TManagedArray<FVector3f>& Vertices = Collection->Vertex;
86 Объявляет — const TManagedArray<int32>& BoneMap = Collection->BoneMap;
87 Объявляет — const TManagedArray<int32>& SimTypes = Collection->SimulationType;
88 Объявляет — const TManagedArray<bool>& Visible = Collection->Visible;
89 Объявляет — const TArray<FTransform3f>& ComponentSpaceTransforms = GeometryCollectionComponent->GetComponentSpaceTransforms3f();
90 Объявляет — const int32 NumVertices = Vertices.Num();
91 Вызывает MeshVertices.Reset()
92 Вызывает MeshVertices.AddZeroed(NumVertices)
93 Цикл — for (int32 Index = 0; Index < NumVertices; ++Index)
95   Объявляет — const int32 BoneIndex = BoneMap[Index];
96   Объявляет — const FTransform3f& Transform = ComponentSpaceTransforms[BoneIndex];
97   Объявляет — const FVector Position = FVector(Transform.TransformPosition(Vertices[Index]));
98   Записывает в MeshVertices[Index] значение Position
101 Объявляет — const TManagedArray<FIntVector>& ManagedIndices = Collection->Indices;
102 Объявляет — int32 NumTris = ManagedIndices.Num();
103 Цикл — for (int32 TriIdx = 0; TriIdx < NumTris; ++TriIdx)
105   Если (Visible[TriIdx])
107     Вызывает MeshIndices.Add(ManagedIndices[TriIdx].X)
108     Вызывает MeshIndices.Add(ManagedIndices[TriIdx].Y)
109     Вызывает MeshIndices.Add(ManagedIndices[TriIdx].Z)
113 Возвращает (MeshVertices.Num() >= 0 && MeshIndices.Num() > 0)
```

<a id="sym-475422"></a>

## FMeshPaintGeometryCollectionComponentAdapter::InitializeAdapterGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintGeometryCollectionAdapter.cpp, строка 116 · function

```
void FMeshPaintGeometryCollectionComponentAdapter::InitializeAdapterGlobals()
```

AST · строки 116–123

```
118 Объявляет — static bool bInitialized = false;
119 Если (!bInitialized)
121   Записывает в bInitialized значение true
```

<a id="sym-475423"></a>

## FMeshPaintGeometryCollectionComponentAdapter::AddReferencedObjectsGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintGeometryCollectionAdapter.cpp, строка 125 · function

```
void FMeshPaintGeometryCollectionComponentAdapter::AddReferencedObjectsGlobals(FReferenceCollector & Collector)
```

AST · строки 125–127

```
126 Пустое тело функции.
```

<a id="sym-475424"></a>

## FMeshPaintGeometryCollectionComponentAdapter::AddReferencedObjects

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintGeometryCollectionAdapter.cpp, строка 129 · function

```
void FMeshPaintGeometryCollectionComponentAdapter::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 129–131

```
130 Пустое тело функции.
```

<a id="sym-475425"></a>

## FMeshPaintGeometryCollectionComponentAdapter::CleanupGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintGeometryCollectionAdapter.cpp, строка 133 · function

```
void FMeshPaintGeometryCollectionComponentAdapter::CleanupGlobals()
```

AST · строки 133–135

```
134 Пустое тело функции.
```

<a id="sym-475426"></a>

## FMeshPaintGeometryCollectionComponentAdapter::OnAdded

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintGeometryCollectionAdapter.cpp, строка 137 · function

```
void FMeshPaintGeometryCollectionComponentAdapter::OnAdded()
```

AST · строки 137–151

```
141 Если (!GeometryCollectionComponent.IsValid())
143   Завершает вызов без значения
145 Записывает в bSavedShowBoneColors значение GeometryCollectionComponent->GetShowBoneColors()
146 Вызывает GeometryCollectionComponent->SetShowBoneColors(false)
147 Вызывает GeometryCollectionComponent->ForceNativeRendering(true)
149 Вызывает checkf(GetGeometryCollectionObject(), TEXT("Geometry Collection Component did not have a valid geometry collection object attached"))
150 Вызывает checkf(GetGeometryCollectionObject()->GetGeometryCollection(), TEXT("Geometry Collection Component did not have valid geometry collection data attached"))
```

<a id="sym-475427"></a>

## FMeshPaintGeometryCollectionComponentAdapter::OnRemoved

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintGeometryCollectionAdapter.cpp, строка 153 · function

```
void FMeshPaintGeometryCollectionComponentAdapter::OnRemoved()
```

AST · строки 153–161

```
155 Если (GeometryCollectionComponent.IsValid())
157   Вызывает GeometryCollectionComponent->SetShowBoneColors(bSavedShowBoneColors)
158   Записывает в bSavedShowBoneColors значение false
159   Вызывает GeometryCollectionComponent->ForceNativeRendering(false)
```

<a id="sym-475428"></a>

## FMeshPaintGeometryCollectionComponentAdapter::GetNumUVChannels

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintGeometryCollectionAdapter.cpp, строка 163 · function

```
int32 FMeshPaintGeometryCollectionComponentAdapter::GetNumUVChannels() const
```

AST · строки 163–170

```
165 Если (!IsValid())
167   Возвращает 0
169 Возвращает GetGeometryCollectionObject()->GetGeometryCollection()->NumUVLayers()
```

<a id="sym-475429"></a>

## FMeshPaintGeometryCollectionComponentAdapter::LineTraceComponent

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintGeometryCollectionAdapter.cpp, строка 172 · function

```
bool FMeshPaintGeometryCollectionComponentAdapter::LineTraceComponent(struct FHitResult & OutHit,const FVector Start,const FVector End,const struct FCollisionQueryParams & Params) const
```

AST · строки 172–243

```
176 Если (!IsValid())
178   Возвращает false
181 Объявляет — const bool bHitBounds = FMath::LineSphereIntersection(Start, End.GetSafeNormal(), (End - Start).SizeSquared(), GeometryCollectionComponent->Bounds.Origin, GeometryCollectionComponent->Bounds.SphereRadius);
182 Объявляет — const float SqrRadius = FMath::Square(GeometryCollectionComponent->Bounds.SphereRadius);
183 Объявляет — const bool bInsideBounds = (GeometryCollectionComponent->Bounds.ComputeSquaredDistanceFromBoxToPoint(Start) <= SqrRadius) || (GeometryCollectionComponent->Bounds.ComputeSquaredDistanceFromBoxToPoint(End) <= SqrRadius);
185 Объявляет — bool bHitTriangle = false;
186 Если (bHitBounds || bInsideBounds)
188   Объявляет — const FTransform& ComponentTransform = GeometryCollectionComponent->GetComponentTransform();
189   Объявляет — const FVector LocalStart = ComponentTransform.InverseTransformPosition(Start);
190   Объявляет — const FVector LocalEnd = ComponentTransform.InverseTransformPosition(End);
191   Объявляет — float MinDistance = FLT_MAX;
192   Объявляет — FVector Intersect;
193   Объявляет — FVector Normal;
194   Объявляет — UE::Geometry::FIndex3i FoundTriangle;
195   Объявляет — FVector HitPosition;
196   Если (!RayIntersectAdapter(FoundTriangle, HitPosition, LocalStart, LocalEnd))
198     Возвращает false
202   Объявляет — const FVector& P0 = MeshVertices[FoundTriangle.A];
203   Объявляет — const FVector& P1 = MeshVertices[FoundTriangle.B];
204   Объявляет — const FVector& P2 = MeshVertices[FoundTriangle.C];
206   Объявляет — const FVector TriNorm = (P1 - P0) ^ (P2 - P0);
209   Если (TriNorm.SizeSquared() > SMALL_NUMBER)
211     Объявляет — FVector IntersectPoint;
212     Объявляет — FVector HitNormal;
214     Объявляет — bool bHit = FMath::SegmentTriangleIntersection(LocalStart, LocalEnd, P0, P1, P2, IntersectPoint, HitNormal);
216     Если (bHit)
218       Объявляет — const float Distance = (LocalStart - IntersectPoint).SizeSquared();
219       Если (Distance < MinDistance)
221         Записывает в MinDistance значение Distance
222         Записывает в Intersect значение IntersectPoint
223         Записывает в Normal значение HitNormal
229   Если (MinDistance != FLT_MAX)
231     Записывает в OutHit.Component значение GeometryCollectionComponent
232     Записывает в OutHit.Normal значение ComponentTransform.TransformVector(Normal).GetSafeNormal()
233     Записывает в OutHit.ImpactNormal значение OutHit.Normal
234     Записывает в OutHit.ImpactPoint значение ComponentTransform.TransformPosition(Intersect)
235     Записывает в OutHit.Location значение OutHit.ImpactPoint
236     Записывает в OutHit.bBlockingHit значение true
237     Записывает в OutHit.Distance значение MinDistance
238     Записывает в bHitTriangle значение true
242 Возвращает bHitTriangle
```

<a id="sym-475430"></a>

## FMeshPaintGeometryCollectionComponentAdapter::QueryPaintableTextures

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintGeometryCollectionAdapter.cpp, строка 245 · function

```
void FMeshPaintGeometryCollectionComponentAdapter::QueryPaintableTextures(int32 MaterialIndex,int32 & OutDefaultIndex,TArray<struct FPaintableTexture> & InOutTextureList)
```

AST · строки 245–251

```
247 Если (GeometryCollectionComponent.IsValid())
249   Вызывает DefaultQueryPaintableTextures(MaterialIndex, GeometryCollectionComponent.Get(), OutDefaultIndex, InOutTextureList)
```

<a id="sym-475431"></a>

## FMeshPaintGeometryCollectionComponentAdapter::ApplyOrRemoveTextureOverride

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintGeometryCollectionAdapter.cpp, строка 253 · function

```
void FMeshPaintGeometryCollectionComponentAdapter::ApplyOrRemoveTextureOverride(UTexture * SourceTexture,UTexture * OverrideTexture,FMaterialUpdateContext & MaterialUpdateContext) const
```

AST · строки 253–259

```
255 Если (GeometryCollectionComponent.IsValid())
257   Вызывает TextureOverridesState.ApplyOrRemoveTextureOverride(GeometryCollectionComponent.Get(), SourceTexture, OverrideTexture, MaterialUpdateContext)
```

<a id="sym-475432"></a>

## FMeshPaintGeometryCollectionComponentAdapter::GetTextureCoordinate

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintGeometryCollectionAdapter.cpp, строка 261 · function

```
void FMeshPaintGeometryCollectionComponentAdapter::GetTextureCoordinate(int32 VertexIndex,int32 ChannelIndex,FVector2D & OutTextureCoordinate) const
```

AST · строки 261–268

```
263 Объявляет — const TManagedArray<FVector2f>* UVLayer = GetGeometryCollectionObject()->GetGeometryCollection()->FindUVLayer(ChannelIndex);
264 Если (UVLayer)
266   Записывает в OutTextureCoordinate значение (FVector2D)(*UVLayer)[VertexIndex]
```

<a id="sym-475433"></a>

## FMeshPaintGeometryCollectionComponentAdapter::PreEdit

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintGeometryCollectionAdapter.cpp, строка 270 · function

```
void FMeshPaintGeometryCollectionComponentAdapter::PreEdit()
```

AST · строки 270–281

```
272 Если (!IsValid())
274   Завершает вызов без значения
277 Вызывает FlushRenderingCommands()
279 Вызывает GeometryCollectionComponent->Modify()
280 Вызывает GetGeometryCollectionObject()->Modify()
```

<a id="sym-475434"></a>

## FMeshPaintGeometryCollectionComponentAdapter::PostEdit

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintGeometryCollectionAdapter.cpp, строка 283 · function

```
void FMeshPaintGeometryCollectionComponentAdapter::PostEdit()
```

AST · строки 283–291

```
285 Если (!GeometryCollectionComponent.IsValid())
287   Завершает вызов без значения
290 Вызывает GetGeometryCollectionObject()->RebuildRenderData()
```

<a id="sym-475435"></a>

## FMeshPaintGeometryCollectionComponentAdapter::GetVertexColor

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintGeometryCollectionAdapter.cpp, строка 293 · function

```
void FMeshPaintGeometryCollectionComponentAdapter::GetVertexColor(int32 VertexIndex,FColor & OutColor,bool bInstance) const
```

AST · строки 293–296

```
295 Записывает в OutColor значение GetGeometryCollectionObject()->GetGeometryCollection()->Color[VertexIndex].ToFColor(true)
```

<a id="sym-475436"></a>

## FMeshPaintGeometryCollectionComponentAdapter::SetVertexColor

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintGeometryCollectionAdapter.cpp, строка 298 · function

```
void FMeshPaintGeometryCollectionComponentAdapter::SetVertexColor(int32 VertexIndex,FColor Color,bool bInstance)
```

AST · строки 298–301

```
300 Записывает в GetGeometryCollectionObject()->GetGeometryCollection()->Color[VertexIndex] значение FLinearColor(Color)
```

<a id="sym-475437"></a>

## FMeshPaintGeometryCollectionComponentAdapter::GetComponentToWorldMatrix

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintGeometryCollectionAdapter.cpp, строка 303 · function

```
FMatrix FMeshPaintGeometryCollectionComponentAdapter::GetComponentToWorldMatrix() const
```

AST · строки 303–311

```
305 Если (!GeometryCollectionComponent.IsValid())
307   Возвращает FMatrix::Identity
310 Возвращает GeometryCollectionComponent->GetComponentToWorld().ToMatrixWithScale()
```

<a id="sym-475438"></a>

## FMeshPaintGeometryCollectionComponentAdapterFactory::Construct

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintGeometryCollectionAdapter.cpp, строка 316 · function

```
TSharedPtr<IMeshPaintComponentAdapter> FMeshPaintGeometryCollectionComponentAdapterFactory::Construct(class UMeshComponent * InComponent,int32 InMeshLODIndex) const
```

AST · строки 316–331

```
318 Если (UGeometryCollectionComponent* GeometryCollectionComponent = Cast<UGeometryCollectionComponent>(InComponent))
320   Если (GeometryCollectionComponent->GetRestCollection() != nullptr)
322     Объявляет — TSharedRef<FMeshPaintGeometryCollectionComponentAdapter> Result = MakeShareable(new FMeshPaintGeometryCollectionComponentAdapter());
323     Если (Result->Construct(InComponent, InMeshLODIndex))
325       Возвращает Result
330 Возвращает nullptr
```

<a id="sym-475439"></a>

## PropagateVertexPaintToSkeletalMesh

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 25 · prototype

```
void PropagateVertexPaintToSkeletalMesh(USkeletalMesh * SkeletalMesh,int32 LODIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-475440"></a>

## UMeshPaintingSubsystem::UMeshPaintingSubsystem

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 27 · function

```
UMeshPaintingSubsystem::UMeshPaintingSubsystem()
```

AST · строки 27–34

```
28 Инициализирует — : bNeedsRecache(true) , bSelectionSupportsVertexPaint(false) , bSelectionSupportsTextureColorPaint(false) , bSelectionSupportsTextureAssetPaint(false)
32 Пустое тело функции.
```

<a id="sym-475441"></a>

## UMeshPaintingSubsystem::HasPaintableMesh

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 36 · function

```
bool UMeshPaintingSubsystem::HasPaintableMesh(UActorComponent * Component)
```

AST · строки 36–39

```
38 Возвращает Cast<UMeshComponent>(Component) != nullptr
```

<a id="sym-475442"></a>

## UMeshPaintingSubsystem::RemoveInstanceVertexColors

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 41 · function

```
void UMeshPaintingSubsystem::RemoveInstanceVertexColors(UObject * Obj)
```

AST · строки 41–57

```
44 Объявляет — AActor* Actor = Cast<AActor>(Obj);
45 Если (Actor != nullptr)
47   Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents;
48   Вызывает Actor->GetComponents(StaticMeshComponents)
49   Перебор — for (const auto& StaticMeshComponent : StaticMeshComponents)
51     Если (StaticMeshComponent != nullptr)
53       Вызывает UMeshPaintingSubsystem::RemoveComponentInstanceVertexColors(StaticMeshComponent)
```

<a id="sym-475443"></a>

## UMeshPaintingSubsystem::RemoveComponentInstanceVertexColors

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 59 · function

```
void UMeshPaintingSubsystem::RemoveComponentInstanceVertexColors(UStaticMeshComponent * StaticMeshComponent)
```

AST · строки 59–81

```
61 Если (StaticMeshComponent != nullptr && StaticMeshComponent->GetStaticMesh() != nullptr)
64   Вызывает StaticMeshComponent->Modify()
69   Если (StaticMeshComponent->IsRenderStateCreated())
72     Объявляет — FComponentReregisterContext ComponentReregisterContext(StaticMeshComponent);
74     Вызывает StaticMeshComponent->RemoveInstanceVertexColors()
76   Иначе
78     Вызывает StaticMeshComponent->RemoveInstanceVertexColors()
```

<a id="sym-475444"></a>

## UMeshPaintingSubsystem::CreateMeshPaintTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 83 · function

```
UTexture * UMeshPaintingSubsystem::CreateMeshPaintTexture(UObject * Outer,uint32 TextureSize)
```

AST · строки 83–93

```
85 Объявляет — const uint32 AlignedTextureSize = MeshPaintVirtualTexture::GetAlignedTextureSize(TextureSize);
86 Объявляет — const uint32 TextureNumMips = FMath::FloorLog2(AlignedTextureSize) + 1;
88 Объявляет — UMeshPaintVirtualTexture* NewTexture = NewObject<UMeshPaintVirtualTexture>(Outer);
89 Вызывает NewTexture->Source.Init(AlignedTextureSize, AlignedTextureSize, 1, TextureNumMips, TSF_BGRA8)
90 Вызывает NewTexture->UpdateResource()
92 Возвращает NewTexture
```

<a id="sym-475445"></a>

## UMeshPaintingSubsystem::CreateComponentMeshPaintTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 95 · function

```
void UMeshPaintingSubsystem::CreateComponentMeshPaintTexture(UStaticMeshComponent * StaticMeshComponent)
```

AST · строки 95–111

```
97 Если (StaticMeshComponent != nullptr && StaticMeshComponent->GetMeshPaintTexture() == nullptr && StaticMeshComponent->CanMeshPaintTextureColors())
99   Вызывает StaticMeshComponent->Modify()
101   Объявляет — const uint32 TextureSize = StaticMeshComponent->GetMeshPaintTextureResolution();
102   Объявляет — const uint32 TextureNumMips = FMath::FloorLog2(TextureSize) + 1;
104   Объявляет — UMeshPaintVirtualTexture* NewTexture = NewObject<UMeshPaintVirtualTexture>(StaticMeshComponent);
105   Вызывает NewTexture->Source.Init(TextureSize, TextureSize, 1, TextureNumMips, TSF_BGRA8)
106   Записывает в NewTexture->OwningComponent значение MakeWeakObjectPtr(StaticMeshComponent)
107   Вызывает NewTexture->UpdateResource()
109   Вызывает StaticMeshComponent->SetMeshPaintTexture(NewTexture)
```

<a id="sym-475446"></a>

## UMeshPaintingSubsystem::CreateComponentMeshPaintTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 113 · function

```
void UMeshPaintingSubsystem::CreateComponentMeshPaintTexture(UStaticMeshComponent * StaticMeshComponent,FImageView const & InImage)
```

AST · строки 113–126

```
115 Если (StaticMeshComponent != nullptr)
117   Вызывает StaticMeshComponent->Modify()
119   Объявляет — UMeshPaintVirtualTexture* NewTexture = NewObject<UMeshPaintVirtualTexture>(StaticMeshComponent);
120   Вызывает NewTexture->Source.Init(InImage)
121   Записывает в NewTexture->OwningComponent значение MakeWeakObjectPtr(StaticMeshComponent)
122   Вызывает NewTexture->UpdateResource()
124   Вызывает StaticMeshComponent->SetMeshPaintTexture(NewTexture)
```

<a id="sym-475447"></a>

## UMeshPaintingSubsystem::RemoveComponentMeshPaintTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 128 · function

```
void UMeshPaintingSubsystem::RemoveComponentMeshPaintTexture(UStaticMeshComponent * StaticMeshComponent)
```

AST · строки 128–137

```
130 Если (StaticMeshComponent != nullptr && StaticMeshComponent->GetMeshPaintTexture() != nullptr)
133   Вызывает StaticMeshComponent->Modify()
135   Вызывает StaticMeshComponent->SetMeshPaintTexture(nullptr)
```

<a id="sym-475448"></a>

## UMeshPaintingSubsystem::PropagateColorsToRawMesh

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 139 · function

```
bool UMeshPaintingSubsystem::PropagateColorsToRawMesh(UStaticMesh * StaticMesh,int32 LODIndex,FStaticMeshComponentLODInfo & ComponentLODInfo)
```

AST · строки 139–229

```
141 Если (!ComponentLODInfo.OverrideVertexColors || !StaticMesh || !StaticMesh->IsSourceModelValid(LODIndex) || !StaticMesh->GetRenderData() || !StaticMesh->GetRenderData()->LODResources.IsValidIndex(LODIndex) || StaticMesh->GetOutermost()->bIsCookedForEditor)
148   Возвращает false
151 Объявляет — bool bPropagatedColors = false;
152 Объявляет — FStaticMeshSourceModel& SrcModel = StaticMesh->GetSourceModel(LODIndex);
153 Объявляет — FStaticMeshRenderData& RenderData = *StaticMesh->GetRenderData();
154 Объявляет — FStaticMeshLODResources& RenderModel = RenderData.LODResources[LODIndex];
155 Объявляет — FColorVertexBuffer& ColorVertexBuffer = *ComponentLODInfo.OverrideVertexColors;
157 Объявляет — FMeshDescription* MeshDescription = StaticMesh->GetMeshDescription(LODIndex);
159 Если (MeshDescription == nullptr)
161   Возвращает false
165 Если (RenderModel.WedgeMap.Num() > 0 && ColorVertexBuffer.GetNumVertices() == RenderModel.GetNumVertices() && RenderModel.WedgeMap.Num() == MeshDescription->VertexInstances().Num())
167   Объявляет — FStaticMeshAttributes Attributes(*MeshDescription);
168   Объявляет — TVertexInstanceAttributesRef<FVector4f> Colors = Attributes.GetVertexInstanceColors();
170   Объявляет — int32 VertexInstanceIndex = 0;
171   Перебор — for (const FVertexInstanceID VertexInstanceID : MeshDescription->VertexInstances().GetElementIDs())
173     Объявляет — FLinearColor WedgeColor = FLinearColor::White;
174     Объявляет — int32 Index = RenderModel.WedgeMap[VertexInstanceIndex];
175     Если (Index != INDEX_NONE)
177       Записывает в WedgeColor значение FLinearColor(ColorVertexBuffer.VertexColor(Index))
179     Записывает в Colors[VertexInstanceID] значение WedgeColor
180     Операция — VertexInstanceIndex++
182   Вызывает StaticMesh->CommitMeshDescription(LODIndex)
183   Записывает в bPropagatedColors значение true
185 Иначе
188   Если (ComponentLODInfo.OverrideVertexColors == nullptr)
190     Возвращает false
193   Объявляет — FStaticMeshAttributes Attributes(*MeshDescription);
195   Объявляет — TVertexInstanceAttributesRef<FVector4f> Colors = Attributes.GetVertexInstanceColors();
196   Объявляет — TVertexAttributesConstRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
197   Объявляет — TArray<FColor> NewVertexColors;
198   Объявляет — FPositionVertexBuffer TempPositionVertexBuffer;
199   Объявляет — int32 NumVertex = MeshDescription->Vertices().Num();
200   Объявляет — TArray<FVector3f> VertexPositionsDup;
201   Вызывает VertexPositionsDup.AddZeroed(NumVertex)
202   Объявляет — int32 VertexIndex = 0;
203   Перебор — for (const FVertexID VertexID : MeshDescription->Vertices().GetElementIDs())
205     Записывает в VertexPositionsDup[VertexIndex++] значение VertexPositions[VertexID]
207   Вызывает TempPositionVertexBuffer.Init(VertexPositionsDup)
208   Вызывает RemapPaintedVertexColors( ComponentLODInfo.PaintedVertices, ComponentLODInfo.OverrideVertexColors, RenderModel.VertexBuffers.PositionVertexBuffer, RenderModel.VertexBuffers.StaticMeshVertexBuffer, TempPositionVertexBuffer, /*OptionalVertexBuffer=*/ nullptr, NewVertexColors )
217   Если (NewVertexColors.Num() == NumVertex)
219     Перебор — for (const FVertexInstanceID VertexInstanceID : MeshDescription->VertexInstances().GetElementIDs())
221       Объявляет — const FVertexID VertexID = MeshDescription->GetVertexInstanceVertex(VertexInstanceID);
222       Записывает в Colors[VertexInstanceID] значение FLinearColor(NewVertexColors[VertexID.GetValue()])
224     Вызывает StaticMesh->CommitMeshDescription(LODIndex)
225     Записывает в bPropagatedColors значение true
228 Возвращает bPropagatedColors
```

<a id="sym-475449"></a>

## UMeshPaintingSubsystem::PaintVertex

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 231 · function

```
bool UMeshPaintingSubsystem::PaintVertex(const FVector & InVertexPosition,const FMeshPaintParameters & InParams,FColor & InOutVertexColor)
```

AST · строки 231–256

```
233 Объявляет — float SquaredDistanceToVertex2D;
234 Объявляет — float VertexDepthToBrush;
235 Если (UMeshPaintingSubsystem::IsPointInfluencedByBrush(InVertexPosition, InParams, SquaredDistanceToVertex2D, VertexDepthToBrush))
238   Объявляет — const float PaintAmount = UMeshPaintingSubsystem::ComputePaintMultiplier(SquaredDistanceToVertex2D, InParams.BrushStrength, InParams.InnerBrushRadius, InParams.BrushRadialFalloffRange, InParams.BrushDepth, InParams.BrushDepthFalloffRange, VertexDepthToBrush);
240   Объявляет — const FLinearColor OldColor = InOutVertexColor.ReinterpretAsLinear();
241   Объявляет — FLinearColor NewColor = OldColor;
243   Вызывает InParams.ApplyVertexDataDelegate.Broadcast(InParams, OldColor, NewColor, PaintAmount)
246   Записывает в InOutVertexColor.R значение FMath::Clamp(FMath::RoundToInt(NewColor.R * 255.0f), 0, 255)
247   Записывает в InOutVertexColor.G значение FMath::Clamp(FMath::RoundToInt(NewColor.G * 255.0f), 0, 255)
248   Записывает в InOutVertexColor.B значение FMath::Clamp(FMath::RoundToInt(NewColor.B * 255.0f), 0, 255)
249   Записывает в InOutVertexColor.A значение FMath::Clamp(FMath::RoundToInt(NewColor.A * 255.0f), 0, 255)
251   Возвращает true
255 Возвращает false
```

<a id="sym-475450"></a>

## UMeshPaintingSubsystem::ApplyVertexColorPaint

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 258 · function

```
void UMeshPaintingSubsystem::ApplyVertexColorPaint(const FMeshPaintParameters & InParams,const FLinearColor & OldColor,FLinearColor & NewColor,const float PaintAmount)
```

AST · строки 258–281

```
262 Если (InParams.bWriteRed)
264   Записывает в NewColor.R значение (OldColor.R < InParams.BrushColor.R) ? FMath::Min(InParams.BrushColor.R, OldColor.R + PaintAmount) : FMath::Max(InParams.BrushColor.R, OldColor.R - PaintAmount)
267 Если (InParams.bWriteGreen)
269   Записывает в NewColor.G значение (OldColor.G < InParams.BrushColor.G) ? FMath::Min(InParams.BrushColor.G, OldColor.G + PaintAmount) : FMath::Max(InParams.BrushColor.G, OldColor.G - PaintAmount)
272 Если (InParams.bWriteBlue)
274   Записывает в NewColor.B значение (OldColor.B < InParams.BrushColor.B) ? FMath::Min(InParams.BrushColor.B, OldColor.B + PaintAmount) : FMath::Max(InParams.BrushColor.B, OldColor.B - PaintAmount)
277 Если (InParams.bWriteAlpha)
279   Записывает в NewColor.A значение (OldColor.A < InParams.BrushColor.A) ? FMath::Min(InParams.BrushColor.A, OldColor.A + PaintAmount) : FMath::Max(InParams.BrushColor.A, OldColor.A - PaintAmount)
```

<a id="sym-475451"></a>

## UMeshPaintingSubsystem::ApplyVertexWeightPaint

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 283 · function

```
void UMeshPaintingSubsystem::ApplyVertexWeightPaint(const FMeshPaintParameters & InParams,const FLinearColor & OldColor,FLinearColor & NewColor,const float PaintAmount)
```

AST · строки 283–435

```
286 Вызывает check(InParams.TotalWeightCount > 1)
287 Вызывает check(InParams.TotalWeightCount <= MeshPaintDefs::MaxSupportedWeights)
296 Объявляет — const bool bUsingOneMinusTotal = InParams.TotalWeightCount == 2 || // Two textures: Use a lerp() in pixel shader (single value) InParams.TotalWeightCount == 5;
299 Вызывает check(bUsingOneMinusTotal || InParams.TotalWeightCount <= MeshPaintDefs::MaxSupportedPhysicalWeights)
302 Объявляет — const int32 TotalPhysicalWeights = bUsingOneMinusTotal ? InParams.TotalWeightCount - 1 : InParams.TotalWeightCount;
303 Объявляет — const bool bUseColorAlpha = TotalPhysicalWeights != 2 && // Two physical weights: Use RG instead of AR TotalPhysicalWeights != 3;
308 Вызывает check(InParams.PaintWeightIndex >= 0 && InParams.PaintWeightIndex < MeshPaintDefs::MaxSupportedWeights)
311 Объявляет — float Weights[MeshPaintDefs::MaxSupportedWeights];
313 Цикл — for (int32 CurWeightIndex = 0; CurWeightIndex < InParams.TotalWeightCount; ++CurWeightIndex)
315   Если (CurWeightIndex == TotalPhysicalWeights)
318     Объявляет — float OtherWeightsTotal = 0.0f;
319     Цикл — for (int32 OtherWeightIndex = 0; OtherWeightIndex < CurWeightIndex; ++OtherWeightIndex)
321       Обновляет OtherWeightsTotal операцией += с Weights[OtherWeightIndex]
323     Записывает в Weights[CurWeightIndex] значение 1.0f - OtherWeightsTotal
325   Иначе
327     Выбор ветви — switch (CurWeightIndex)
329       Ветка 0
330         Записывает в Weights[CurWeightIndex] значение bUseColorAlpha ? OldColor.A : OldColor.R
331         Выходит из ближайшего цикла или switch — break;
333       Ветка 1
334         Записывает в Weights[CurWeightIndex] значение bUseColorAlpha ? OldColor.R : OldColor.G
335         Выходит из ближайшего цикла или switch — break;
337       Ветка 2
338         Записывает в Weights[CurWeightIndex] значение bUseColorAlpha ? OldColor.G : OldColor.B
339         Выходит из ближайшего цикла или switch — break;
341       Ветка 3
342         Вызывает check(bUseColorAlpha)
343         Записывает в Weights[CurWeightIndex] значение OldColor.B
344         Выходит из ближайшего цикла или switch — break;
351 Обновляет Weights[InParams.PaintWeightIndex] операцией += с PaintAmount
352 Записывает в Weights[InParams.PaintWeightIndex] значение FMath::Clamp(Weights[InParams.PaintWeightIndex], 0.0f, 1.0f)
356 Объявляет — float OtherWeightsTotal = 0.0f;
357 Цикл — for (int32 CurWeightIndex = 0; CurWeightIndex < InParams.TotalWeightCount; ++CurWeightIndex)
359   Если (CurWeightIndex != InParams.PaintWeightIndex)
361     Обновляет OtherWeightsTotal операцией += с Weights[CurWeightIndex]
364 Объявляет — const float NormalizeTarget = 1.0f - Weights[InParams.PaintWeightIndex];
365 Цикл — for (int32 CurWeightIndex = 0; CurWeightIndex < InParams.TotalWeightCount; ++CurWeightIndex)
367   Если (CurWeightIndex != InParams.PaintWeightIndex)
369     Если (OtherWeightsTotal == 0.0f)
371       Записывает в Weights[CurWeightIndex] значение NormalizeTarget / (InParams.TotalWeightCount - 1)
373     Иначе
375       Записывает в Weights[CurWeightIndex] значение Weights[CurWeightIndex] / OtherWeightsTotal * NormalizeTarget
381 Объявляет — float WeightsTotal = 0.0f;
382 Цикл — for (int32 CurWeightIndex = 0; CurWeightIndex < InParams.TotalWeightCount; ++CurWeightIndex)
384   Обновляет WeightsTotal операцией += с Weights[CurWeightIndex]
386 Вызывает check(FMath::IsNearlyEqual(WeightsTotal, 1.0f, 0.01f))
389 Цикл — for (int32 CurWeightIndex = 0; CurWeightIndex < InParams.TotalWeightCount; ++CurWeightIndex)
392   Если (CurWeightIndex != TotalPhysicalWeights)
394     Выбор ветви — switch (CurWeightIndex)
396       Ветка 0
397         Если (bUseColorAlpha)
399           Записывает в NewColor.A значение Weights[CurWeightIndex]
401         Иначе
403           Записывает в NewColor.R значение Weights[CurWeightIndex]
405         Выходит из ближайшего цикла или switch — break;
407       Ветка 1
408         Если (bUseColorAlpha)
410           Записывает в NewColor.R значение Weights[CurWeightIndex]
412         Иначе
414           Записывает в NewColor.G значение Weights[CurWeightIndex]
416         Выходит из ближайшего цикла или switch — break;
418       Ветка 2
419         Если (bUseColorAlpha)
421           Записывает в NewColor.G значение Weights[CurWeightIndex]
423         Иначе
425           Записывает в NewColor.B значение Weights[CurWeightIndex]
427         Выходит из ближайшего цикла или switch — break;
429       Ветка 3
430         Записывает в NewColor.B значение Weights[CurWeightIndex]
431         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-475452"></a>

## UMeshPaintingSubsystem::GenerateColorForTextureWeight

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 437 · function

```
FLinearColor UMeshPaintingSubsystem::GenerateColorForTextureWeight(const int32 NumWeights,const int32 WeightIndex)
```

AST · строки 437–532

```
439 Объявляет — const bool bUsingOneMinusTotal = NumWeights == 2 || // Two textures: Use a lerp() in pixel shader (single value) NumWeights == 5;
442 Вызывает check(bUsingOneMinusTotal || NumWeights <= MeshPaintDefs::MaxSupportedPhysicalWeights)
445 Объявляет — const int32 TotalPhysicalWeights = bUsingOneMinusTotal ? NumWeights - 1 : NumWeights;
446 Объявляет — const bool bUseColorAlpha = TotalPhysicalWeights != 2 && // Two physical weights: Use RG instead of AR TotalPhysicalWeights != 3;
451 Вызывает check(WeightIndex >= 0 && WeightIndex < MeshPaintDefs::MaxSupportedWeights)
454 Объявляет — float Weights[MeshPaintDefs::MaxSupportedWeights];
456 Цикл — for (int32 CurWeightIndex = 0; CurWeightIndex < NumWeights; ++CurWeightIndex)
458   Если (CurWeightIndex == TotalPhysicalWeights)
461     Объявляет — float OtherWeightsTotal = 0.0f;
462     Цикл — for (int32 OtherWeightIndex = 0; OtherWeightIndex < CurWeightIndex; ++OtherWeightIndex)
464       Обновляет OtherWeightsTotal операцией += с Weights[OtherWeightIndex]
466     Записывает в Weights[CurWeightIndex] значение 1.0f - OtherWeightsTotal
468   Иначе
470     Если (CurWeightIndex == WeightIndex)
472       Записывает в Weights[CurWeightIndex] значение 1.0f
474     Иначе
476       Записывает в Weights[CurWeightIndex] значение 0.0f
482 Объявляет — FLinearColor NewColor(FLinearColor::Black);
484 Цикл — for (int32 CurWeightIndex = 0; CurWeightIndex < NumWeights; ++CurWeightIndex)
487   Если (CurWeightIndex != TotalPhysicalWeights)
489     Выбор ветви — switch (CurWeightIndex)
491       Ветка 0
492         Если (bUseColorAlpha)
494           Записывает в NewColor.A значение Weights[CurWeightIndex]
496         Иначе
498           Записывает в NewColor.R значение Weights[CurWeightIndex]
500         Выходит из ближайшего цикла или switch — break;
502       Ветка 1
503         Если (bUseColorAlpha)
505           Записывает в NewColor.R значение Weights[CurWeightIndex]
507         Иначе
509           Записывает в NewColor.G значение Weights[CurWeightIndex]
511         Выходит из ближайшего цикла или switch — break;
513       Ветка 2
514         Если (bUseColorAlpha)
516           Записывает в NewColor.G значение Weights[CurWeightIndex]
518         Иначе
520           Записывает в NewColor.B значение Weights[CurWeightIndex]
522         Выходит из ближайшего цикла или switch — break;
524       Ветка 3
525         Записывает в NewColor.B значение Weights[CurWeightIndex]
526         Выходит из ближайшего цикла или switch — break;
531 Возвращает NewColor
```

<a id="sym-475453"></a>

## UMeshPaintingSubsystem::ComputePaintMultiplier

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 534 · function

```
float UMeshPaintingSubsystem::ComputePaintMultiplier(float SquaredDistanceToVertex2D,float BrushStrength,float BrushInnerRadius,float BrushRadialFalloff,float BrushInnerDepth,float BrushDepthFallof,float VertexDepthToBrush)
```

AST · строки 534–562

```
536 Объявляет — float PaintAmount = 1.0f;
539 Объявляет — float DistanceToVertex2D = 0.0f;
540 Если (SquaredDistanceToVertex2D > KINDA_SMALL_NUMBER)
542   Записывает в DistanceToVertex2D значение FMath::Sqrt(SquaredDistanceToVertex2D)
546 Если (DistanceToVertex2D > BrushInnerRadius)
548   Объявляет — const float RadialBasedFalloff = (DistanceToVertex2D - BrushInnerRadius) / BrushRadialFalloff;
549   Обновляет PaintAmount операцией *= с 1.0f - RadialBasedFalloff
553 Если (VertexDepthToBrush > BrushInnerDepth)
555   Объявляет — const float DepthBasedFalloff = (VertexDepthToBrush - BrushInnerDepth) / BrushDepthFallof;
556   Обновляет PaintAmount операцией *= с 1.0f - DepthBasedFalloff
559 Обновляет PaintAmount операцией *= с BrushStrength
561 Возвращает PaintAmount
```

<a id="sym-475454"></a>

## UMeshPaintingSubsystem::IsPointInfluencedByBrush

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 564 · function

```
bool UMeshPaintingSubsystem::IsPointInfluencedByBrush(const FVector & InPosition,const FMeshPaintParameters & InParams,float & OutSquaredDistanceToVertex2D,float & OutVertexDepthToBrush)
```

AST · строки 564–586

```
567 Объявляет — FVector BrushSpaceVertexPosition = InParams.InverseBrushToWorldMatrix.TransformPosition(InPosition);
568 Объявляет — FVector2D BrushSpaceVertexPosition2D(BrushSpaceVertexPosition.X, BrushSpaceVertexPosition.Y);
571 Объявляет — const float SquaredDistanceToVertex2D = BrushSpaceVertexPosition2D.SizeSquared();
572 Если (SquaredDistanceToVertex2D <= InParams.SquaredBrushRadius)
576   Объявляет — const float VertexDepthToBrush = FMath::Abs(BrushSpaceVertexPosition.Z);
577   Если (VertexDepthToBrush <= InParams.BrushDepth)
579     Записывает в OutSquaredDistanceToVertex2D значение SquaredDistanceToVertex2D
580     Записывает в OutVertexDepthToBrush значение VertexDepthToBrush
581     Возвращает true
585 Возвращает false
```

<a id="sym-475455"></a>

## UMeshPaintingSubsystem::IsPointInfluencedByBrush

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 588 · function

```
bool UMeshPaintingSubsystem::IsPointInfluencedByBrush(const FVector2D & BrushSpacePosition,const float BrushRadius,float & OutInRangeValue)
```

AST · строки 588–598

```
590 Объявляет — const float DistanceToBrush = BrushSpacePosition.SizeSquared();
591 Если (DistanceToBrush <= BrushRadius)
593   Записывает в OutInRangeValue значение DistanceToBrush / BrushRadius
594   Возвращает true
597 Возвращает false
```

<a id="sym-475456"></a>

## UMeshPaintingSubsystem::GetVertexColorBufferSize

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 600 · function

```
uint32 UMeshPaintingSubsystem::GetVertexColorBufferSize(UMeshComponent * MeshComponent,int32 LODIndex,bool bInstance)
```

AST · строки 600–657

```
602 Вызывает checkf(MeshComponent != nullptr, TEXT("Invalid static mesh component ptr"))
604 Объявляет — uint32 SizeInBytes = 0;
607 Если (bInstance)
609   Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(MeshComponent))
611     Если (StaticMeshComponent->LODData.IsValidIndex(LODIndex))
613       Объявляет — const FStaticMeshComponentLODInfo& InstanceMeshLODInfo = StaticMeshComponent->LODData[LODIndex];
614       Если (InstanceMeshLODInfo.OverrideVertexColors)
616         Записывает в SizeInBytes значение InstanceMeshLODInfo.OverrideVertexColors->GetAllocatedSize()
620   Иначе
620     Если (USkinnedMeshComponent* SkinnedMeshComponent = Cast<USkinnedMeshComponent>(MeshComponent))
622       Если (SkinnedMeshComponent->LODInfo.IsValidIndex(LODIndex))
624         Объявляет — const FSkelMeshComponentLODInfo& LODInfo = SkinnedMeshComponent->LODInfo[LODIndex];
625         Если (LODInfo.OverrideVertexColors)
627           Записывает в SizeInBytes значение LODInfo.OverrideVertexColors->GetAllocatedSize()
633 Иначе
635   Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(MeshComponent))
637     Объявляет — UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
638     Вызывает checkf(StaticMesh != nullptr, TEXT("Invalid static mesh ptr"))
639     Если (StaticMesh->GetRenderData()->LODResources.IsValidIndex(LODIndex))
642       Объявляет — FStaticMeshLODResources& LODModel = StaticMesh->GetRenderData()->LODResources[LODIndex];
643       Записывает в SizeInBytes значение LODModel.VertexBuffers.ColorVertexBuffer.GetAllocatedSize()
646   Иначе
646     Если (USkinnedMeshComponent* SkinnedMeshComponent = Cast<USkinnedMeshComponent>(MeshComponent))
648       Объявляет — FSkeletalMeshRenderData* RenderData = SkinnedMeshComponent->GetSkeletalMeshRenderData();
649       Если (RenderData && RenderData->LODRenderData.IsValidIndex(LODIndex))
651         Записывает в SizeInBytes значение RenderData->LODRenderData[LODIndex].StaticVertexBuffers.ColorVertexBuffer.GetAllocatedSize()
656 Возвращает SizeInBytes
```

<a id="sym-475457"></a>

## UMeshPaintingSubsystem::GetMeshPaintTextureResourceSize

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 659 · function

```
uint32 UMeshPaintingSubsystem::GetMeshPaintTextureResourceSize(UMeshComponent * MeshComponent)
```

AST · строки 659–674

```
661 Если (UTexture* Texture = MeshComponent->GetMeshPaintTexture())
664   Если (!Texture->IsDefaultTexture())
666     Объявляет — FTexturePlatformData** PlatformDataPtr = Texture->GetRunningPlatformData();
667     Если (PlatformDataPtr != nullptr && *PlatformDataPtr != nullptr)
669       Возвращает (*PlatformDataPtr)->GetPayloadSize(0)
673 Возвращает 0
```

<a id="sym-475458"></a>

## UMeshPaintingSubsystem::GetVerticesForLOD

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 676 · function

```
TArray<FVector> UMeshPaintingSubsystem::GetVerticesForLOD(const UStaticMesh * StaticMesh,int32 LODIndex)
```

AST · строки 676–693

```
678 Вызывает checkf(StaticMesh != nullptr, TEXT("Invalid static mesh ptr"))
681 Объявляет — TArray<FVector> Vertices;
682 Если (StaticMesh->GetRenderData()->LODResources.IsValidIndex(LODIndex))
684   Объявляет — const FStaticMeshLODResources& LODModel = StaticMesh->GetRenderData()->LODResources[LODIndex];
685   Объявляет — const FPositionVertexBuffer* VertexBuffer = &LODModel.VertexBuffers.PositionVertexBuffer;
686   Объявляет — const uint32 NumVertices = VertexBuffer->GetNumVertices();
687   Цикл — for (uint32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
689     Вызывает Vertices.Add((FVector)VertexBuffer->VertexPosition(VertexIndex))
692 Возвращает Vertices
```

<a id="sym-475459"></a>

## UMeshPaintingSubsystem::GetColorDataForLOD

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 695 · function

```
TArray<FColor> UMeshPaintingSubsystem::GetColorDataForLOD(const UStaticMesh * StaticMesh,int32 LODIndex)
```

AST · строки 695–711

```
697 Вызывает checkf(StaticMesh != nullptr, TEXT("Invalid static mesh ptr"))
699 Объявляет — TArray<FColor> Colors;
700 Если (StaticMesh->GetRenderData()->LODResources.IsValidIndex(LODIndex))
702   Объявляет — const FStaticMeshLODResources& LODModel = StaticMesh->GetRenderData()->LODResources[LODIndex];
703   Объявляет — const FColorVertexBuffer& ColorBuffer = LODModel.VertexBuffers.ColorVertexBuffer;
704   Объявляет — const uint32 NumColors = ColorBuffer.GetNumVertices();
705   Цикл — for (uint32 ColorIndex = 0; ColorIndex < NumColors; ++ColorIndex)
707     Вызывает Colors.Add(ColorBuffer.VertexColor(ColorIndex))
710 Возвращает Colors
```

<a id="sym-475460"></a>

## UMeshPaintingSubsystem::GetInstanceColorDataForLOD

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 713 · function

```
TArray<FColor> UMeshPaintingSubsystem::GetInstanceColorDataForLOD(const UStaticMeshComponent * MeshComponent,int32 LODIndex)
```

AST · строки 713–734

```
715 Вызывает checkf(MeshComponent != nullptr, TEXT("Invalid static mesh component ptr"))
716 Объявляет — TArray<FColor> Colors;
719 Если (MeshComponent->LODData.IsValidIndex(LODIndex))
721   Объявляет — const FStaticMeshComponentLODInfo& ComponentLODInfo = MeshComponent->LODData[LODIndex];
722   Объявляет — const FColorVertexBuffer* ColorBuffer = ComponentLODInfo.OverrideVertexColors;
723   Если (ColorBuffer)
725     Объявляет — const uint32 NumColors = ColorBuffer->GetNumVertices();
726     Цикл — for (uint32 ColorIndex = 0; ColorIndex < NumColors; ++ColorIndex)
728       Вызывает Colors.Add(ColorBuffer->VertexColor(ColorIndex))
733 Возвращает Colors
```

<a id="sym-475461"></a>

## UMeshPaintingSubsystem::SetInstanceColorDataForLOD

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 736 · function

```
void UMeshPaintingSubsystem::SetInstanceColorDataForLOD(UStaticMeshComponent * MeshComponent,int32 LODIndex,const TArray<FColor> & Colors)
```

AST · строки 736–768

```
738 Вызывает checkf(MeshComponent != nullptr, TEXT("Invalid static mesh component ptr"))
740 Объявляет — const UStaticMesh* Mesh = MeshComponent->GetStaticMesh();
741 Если (Mesh)
743   Объявляет — const FStaticMeshLODResources& RenderData = Mesh->GetRenderData()->LODResources[LODIndex];
744   Объявляет — FStaticMeshComponentLODInfo& ComponentLodInfo = MeshComponent->LODData[LODIndex];
747   Если (ComponentLodInfo.OverrideVertexColors)
749     Вызывает ComponentLodInfo.ReleaseOverrideVertexColorsAndBlock()
753   Если (LODIndex > 0)
755     Записывает в MeshComponent->bCustomOverrideVertexColorPerLOD значение true
759   Записывает в ComponentLodInfo.OverrideVertexColors значение new FColorVertexBuffer
760   Вызывает ComponentLodInfo.OverrideVertexColors->InitFromColorArray(Colors)
763   Вызывает ComponentLodInfo.PaintedVertices.Empty()
764   Вызывает MeshComponent->CachePaintedDataIfNecessary()
766   Вызывает BeginInitResource(ComponentLodInfo.OverrideVertexColors)
```

<a id="sym-475462"></a>

## UMeshPaintingSubsystem::SetInstanceColorDataForLOD

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 770 · function

```
void UMeshPaintingSubsystem::SetInstanceColorDataForLOD(UStaticMeshComponent * MeshComponent,int32 LODIndex,const FColor FillColor,const FColor MaskColor)
```

AST · строки 770–828

```
772 Вызывает checkf(MeshComponent != nullptr, TEXT("Invalid static mesh component ptr"))
774 Объявляет — const UStaticMesh* Mesh = MeshComponent->GetStaticMesh();
775 Если (Mesh)
777   Объявляет — const FStaticMeshLODResources& RenderData = Mesh->GetRenderData()->LODResources[LODIndex];
779   Вызывает MeshComponent->SetLODDataCount(LODIndex + 1, MeshComponent->LODData.Num())
780   Объявляет — FStaticMeshComponentLODInfo& ComponentLodInfo = MeshComponent->LODData[LODIndex];
782   Если (MaskColor == FColor::White)
785     Если (ComponentLodInfo.OverrideVertexColors)
787       Вызывает ComponentLodInfo.ReleaseOverrideVertexColorsAndBlock()
791     Если (LODIndex > 0)
793       Записывает в MeshComponent->bCustomOverrideVertexColorPerLOD значение true
797     Записывает в ComponentLodInfo.OverrideVertexColors значение new FColorVertexBuffer
798     Вызывает ComponentLodInfo.OverrideVertexColors->InitFromSingleColor(FillColor, RenderData.GetNumVertices())
800   Иначе
802     Объявляет — const FStaticMeshLODResources& LODModel = MeshComponent->GetStaticMesh()->GetRenderData()->LODResources[LODIndex];
804     Если (ComponentLodInfo.OverrideVertexColors)
806       Объявляет — const uint32 NumVertices = ComponentLodInfo.OverrideVertexColors->GetNumVertices();
807       Цикл — for (uint32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
809         Вызывает ApplyFillWithMask(ComponentLodInfo.OverrideVertexColors->VertexColor(VertexIndex), MaskColor, FillColor)
812     Иначе
815       Записывает в ComponentLodInfo.OverrideVertexColors значение new FColorVertexBuffer
816       Объявляет — FColor NewFillColor(EForceInit::ForceInitToZero);
817       Вызывает ApplyFillWithMask(NewFillColor, MaskColor, FillColor)
818       Вызывает ComponentLodInfo.OverrideVertexColors->InitFromSingleColor(NewFillColor, RenderData.GetNumVertices())
823   Вызывает ComponentLodInfo.PaintedVertices.Empty()
824   Вызывает MeshComponent->CachePaintedDataIfNecessary()
826   Вызывает BeginInitResource(ComponentLodInfo.OverrideVertexColors)
```

<a id="sym-475463"></a>

## UMeshPaintingSubsystem::FillStaticMeshVertexColors

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 830 · function

```
void UMeshPaintingSubsystem::FillStaticMeshVertexColors(UStaticMeshComponent * MeshComponent,int32 LODIndex,const FColor FillColor,const FColor MaskColor)
```

AST · строки 830–851

```
832 Объявляет — UStaticMesh* Mesh = MeshComponent->GetStaticMesh();
833 Если (Mesh)
835   Объявляет — const int32 NumLODs = Mesh->GetNumLODs();
836   Если (LODIndex < NumLODs)
838     Если (LODIndex == -1)
840       Цикл — for (LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
842         Вызывает UMeshPaintingSubsystem::SetInstanceColorDataForLOD(MeshComponent, LODIndex, FillColor, MaskColor)
845     Иначе
847       Вызывает UMeshPaintingSubsystem::SetInstanceColorDataForLOD(MeshComponent, LODIndex, FillColor, MaskColor)
```

<a id="sym-475464"></a>

## UMeshPaintingSubsystem::FillSkeletalMeshVertexColors

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 853 · function

```
void UMeshPaintingSubsystem::FillSkeletalMeshVertexColors(USkeletalMeshComponent * MeshComponent,int32 LODIndex,const FColor FillColor,const FColor MaskColor)
```

AST · строки 853–886

```
855 Объявляет — TUniquePtr< FSkinnedMeshComponentRecreateRenderStateContext > RecreateRenderStateContext;
856 Объявляет — USkeletalMesh* Mesh = MeshComponent->GetSkeletalMeshAsset();
857 Если (Mesh)
860   Вызывает Mesh->SetFlags(RF_Transactional)
861   Вызывает Mesh->Modify()
862   Вызывает Mesh->SetHasVertexColors(true)
863   Вызывает Mesh->SetVertexColorGuid(FGuid::NewGuid())
866   Вызывает Mesh->ReleaseResources()
870   Вызывает Mesh->ReleaseResourcesFence.Wait()
872   Объявляет — const int32 NumLODs = Mesh->GetLODNum();
873   Если (NumLODs > 0)
875     Записывает в RecreateRenderStateContext значение MakeUnique<FSkinnedMeshComponentRecreateRenderStateContext>(Mesh)
878     Цикл — for (LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
880       Вызывает UMeshPaintingSubsystem::SetColorDataForLOD(Mesh, LODIndex, FillColor, MaskColor)
881       Вызывает PropagateVertexPaintToSkeletalMesh(Mesh, LODIndex)
883     Вызывает Mesh->InitResources()
```

<a id="sym-475465"></a>

## UMeshPaintingSubsystem::SetColorDataForLOD

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 888 · function

```
void UMeshPaintingSubsystem::SetColorDataForLOD(USkeletalMesh * SkeletalMesh,int32 LODIndex,const FColor FillColor,const FColor MaskColor)
```

AST · строки 888–929

```
890 Вызывает checkf(SkeletalMesh != nullptr, TEXT("Invalid Skeletal Mesh Ptr"))
891 Объявляет — FSkeletalMeshRenderData* Resource = SkeletalMesh->GetResourceForRendering();
892 Если (Resource && Resource->LODRenderData.IsValidIndex(LODIndex))
894   Объявляет — FSkeletalMeshLODRenderData& LODData = Resource->LODRenderData[LODIndex];
896   Если (MaskColor == FColor::White)
898     Вызывает LODData.StaticVertexBuffers.ColorVertexBuffer.InitFromSingleColor(FillColor, LODData.GetNumVertices())
900   Иначе
903     Объявляет — const uint32 NumVertices = LODData.StaticVertexBuffers.ColorVertexBuffer.GetNumVertices();
904     Цикл — for (uint32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
906       Вызывает ApplyFillWithMask(LODData.StaticVertexBuffers.ColorVertexBuffer.VertexColor(VertexIndex), MaskColor, FillColor)
910   Вызывает BeginInitResource(&LODData.StaticVertexBuffers.ColorVertexBuffer)
913 Вызывает checkf(SkeletalMesh->GetImportedModel()->LODModels.IsValidIndex(LODIndex), TEXT("Invalid Imported Model index for vertex painting"))
914 Объявляет — FSkeletalMeshLODModel& LODModel = SkeletalMesh->GetImportedModel()->LODModels[LODIndex];
915 Объявляет — const uint32 NumVertices = LODModel.NumVertices;
916 Цикл — for (uint32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
918   Объявляет — int32 SectionIndex = INDEX_NONE;
919   Объявляет — int32 SectionVertexIndex = INDEX_NONE;
920   Вызывает LODModel.GetSectionFromVertexIndex(VertexIndex, SectionIndex, SectionVertexIndex)
922   Вызывает ApplyFillWithMask(LODModel.Sections[SectionIndex].SoftVertices[SectionVertexIndex].Color, MaskColor, FillColor)
925 Если (!SkeletalMesh->GetLODInfo(LODIndex)->bHasPerLODVertexColors)
927   Записывает в SkeletalMesh->GetLODInfo(LODIndex)->bHasPerLODVertexColors значение true
```

<a id="sym-475466"></a>

## UMeshPaintingSubsystem::ApplyFillWithMask

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 931 · function

```
void UMeshPaintingSubsystem::ApplyFillWithMask(FColor & InOutColor,const FColor & MaskColor,const FColor & FillColor)
```

AST · строки 931–937

```
933 Записывает в InOutColor.R значение ((InOutColor.R & (~MaskColor.R)) | (FillColor.R & MaskColor.R))
934 Записывает в InOutColor.G значение ((InOutColor.G & (~MaskColor.G)) | (FillColor.G & MaskColor.G))
935 Записывает в InOutColor.B значение ((InOutColor.B & (~MaskColor.B)) | (FillColor.B & MaskColor.B))
936 Записывает в InOutColor.A значение ((InOutColor.A & (~MaskColor.A)) | (FillColor.A & MaskColor.A))
```

<a id="sym-475467"></a>

## UMeshPaintingSubsystem::ForceRenderMeshLOD

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 940 · function

```
void UMeshPaintingSubsystem::ForceRenderMeshLOD(UMeshComponent * Component,int32 LODIndex)
```

AST · строки 940–951

```
943 Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component))
945   Вызывает StaticMeshComponent->SetForcedLodModel(LODIndex + 1)
947 Иначе
947   Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(Component))
949     Вызывает SkeletalMeshComponent->SetForcedLOD(LODIndex + 1)
```

<a id="sym-475468"></a>

## UMeshPaintingSubsystem::ApplyVertexColorsToAllLODs

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 953 · function

```
void UMeshPaintingSubsystem::ApplyVertexColorsToAllLODs(IMeshPaintComponentAdapter & GeometryInfo,UMeshComponent * InMeshComponent)
```

AST · строки 953–963

```
955 Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(InMeshComponent))
957   Вызывает ApplyVertexColorsToAllLODs(GeometryInfo, StaticMeshComponent)
959 Иначе
959   Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(InMeshComponent))
961     Вызывает ApplyVertexColorsToAllLODs(GeometryInfo, SkeletalMeshComponent)
```

<a id="sym-475469"></a>

## UMeshPaintingSubsystem::ApplyVertexColorsToAllLODs

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 965 · function

```
void UMeshPaintingSubsystem::ApplyVertexColorsToAllLODs(IMeshPaintComponentAdapter & GeometryInfo,UStaticMeshComponent * StaticMeshComponent)
```

AST · строки 965–1046

```
968 Если (!StaticMeshComponent || !StaticMeshComponent->GetStaticMesh())
970   Завершает вызов без значения
973 Если (StaticMeshComponent->LODData.Num() < 1)
976   Завершает вызов без значения
980 Если (StaticMeshComponent->LODData[0].OverrideVertexColors == nullptr && StaticMeshComponent->LODData[0].PaintedVertices.Num() <= 0)
982   Завершает вызов без значения
985 Записывает в StaticMeshComponent->bCustomOverrideVertexColorPerLOD значение false
987 Объявляет — uint32 NumLODs = StaticMeshComponent->GetStaticMesh()->GetRenderData()->LODResources.Num();
988 Вызывает StaticMeshComponent->Modify()
991 Вызывает StaticMeshComponent->SetLODDataCount(NumLODs, StaticMeshComponent->LODData.Num())
992 Цикл — for (uint32 i = 1; i < NumLODs; ++i)
994   Объявляет — FStaticMeshComponentLODInfo* CurrInstanceMeshLODInfo = &StaticMeshComponent->LODData[i];
995   Объявляет — FStaticMeshLODResources& CurrRenderData = StaticMeshComponent->GetStaticMesh()->GetRenderData()->LODResources[i];
997   Если (CurrInstanceMeshLODInfo->OverrideVertexColors && CurrInstanceMeshLODInfo->OverrideVertexColors->GetNumVertices() != CurrRenderData.GetNumVertices())
1000     Вызывает CurrInstanceMeshLODInfo->ReleaseOverrideVertexColorsAndBlock()
1003   Если (CurrInstanceMeshLODInfo->OverrideVertexColors)
1005     Вызывает CurrInstanceMeshLODInfo->BeginReleaseOverrideVertexColors()
1007   Иначе
1010     Записывает в CurrInstanceMeshLODInfo->OverrideVertexColors значение new FColorVertexBuffer
1014 Вызывает FlushRenderingCommands()
1016 Объявляет — const FStaticMeshComponentLODInfo& SourceCompLODInfo = StaticMeshComponent->LODData[0];
1017 Объявляет — const FStaticMeshLODResources& SourceRenderData = StaticMeshComponent->GetStaticMesh()->GetRenderData()->LODResources[0];
1018 Цикл — for (uint32 i = 1; i < NumLODs; ++i)
1020   Объявляет — FStaticMeshComponentLODInfo& CurCompLODInfo = StaticMeshComponent->LODData[i];
1021   Объявляет — FStaticMeshLODResources& CurRenderData = StaticMeshComponent->GetStaticMesh()->GetRenderData()->LODResources[i];
1023   Вызывает check(CurCompLODInfo.OverrideVertexColors)
1024   Вызывает check(SourceCompLODInfo.OverrideVertexColors)
1026   Объявляет — TArray<FColor> NewOverrideColors;
1028   Вызывает RemapPaintedVertexColors( SourceCompLODInfo.PaintedVertices, SourceCompLODInfo.OverrideVertexColors, SourceRenderData.VertexBuffers.PositionVertexBuffer, SourceRenderData.VertexBuffers.StaticMeshVertexBuffer, CurRenderData.VertexBuffers.PositionVertexBuffer, &CurRenderData.VertexBuffers.StaticMeshVertexBuffer, NewOverrideColors )
1038   Если (NewOverrideColors.Num())
1040     Вызывает CurCompLODInfo.OverrideVertexColors->InitFromColorArray(NewOverrideColors)
1044   Вызывает BeginInitResource(CurCompLODInfo.OverrideVertexColors)
```

<a id="sym-475470"></a>

## UMeshPaintingSubsystem::TryGetNumberOfLODs

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1048 · function

```
bool UMeshPaintingSubsystem::TryGetNumberOfLODs(const UMeshComponent * MeshComponent,int32 & OutNumLODs)
```

AST · строки 1048–1070

```
1050 Если (const UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(MeshComponent))
1052   Объявляет — const UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
1053   Если (StaticMesh != nullptr)
1055     Записывает в OutNumLODs значение StaticMesh->GetNumLODs()
1056     Возвращает true
1059 Иначе
1059   Если (const USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(MeshComponent))
1061     Объявляет — const USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
1062     Если (SkeletalMesh != nullptr)
1064       Записывает в OutNumLODs значение SkeletalMesh->GetLODNum()
1065       Возвращает true
1069 Возвращает false
```

<a id="sym-475471"></a>

## UMeshPaintingSubsystem::GetNumberOfLODs

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1072 · function

```
int32 UMeshPaintingSubsystem::GetNumberOfLODs(const UMeshComponent * MeshComponent)
```

AST · строки 1072–1077

```
1074 Объявляет — int32 NumLODs = 1;
1075 Вызывает TryGetNumberOfLODs(MeshComponent, NumLODs)
1076 Возвращает NumLODs
```

<a id="sym-475472"></a>

## UMeshPaintingSubsystem::GetNumberOfUVs

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1079 · function

```
int32 UMeshPaintingSubsystem::GetNumberOfUVs(const UMeshComponent * MeshComponent,int32 LODIndex) const
```

AST · строки 1079–1101

```
1081 Объявляет — int32 NumUVs = 0;
1083 Если (const UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(MeshComponent))
1085   Объявляет — const UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
1086   Если (StaticMesh != nullptr && StaticMesh->GetRenderData()->LODResources.IsValidIndex(LODIndex))
1088     Записывает в NumUVs значение StaticMesh->GetRenderData()->LODResources[LODIndex].GetNumTexCoords()
1091 Иначе
1091   Если (const USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(MeshComponent))
1093     Объявляет — const USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
1094     Если (SkeletalMesh != nullptr && SkeletalMesh->GetResourceForRendering() && SkeletalMesh->GetResourceForRendering()->LODRenderData.IsValidIndex(LODIndex))
1096       Записывает в NumUVs значение SkeletalMesh->GetResourceForRendering()->LODRenderData[LODIndex].GetNumTexCoords()
1100 Возвращает NumUVs
```

<a id="sym-475473"></a>

## UMeshPaintingSubsystem::DoesMeshComponentContainPerLODColors

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1103 · function

```
bool UMeshPaintingSubsystem::DoesMeshComponentContainPerLODColors(const UMeshComponent * MeshComponent)
```

AST · строки 1103–1147

```
1105 Объявляет — bool bPerLODColors = false;
1107 Если (const UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(MeshComponent))
1109   Записывает в bPerLODColors значение StaticMeshComponent->bCustomOverrideVertexColorPerLOD
1111   Объявляет — bool bInstancedLODColors = false;
1112   Если (bPerLODColors)
1115     Объявляет — const int32 NumLODs = StaticMeshComponent->LODData.Num();
1117     Цикл — for (int32 LODIndex = 1; LODIndex < NumLODs; ++LODIndex)
1119       Если (StaticMeshComponent->LODData[LODIndex].PaintedVertices.Num() > 0)
1121         Записывает в bInstancedLODColors значение true
1122         Выходит из ближайшего цикла или switch — break;
1127   Записывает в bPerLODColors значение bPerLODColors && bInstancedLODColors
1129 Иначе
1129   Если (const USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(MeshComponent))
1131     Если (const USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset())
1134       Цикл — for (int32 LODIndex = 1, NumLODs = SkeletalMesh->GetLODNum(); LODIndex < NumLODs; ++LODIndex)
1136         Объявляет — const FSkeletalMeshLODInfo* Info = SkeletalMesh->GetLODInfo(LODIndex);
1137         Если (Info->bHasPerLODVertexColors)
1139           Записывает в bPerLODColors значение true
1140           Выходит из ближайшего цикла или switch — break;
1146 Возвращает bPerLODColors
```

<a id="sym-475474"></a>

## UMeshPaintingSubsystem::GetInstanceColorDataInfo

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1149 · function

```
void UMeshPaintingSubsystem::GetInstanceColorDataInfo(const UStaticMeshComponent * StaticMeshComponent,int32 LODIndex,int32 & OutTotalInstanceVertexColorBytes)
```

AST · строки 1149–1164

```
1151 Вызывает checkf(StaticMeshComponent, TEXT("Invalid StaticMeshComponent"))
1152 Записывает в OutTotalInstanceVertexColorBytes значение 0
1154 Объявляет — const UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
1155 Если (StaticMesh != nullptr && StaticMesh->GetNumLODs() > (int32)LODIndex && StaticMeshComponent->LODData.IsValidIndex(LODIndex))
1158   Объявляет — const FStaticMeshComponentLODInfo& InstanceMeshLODInfo = StaticMeshComponent->LODData[LODIndex];
1159   Если (InstanceMeshLODInfo.OverrideVertexColors)
1161     Обновляет OutTotalInstanceVertexColorBytes операцией += с InstanceMeshLODInfo.OverrideVertexColors->GetAllocatedSize()
```

<a id="sym-475475"></a>

## UMeshPaintingSubsystem::PickVertexColorFromTextureData

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1166 · function

```
FColor UMeshPaintingSubsystem::PickVertexColorFromTextureData(const uint8 * MipData,const FVector2D & UVCoordinate,const UTexture2D * Texture,const FColor ColorMask)
```

AST · строки 1166–1192

```
1168 Вызывает checkf(MipData, TEXT("Invalid texture MIP data"))
1169 Объявляет — FColor VertexColor = FColor::Black;
1171 Если ((UVCoordinate.X >= 0.0f) && (UVCoordinate.X < 1.0f) && (UVCoordinate.Y >= 0.0f) && (UVCoordinate.Y < 1.0f))
1173   Объявляет — const int32 X = Texture->GetSizeX()*UVCoordinate.X;
1174   Объявляет — const int32 Y = Texture->GetSizeY()*UVCoordinate.Y;
1176   Объявляет — const int32 Index = ((Y * Texture->GetSizeX()) + X) * 4;
1177   Записывает в VertexColor.B значение MipData[Index + 0]
1178   Записывает в VertexColor.G значение MipData[Index + 1]
1179   Записывает в VertexColor.R значение MipData[Index + 2]
1180   Записывает в VertexColor.A значение MipData[Index + 3]
1182   Обновляет VertexColor.DWColor() операцией &= с ColorMask.DWColor()
1186 Если (Texture->SRGB)
1188   Записывает в VertexColor значение FLinearColor(VertexColor).ToFColor(false)
1191 Возвращает VertexColor
```

<a id="sym-475476"></a>

## UMeshPaintingSubsystem::GetPerVertexPaintInfluencedVertices

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1195 · function

```
bool UMeshPaintingSubsystem::GetPerVertexPaintInfluencedVertices(FPerVertexPaintActionArgs & InArgs,TSet<int32> & InfluencedVertices)
```

AST · строки 1195–1213

```
1198 Объявляет — const FMatrix& ComponentToWorldMatrix = InArgs.Adapter->GetComponentToWorldMatrix();
1201 Объявляет — const FVector ComponentSpaceCameraPosition(ComponentToWorldMatrix.InverseTransformPosition(InArgs.CameraPosition));
1202 Объявляет — const FVector ComponentSpaceBrushPosition(ComponentToWorldMatrix.InverseTransformPosition(InArgs.HitResult.Location));
1205 Объявляет — const float BrushRadius = InArgs.BrushProperties->BrushRadius;
1206 Объявляет — const float ComponentSpaceBrushRadius = ComponentToWorldMatrix.InverseTransformVector(FVector(BrushRadius, 0.0f, 0.0f)).Size();
1207 Объявляет — const float ComponentSpaceSquaredBrushRadius = ComponentSpaceBrushRadius * ComponentSpaceBrushRadius;
1210 Вызывает InArgs.Adapter->GetInfluencedVertexIndices(ComponentSpaceSquaredBrushRadius, ComponentSpaceBrushPosition, ComponentSpaceCameraPosition, InArgs.BrushProperties->bOnlyFrontFacingTriangles, InfluencedVertices)
1212 Возвращает (InfluencedVertices.Num() > 0)
```

<a id="sym-475477"></a>

## UMeshPaintingSubsystem::ApplyPerVertexPaintAction

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1215 · function

```
bool UMeshPaintingSubsystem::ApplyPerVertexPaintAction(FPerVertexPaintActionArgs & InArgs,FPerVertexPaintAction Action)
```

AST · строки 1215–1233

```
1218 Объявляет — TSet<int32> InfluencedVertices;
1219 Вызывает GetPerVertexPaintInfluencedVertices(InArgs, InfluencedVertices)
1221 Если (InfluencedVertices.Num())
1223   Вызывает InArgs.Adapter->PreEdit()
1224   Перебор — for (const int32 VertexIndex : InfluencedVertices)
1227     Вызывает Action.ExecuteIfBound(InArgs, VertexIndex)
1229   Вызывает InArgs.Adapter->PostEdit()
1232 Возвращает (InfluencedVertices.Num() > 0)
```

<a id="sym-475478"></a>

## UMeshPaintingSubsystem::ApplyPerTrianglePaintAction

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1235 · function

```
bool UMeshPaintingSubsystem::ApplyPerTrianglePaintAction(IMeshPaintComponentAdapter * Adapter,const FVector & CameraPosition,const FVector & HitPosition,const UBrushBaseProperties * Settings,FPerTrianglePaintAction Action,bool bOnlyFrontFacingTriangles)
```

AST · строки 1235–1271

```
1238 Объявляет — const FMatrix& ComponentToWorldMatrix = Adapter->GetComponentToWorldMatrix();
1241 Объявляет — const FVector ComponentSpaceCameraPosition(ComponentToWorldMatrix.InverseTransformPosition(CameraPosition));
1242 Объявляет — const FVector ComponentSpaceBrushPosition(ComponentToWorldMatrix.InverseTransformPosition(HitPosition));
1245 Объявляет — const float BrushRadius = Settings->BrushRadius;
1246 Объявляет — const float ComponentSpaceBrushRadius = ComponentToWorldMatrix.InverseTransformVector(FVector(BrushRadius, 0.0f, 0.0f)).Size();
1247 Объявляет — const float ComponentSpaceSquaredBrushRadius = ComponentSpaceBrushRadius * ComponentSpaceBrushRadius;
1250 Объявляет — TArray<uint32> InfluencedTriangles = Adapter->SphereIntersectTriangles( ComponentSpaceSquaredBrushRadius, ComponentSpaceBrushPosition, ComponentSpaceCameraPosition, bOnlyFrontFacingTriangles);
1256 Объявляет — int32 TriangleIndices[3];
1258 Объявляет — const TArray<uint32> VertexIndices = Adapter->GetMeshIndices();
1259 Перебор — for (uint32 TriangleIndex : InfluencedTriangles)
1262   Цикл — for (int32 TriVertexNum = 0; TriVertexNum < 3; ++TriVertexNum)
1264     Записывает в TriangleIndices[TriVertexNum] значение VertexIndices[TriangleIndex * 3 + TriVertexNum]
1267   Вызывает Action.Execute(Adapter, TriangleIndex, TriangleIndices)
1270 Возвращает (InfluencedTriangles.Num() > 0)
```

<a id="sym-475479"></a>

## FVertexColorPropogationOctreeSemantics::GetBoundingBox

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1297 · function

```
FBoxCenterAndExtent FVertexColorPropogationOctreeSemantics::GetBoundingBox(const FPaintedMeshVertex & Element)
```

Возвращает результат FBoxCenterAndExtent с аргументами  Element.Position, FVector::ZeroVector . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1297–1300

```
1299 Возвращает FBoxCenterAndExtent( Element.Position, FVector::ZeroVector )
```

<a id="sym-475480"></a>

## FVertexColorPropogationOctreeSemantics::AreElementsEqual

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1310 · function

```
bool FVertexColorPropogationOctreeSemantics::AreElementsEqual(const FPaintedMeshVertex & A,const FPaintedMeshVertex & B)
```

AST · строки 1310–1313

```
1312 Возвращает ( A.Position == B.Position && A.Normal == B.Normal && A.Color == B.Color )
```

<a id="sym-475481"></a>

## FVertexColorPropogationOctreeSemantics::SetElementId

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1316 · function

```
void FVertexColorPropogationOctreeSemantics::SetElementId(const FPaintedMeshVertex & Element,FOctreeElementId2 Id)
```

AST · строки 1316–1318

```
1317 Пустое тело функции.
```

<a id="sym-475482"></a>

## UMeshPaintingSubsystem::ApplyVertexColorsToAllLODs

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1322 · function

```
void UMeshPaintingSubsystem::ApplyVertexColorsToAllLODs(IMeshPaintComponentAdapter & GeometryInfo,USkeletalMeshComponent * SkeletalMeshComponent)
```

AST · строки 1322–1456

```
1324 Вызывает checkf(SkeletalMeshComponent != nullptr, TEXT("Invalid Skeletal Mesh Component"))
1325 Объявляет — USkeletalMesh* Mesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
1326 Если (Mesh)
1328   Объявляет — FSkeletalMeshRenderData* Resource = Mesh->GetResourceForRendering();
1329   Объявляет — FSkeletalMeshModel* SrcMesh = Mesh->GetImportedModel();
1330   Если (Resource)
1332     Объявляет — const int32 NumLODs = Resource->LODRenderData.Num();
1333     Если (NumLODs > 1)
1335       Объявляет — const FSkeletalMeshLODRenderData& BaseLOD = Resource->LODRenderData[0];
1336       Вызывает GeometryInfo.PreEdit()
1338       Вызывает PropagateVertexPaintToSkeletalMesh(Mesh, 0)
1340       Объявляет — FBox BaseBounds(ForceInitToZero);
1342       Объявляет — TArray<FPaintedMeshVertex> PaintedVertices;
1343       Вызывает PaintedVertices.Empty(BaseLOD.GetNumVertices())
1345       Объявляет — FPaintedMeshVertex PaintedVertex;
1346       Цикл — for (uint32 VertexIndex = 0; VertexIndex < BaseLOD.GetNumVertices(); ++VertexIndex )
1348         Объявляет — const FVector VertexPos = (FVector)BaseLOD.StaticVertexBuffers.PositionVertexBuffer.VertexPosition(VertexIndex);
1350         Объявляет — FPackedNormal VertexTangentX, VertexTangentZ;
1351         Записывает в VertexTangentX значение BaseLOD.StaticVertexBuffers.StaticMeshVertexBuffer.VertexTangentX(VertexIndex)
1352         Записывает в VertexTangentZ значение BaseLOD.StaticVertexBuffers.StaticMeshVertexBuffer.VertexTangentZ(VertexIndex)
1354         Обновляет BaseBounds операцией += с VertexPos
1355         Записывает в PaintedVertex.Position значение VertexPos
1356         Записывает в PaintedVertex.Normal значение VertexTangentZ
1357         Записывает в PaintedVertex.Color значение BaseLOD.StaticVertexBuffers.ColorVertexBuffer.VertexColor(VertexIndex)
1358         Вызывает PaintedVertices.Add(PaintedVertex)
1361       Цикл — for (int32 LODIndex = 1; LODIndex < NumLODs; ++LODIndex)
1364         Объявляет — FSkeletalMeshLODRenderData& ApplyLOD = Resource->LODRenderData[LODIndex];
1365         Объявляет — FSkeletalMeshLODModel& SrcLOD = SrcMesh->LODModels[LODIndex];
1367         Объявляет — FBox CombinedBounds = BaseBounds;
1368         Записывает в Mesh->GetLODInfo(LODIndex)->bHasPerLODVertexColors значение false
1370         Если (!ApplyLOD.StaticVertexBuffers.ColorVertexBuffer.IsInitialized())
1372           Вызывает ApplyLOD.StaticVertexBuffers.ColorVertexBuffer.InitFromSingleColor(FColor::White, ApplyLOD.GetNumVertices())
1375         Цикл — for (uint32 VertIndex=0; VertIndex<ApplyLOD.GetNumVertices(); VertIndex++)
1377           Объявляет — const FVector VertexPos = (FVector)ApplyLOD.StaticVertexBuffers.PositionVertexBuffer.VertexPosition(VertIndex);
1378           Обновляет CombinedBounds операцией += с VertexPos
1381         Объявляет — TVertexColorPropogationPosOctree VertPosOctree(CombinedBounds.GetCenter(), CombinedBounds.GetExtent().GetMax());
1384         Перебор — for (const FPaintedMeshVertex& Vertex : PaintedVertices)
1386           Вызывает VertPosOctree.AddElement(Vertex)
1391         Объявляет — const float DistanceOverNormalThreshold = KINDA_SMALL_NUMBER;
1392         Вызывает check(SrcLOD.NumVertices == ApplyLOD.GetNumVertices())
1393         Цикл — for (uint32 VertexIndex = 0; VertexIndex < ApplyLOD.GetNumVertices(); ++VertexIndex)
1395           Объявляет — TArray<FPaintedMeshVertex> PointsToConsider;
1396           Объявляет — const FVector CurPosition = (FVector)ApplyLOD.StaticVertexBuffers.PositionVertexBuffer.VertexPosition(VertexIndex);
1398           Объявляет — FPackedNormal VertexTangentZ;
1399           Записывает в VertexTangentZ значение BaseLOD.StaticVertexBuffers.StaticMeshVertexBuffer.VertexTangentZ(VertexIndex)
1401           Объявляет — FVector CurNormal = VertexTangentZ.ToFVector();
1404           Вызывает VertPosOctree.FindNearbyElements(CurPosition, [&PointsToConsider](const FPaintedMeshVertex& Vertex) { // Add all of the elements in the current node to the list of points to consider for closest point calculations PointsToConsider.Add(Vertex); })
1411           Если (PointsToConsider.Num() > 0)
1413             Объявляет — int32 BestVertexIndex = 0;
1414             Объявляет — FVector BestVertexNormal = PointsToConsider[BestVertexIndex].Normal.ToFVector();
1416             Объявляет — float BestDistanceSquared = (PointsToConsider[BestVertexIndex].Position - CurPosition).SizeSquared();
1417             Объявляет — float BestNormalDot = BestVertexNormal | CurNormal;
1419             Цикл — for (int32 ConsiderationIndex = 1; ConsiderationIndex < PointsToConsider.Num(); ++ConsiderationIndex)
1421               Объявляет — FPaintedMeshVertex& CheckVertex = PointsToConsider[ConsiderationIndex];
1422               Объявляет — FVector VertexNormal = CheckVertex.Normal.ToFVector();
1424               Объявляет — const float DistSqrd = (CheckVertex.Position - CurPosition).SizeSquared();
1425               Объявляет — const float NormalDot = VertexNormal | CurNormal;
1426               Если (DistSqrd < BestDistanceSquared - DistanceOverNormalThreshold)
1428                 Записывает в BestVertexIndex значение ConsiderationIndex
1430                 Записывает в BestDistanceSquared значение DistSqrd
1431                 Записывает в BestNormalDot значение NormalDot
1433               Иначе
1433                 Если (DistSqrd < BestDistanceSquared + DistanceOverNormalThreshold && NormalDot > BestNormalDot)
1435                   Записывает в BestVertexIndex значение ConsiderationIndex
1436                   Записывает в BestDistanceSquared значение DistSqrd
1437                   Записывает в BestNormalDot значение NormalDot
1441             Записывает в ApplyLOD.StaticVertexBuffers.ColorVertexBuffer.VertexColor(VertexIndex) значение PointsToConsider[BestVertexIndex].Color
1443             Объявляет — int32 SectionIndex = INDEX_NONE;
1444             Объявляет — int32 SectionVertexIndex = INDEX_NONE;
1445             Вызывает SrcLOD.GetSectionFromVertexIndex(VertexIndex, SectionIndex, SectionVertexIndex)
1446             Записывает в SrcLOD.Sections[SectionIndex].SoftVertices[SectionVertexIndex].Color значение PointsToConsider[BestVertexIndex].Color
1449         Вызывает PropagateVertexPaintToSkeletalMesh(Mesh, LODIndex)
1452       Вызывает GeometryInfo.PostEdit()
```

<a id="sym-475483"></a>

## UMeshPaintingSubsystem::ApplyVertexColorsToAllLODs::__anon5257d3030402

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1405 · function

```
UMeshPaintingSubsystem::ApplyVertexColorsToAllLODs::__anon5257d3030402(const FPaintedMeshVertex& Vertex)
```

Лямбда AST · строки 1405–1408

```
1404 Захват лямбды — [&PointsToConsider]
1407 Вызывает PointsToConsider.Add(Vertex)
```

<a id="sym-475484"></a>

## UMeshPaintingSubsystem::GetAdapterForComponent

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1458 · function

```
TSharedPtr<IMeshPaintComponentAdapter> UMeshPaintingSubsystem::GetAdapterForComponent(const UMeshComponent * InComponent) const
```

AST · строки 1458–1461

```
1460 Возвращает InComponent ? ComponentToAdapterMap.FindRef(InComponent->GetPathName()) : TSharedPtr<IMeshPaintComponentAdapter>{}
```

<a id="sym-475485"></a>

## UMeshPaintingSubsystem::AddToComponentToAdapterMap

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1463 · function

```
void UMeshPaintingSubsystem::AddToComponentToAdapterMap(const UMeshComponent * InComponent,const TSharedPtr<IMeshPaintComponentAdapter> InAdapter)
```

AST · строки 1463–1471

```
1465 Если (!InAdapter || !InComponent)
1467   Завершает вызов без значения
1470 Вызывает ComponentToAdapterMap.Add(InComponent->GetPathName(), InAdapter)
```

<a id="sym-475486"></a>

## UMeshPaintingSubsystem::GetSelectedMeshComponents

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1473 · function

```
TArray<UMeshComponent * > UMeshPaintingSubsystem::GetSelectedMeshComponents() const
```

AST · строки 1473–1487

```
1475 Объявляет — TArray<UMeshComponent*> Result;
1476 Вызывает Result.Reserve(SelectedMeshComponents.Num())
1478 Перебор — for (TWeakObjectPtr<UMeshComponent> SelectedMeshComponent : SelectedMeshComponents)
1480   Если (SelectedMeshComponent.IsValid())
1482     Вызывает Result.Add(SelectedMeshComponent.Get())
1486 Возвращает Result
```

<a id="sym-475487"></a>

## UMeshPaintingSubsystem::ClearSelectedMeshComponents

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1489 · function

```
void UMeshPaintingSubsystem::ClearSelectedMeshComponents()
```

Передаёт управление SelectedMeshComponents.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1489–1492

```
1491 Вызывает SelectedMeshComponents.Empty()
```

<a id="sym-475488"></a>

## UMeshPaintingSubsystem::AddSelectedMeshComponents

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1495 · function

```
void UMeshPaintingSubsystem::AddSelectedMeshComponents(const TArray<UMeshComponent * > & InComponents)
```

AST · строки 1495–1499

```
1497 Вызывает SelectedMeshComponents.Reserve(SelectedMeshComponents.Num() + InComponents.Num())
1498 Вызывает Algo::Copy(InComponents, SelectedMeshComponents)
```

<a id="sym-475489"></a>

## UMeshPaintingSubsystem::GetPaintableMeshComponents

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1502 · function

```
TArray<UMeshComponent * > UMeshPaintingSubsystem::GetPaintableMeshComponents() const
```

AST · строки 1502–1516

```
1504 Объявляет — TArray<UMeshComponent*> Result;
1505 Вызывает Result.Reserve(PaintableComponents.Num())
1507 Перебор — for (TWeakObjectPtr<UMeshComponent> PaintableComponent : PaintableComponents)
1509   Если (PaintableComponent.IsValid())
1511     Вызывает Result.Add(PaintableComponent.Get())
1515 Возвращает Result
```

<a id="sym-475490"></a>

## UMeshPaintingSubsystem::AddPaintableMeshComponent

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1518 · function

```
void UMeshPaintingSubsystem::AddPaintableMeshComponent(UMeshComponent * InComponent)
```

Передаёт управление PaintableComponents.Add с аргументами InComponent. Сам вызов записан как отдельная инструкция.

AST · строки 1518–1521

```
1520 Вызывает PaintableComponents.Add(InComponent)
```

<a id="sym-475491"></a>

## UMeshPaintingSubsystem::ClearPaintableMeshComponents

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1523 · function

```
void UMeshPaintingSubsystem::ClearPaintableMeshComponents()
```

Передаёт управление PaintableComponents.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1523–1526

```
1525 Вызывает PaintableComponents.Empty()
```

<a id="sym-475492"></a>

## UMeshPaintingSubsystem::ResetState

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1528 · function

```
void UMeshPaintingSubsystem::ResetState()
```

AST · строки 1528–1532

```
1530 Вызывает PaintableComponents.Empty()
1531 Вызывает SelectedMeshComponents.Empty()
```

<a id="sym-475493"></a>

## UMeshPaintingSubsystem::Refresh

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1534 · function

```
void UMeshPaintingSubsystem::Refresh()
```

AST · строки 1534–1541

```
1537 Вызывает PaintableComponents.Empty()
1538 Вызывает CleanUp()
1540 Записывает в bNeedsRecache значение true
```

<a id="sym-475494"></a>

## UMeshPaintingSubsystem::CleanUp

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1543 · function

```
void UMeshPaintingSubsystem::CleanUp()
```

AST · строки 1543–1553

```
1545 Записывает в LastPaintedComponent значение nullptr
1547 Перебор — for (auto& MeshAdapterPair : ComponentToAdapterMap)
1549   Вызывает MeshAdapterPair.Value->OnRemoved()
1551 Вызывает ComponentToAdapterMap.Empty()
1552 Вызывает FMeshPaintComponentAdapterFactory::CleanupGlobals()
```

<a id="sym-475495"></a>

## UMeshPaintingSubsystem::FindHitResult

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1555 · function

```
bool UMeshPaintingSubsystem::FindHitResult(const FRay Ray,FHitResult & BestTraceResult)
```

AST · строки 1555–1587

```
1557 Объявляет — const FVector& Origin = Ray.Origin;
1558 Объявляет — const FVector& Direction = Ray.Direction;
1559 Записывает в BestTraceResult.Distance значение FLT_MAX
1562 Объявляет — const FVector TraceStart(Origin);
1563 Объявляет — const FVector TraceEnd(Origin + Direction * HALF_WORLD_MAX);
1565 Перебор — for (UMeshComponent* MeshComponent : GetPaintableMeshComponents())
1567   Объявляет — TSharedPtr<IMeshPaintComponentAdapter> MeshAdapter = GetAdapterForComponent(MeshComponent);
1568   Если (!MeshAdapter.IsValid())
1570     Переходит к следующей итерации — continue;
1574   Объявляет — FHitResult TraceHitResult(1.0f);
1576   Если (MeshAdapter->LineTraceComponent(TraceHitResult, TraceStart, TraceEnd, FCollisionQueryParams(SCENE_QUERY_STAT(Paint), true)))
1579     Если ((BestTraceResult.GetComponent() == nullptr) || (TraceHitResult.Distance < BestTraceResult.Distance))
1581       Записывает в BestTraceResult значение TraceHitResult
1586 Возвращает BestTraceResult.Distance != FLT_MAX
```

<a id="sym-475496"></a>

## UMeshPaintingSubsystem::UpdatePaintSupportState

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1589 · function

```
void UMeshPaintingSubsystem::UpdatePaintSupportState()
```

AST · строки 1589–1662

```
1591 Записывает в bSelectionSupportsVertexPaint значение false
1592 Записывает в bSelectionSupportsTextureColorPaint значение false
1593 Записывает в bSelectionSupportsTextureAssetPaint значение false
1595 Объявляет — TArray<FPaintableTexture> CommonPaintableTextures;
1596 Объявляет — bool bCommonPaintableTexturesInitialized = false;
1598 Перебор — for (TWeakObjectPtr<UMeshComponent> MeshComponentWeak : SelectedMeshComponents)
1600   Если (UMeshComponent* MeshComponent = MeshComponentWeak.Get())
1602     Объявляет — TSharedPtr<IMeshPaintComponentAdapter> MeshAdapter = GetAdapterForComponent(MeshComponent);
1603     Если (!MeshAdapter.IsValid() || !MeshAdapter->IsValid())
1605       Записывает в MeshAdapter значение FMeshPaintComponentAdapterFactory::CreateAdapterForMesh(MeshComponent, 0)
1606       Если (MeshAdapter)
1608         Вызывает AddToComponentToAdapterMap(MeshComponent, MeshAdapter)
1612     Если (MeshAdapter)
1614       Обновляет bSelectionSupportsVertexPaint операцией |= с MeshAdapter->SupportsVertexPaint()
1616       Объявляет — const bool bSupportsTextureColorPaint = MeshAdapter->SupportsTextureColorPaint();
1617       Объявляет — const bool bSupportsTextureAssetPaint = MeshAdapter->SupportsTexturePaint();
1619       Если (bSupportsTextureColorPaint || bSupportsTextureAssetPaint)
1622         Объявляет — int32 DummyDefaultIndex = INDEX_NONE;
1623         Объявляет — TArray<FPaintableTexture> PaintableTextures;
1624         Вызывает UTexturePaintToolset::RetrieveTexturesForComponent(MeshComponent, MeshAdapter.Get(), DummyDefaultIndex, PaintableTextures)
1626         Перебор — for (FPaintableTexture const& PaintableTexture : PaintableTextures)
1629           Обновляет bSelectionSupportsTextureColorPaint операцией |= с bSupportsTextureColorPaint && PaintableTexture.bIsMeshTexture
1630           Обновляет bSelectionSupportsTextureAssetPaint операцией |= с bSupportsTextureAssetPaint && !PaintableTexture.bIsMeshTexture
1633         Если (bSupportsTextureAssetPaint)
1636           Если (!bCommonPaintableTexturesInitialized)
1638             Записывает в CommonPaintableTextures значение MoveTemp(PaintableTextures)
1639             Записывает в bCommonPaintableTexturesInitialized значение true
1641           Иначе
1643             Объявляет — TArray<FPaintableTexture> NewCommonPaintableTextures;
1644             Перебор — for (FPaintableTexture const& PaintableTexture : PaintableTextures)
1646               Если (CommonPaintableTextures.Contains(PaintableTexture))
1648                 Вызывает NewCommonPaintableTextures.Add(PaintableTexture)
1651             Записывает в CommonPaintableTextures значение MoveTemp(NewCommonPaintableTextures)
1660 Вызывает CommonPaintableTextures.RemoveAll([](FPaintableTexture const& PaintableTexture) { return PaintableTexture.bIsMeshTexture; })
1661 Обновляет bSelectionSupportsTextureAssetPaint операцией &= с CommonPaintableTextures.Num() > 0
```

<a id="sym-475497"></a>

## UMeshPaintingSubsystem::UpdatePaintSupportState::__anon5257d3030502

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1660 · function

```
UMeshPaintingSubsystem::UpdatePaintSupportState::__anon5257d3030502(FPaintableTexture const& PaintableTexture)
```

Лямбда AST · строки 1660–1660

```
1660 Захват лямбды — []
1660 Возвращает PaintableTexture.bIsMeshTexture
```

<a id="sym-475498"></a>

## UMeshPaintingSubsystem::GetCopiedColorsByComponent

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1664 · function

```
TArray<FPerComponentVertexColorData> UMeshPaintingSubsystem::GetCopiedColorsByComponent() const
```

AST · строки 1664–1667

```
1666 Возвращает CopiedColorsByComponent
```

<a id="sym-475499"></a>

## UMeshPaintingSubsystem::SetCopiedColorsByComponent

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1669 · function

```
void UMeshPaintingSubsystem::SetCopiedColorsByComponent(TArray<FPerComponentVertexColorData> & InCopiedColors)
```

Выполняет присваивание CopiedColorsByComponent из InCopiedColors. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1669–1672

```
1671 Записывает в CopiedColorsByComponent значение InCopiedColors
```

<a id="sym-475500"></a>

## UMeshPaintingSubsystem::GetCopiedTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1674 · function

```
FImage const & UMeshPaintingSubsystem::GetCopiedTexture() const
```

Границы Ctags · строки 1674–1677

```
1676 Возвращает CopiedTextureData
```

<a id="sym-475501"></a>

## UMeshPaintingSubsystem::SetCopiedTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1679 · function

```
void UMeshPaintingSubsystem::SetCopiedTexture(UTexture * InTexture)
```

AST · строки 1679–1685

```
1681 Если (InTexture != nullptr)
1683   Вызывает InTexture->Source.GetMipImage(CopiedTextureData, 0)
```

<a id="sym-475502"></a>

## UMeshPaintingSubsystem::CacheSelectionData

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1687 · function

```
void UMeshPaintingSubsystem::CacheSelectionData(const int32 PaintLODIndex,const int32 UVChannel)
```

AST · строки 1687–1710

```
1689 Записывает в bSelectionContainsPerLODColors значение false
1690 Перебор — for (UMeshComponent* MeshComponent : GetSelectedMeshComponents())
1694   Если (!MeshComponent->HasAnyFlags(RF_Transient))
1696     Объявляет — TSharedPtr<IMeshPaintComponentAdapter> MeshAdapter = FMeshPaintComponentAdapterFactory::CreateAdapterForMesh(MeshComponent, PaintLODIndex);
1697     Если (MeshComponent->IsVisible() && MeshAdapter.IsValid() && MeshAdapter->IsValid())
1699       Объявляет — TUniquePtr< FComponentReregisterContext > ComponentReregisterContext;
1700       Вызывает AddPaintableMeshComponent(MeshComponent)
1701       Вызывает AddToComponentToAdapterMap(MeshComponent, MeshAdapter)
1702       Вызывает MeshAdapter->OnAdded()
1703       Вызывает GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->ForceRenderMeshLOD(MeshComponent, PaintLODIndex)
1704       Вызывает ComponentReregisterContext.Reset(new FComponentReregisterContext(MeshComponent))
1705       Обновляет bSelectionContainsPerLODColors операцией |= с GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->DoesMeshComponentContainPerLODColors(MeshComponent)
1709 Записывает в bNeedsRecache значение false
```

<a id="sym-475503"></a>

## UMeshPaintingSubsystem::GetMinMaxUVChannelsToPaint

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1712 · function

```
FIntPoint UMeshPaintingSubsystem::GetMinMaxUVChannelsToPaint() const
```

AST · строки 1712–1730

```
1715 Объявляет — int32 MinNumUVs = INDEX_NONE;
1716 Объявляет — int32 MaxNumUVs = INDEX_NONE;
1717 Перебор — for (TWeakObjectPtr<UMeshComponent> PaintableComponent : PaintableComponents)
1719   Если (UMeshComponent* MeshComponent = PaintableComponent.Get())
1721     Объявляет — const int32 NumUVs = GetNumberOfUVs(MeshComponent, 0);
1722     Записывает в MinNumUVs значение MinNumUVs == INDEX_NONE ? NumUVs : FMath::Min(MinNumUVs, NumUVs)
1723     Записывает в MaxNumUVs значение MaxNumUVs == INDEX_NONE ? NumUVs : FMath::Max(MaxNumUVs, NumUVs)
1727 Записывает в MinNumUVs значение MinNumUVs == INDEX_NONE ? 0 : MinNumUVs
1728 Записывает в MaxNumUVs значение MaxNumUVs == INDEX_NONE ? 0 : MaxNumUVs
1729 Возвращает FIntPoint(MinNumUVs, MaxNumUVs)
```

<a id="sym-475504"></a>

## FMeshPaintToolSettingHelpers::GetCacheIdentifier

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1732 · function

```
TCHAR const * FMeshPaintToolSettingHelpers::GetCacheIdentifier()
```

Возвращает результат TEXT с аргументами "MeshPaint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1732–1735

```
1734 Возвращает TEXT("MeshPaint")
```

<a id="sym-475505"></a>

## FMeshPaintToolSettingHelpers::SavePropertiesForClassHeirachy

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1737 · function

```
void FMeshPaintToolSettingHelpers::SavePropertiesForClassHeirachy(UInteractiveTool * InTool,UInteractiveToolPropertySet * InProperties)
```

AST · строки 1737–1761

```
1743 Объявляет — const FString CacheIdentifier(GetCacheIdentifier());
1744 Вызывает InProperties->SaveProperties(InTool, CacheIdentifier)
1746 Объявляет — UEngine::FCopyPropertiesForUnrelatedObjectsParams Params;
1747 Записывает в Params.bOnlyHandleDirectSubObjects значение true
1749 Объявляет — UClass* Class = InProperties->GetClass();
1750 Если (Class != UInteractiveToolPropertySet::StaticClass())
1752   Записывает в Class значение Class->GetSuperClass()
1753   Цикл с условием — while (Class != UInteractiveToolPropertySet::StaticClass())
1755     Объявляет — UInteractiveToolPropertySet* Properties = NewObject<UInteractiveToolPropertySet>(GetTransientPackage(), Class);
1756     Вызывает UEngine::CopyPropertiesForUnrelatedObjects(InProperties, Properties, Params)
1757     Вызывает Properties->SaveProperties(InTool, CacheIdentifier)
1758     Записывает в Class значение Class->GetSuperClass()
```

<a id="sym-475506"></a>

## FMeshPaintToolSettingHelpers::RestorePropertiesForClassHeirachy

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintHelpers.cpp, строка 1763 · function

```
void FMeshPaintToolSettingHelpers::RestorePropertiesForClassHeirachy(UInteractiveTool * InTool,UInteractiveToolPropertySet * InProperties)
```

AST · строки 1763–1784

```
1766 Объявляет — const FString CacheIdentifier(GetCacheIdentifier());
1767 Вызывает InProperties->RestoreProperties(InTool, CacheIdentifier)
1769 Объявляет — UEngine::FCopyPropertiesForUnrelatedObjectsParams Params;
1770 Записывает в Params.bOnlyHandleDirectSubObjects значение true
1772 Объявляет — UClass* Class = InProperties->GetClass();
1773 Если (Class != UInteractiveToolPropertySet::StaticClass())
1775   Записывает в Class значение Class->GetSuperClass()
1776   Цикл с условием — while (Class != UInteractiveToolPropertySet::StaticClass())
1778     Объявляет — UInteractiveToolPropertySet* Properties = NewObject<UInteractiveToolPropertySet>(GetTransientPackage(), Class);
1779     Вызывает Properties->RestoreProperties(InTool, CacheIdentifier)
1780     Вызывает UEngine::CopyPropertiesForUnrelatedObjects(Properties, InProperties, Params)
1781     Записывает в Class значение Class->GetSuperClass()
```

<a id="sym-475507"></a>

## UMeshPaintSelectionMechanic::IsHitByClick

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintInteractions.cpp, строка 23 · function

```
FInputRayHit UMeshPaintSelectionMechanic::IsHitByClick(const FInputDeviceRay & ClickPos,bool bIsFallbackClick)
```

AST · строки 23–45

```
25 Объявляет — IMeshPaintSelectionInterface* Interface = Cast<IMeshPaintSelectionInterface>(GetParentTool());
26 Если (!bAddToSelectionSet || !Interface->AllowsMultiselect())
28   Вызывает CachedClickedComponents.Empty()
29   Вызывает CachedClickedActors.Empty()
33 Если (bIsFallbackClick)
35   Если (Interface->AllowsMultiselect() && bAddToSelectionSet)
37     Возвращает FindClickedComponentsAndCacheAdapters(ClickPos) ? FInputRayHit(0.0f) : FInputRayHit()
39   Иначе
41     Возвращает FInputRayHit()
44 Возвращает FindClickedComponentsAndCacheAdapters(ClickPos) ? FInputRayHit(0.0f) : FInputRayHit()
```

<a id="sym-475508"></a>

## UMeshPaintSelectionMechanic::OnClicked

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintInteractions.cpp, строка 47 · function

```
void UMeshPaintSelectionMechanic::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 47–77

```
49 Если (UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>())
51   Перебор — for (UMeshComponent* MeshComponent : CachedClickedComponents)
53     Объявляет — TSharedPtr<IMeshPaintComponentAdapter> MeshAdapter;
54     Если (MeshComponent)
56       Записывает в MeshAdapter значение MeshPaintingSubsystem->GetAdapterForComponent(MeshComponent)
58     Объявляет — IMeshPaintSelectionInterface* Interface = Cast<IMeshPaintSelectionInterface>(GetParentTool());
59     Если (MeshComponent && MeshComponent->IsVisible() && MeshAdapter.IsValid() && MeshAdapter->IsValid() && Interface->IsMeshAdapterSupported(MeshAdapter))
61       Вызывает MeshPaintingSubsystem->AddPaintableMeshComponent(MeshComponent)
62       Вызывает MeshAdapter->OnAdded()
65     Вызывает GetParentTool()->GetToolManager()->BeginUndoTransaction(LOCTEXT("MeshSelection", "Select Mesh"))
68     Объявляет — FSelectedObjectsChangeList NewSelection;
70     Объявляет — const bool bShouldAddToSelection = bAddToSelectionSet && Interface->AllowsMultiselect();
71     Записывает в NewSelection.ModificationType значение bShouldAddToSelection ? ESelectedObjectsModificationType::Add : ESelectedObjectsModificationType::Replace
72     Вызывает NewSelection.Actors.Append(CachedClickedActors)
73     Вызывает GetParentTool()->GetToolManager()->RequestSelectionChange(NewSelection)
74     Вызывает GetParentTool()->GetToolManager()->EndUndoTransaction()
```

<a id="sym-475509"></a>

## UMeshPaintSelectionMechanic::FindClickedComponentsAndCacheAdapters

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintInteractions.cpp, строка 79 · function

```
bool UMeshPaintSelectionMechanic::FindClickedComponentsAndCacheAdapters(const FInputDeviceRay & ClickPos)
```

AST · строки 79–128

```
81 Объявляет — bool bFoundValidComponents = false;
82 Ветка препроцессора — #if WITH_EDITOR
83   Объявляет — UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>();
84   Если (!MeshPaintingSubsystem)
86     Возвращает bFoundValidComponents
89   Объявляет — FViewport* FocusedViewport = GetParentTool()->GetToolManager()->GetContextQueriesAPI()->GetFocusedViewport();
90   Если (FocusedViewport)
92     Если (HHitProxy* HitProxy = FocusedViewport->GetHitProxy(ClickPos.ScreenPosition.X, ClickPos.ScreenPosition.Y))
94       Если (TTypedElement<ITypedElementObjectInterface> ObjectInterface = UTypedElementRegistry::GetInstance()->GetElement<ITypedElementObjectInterface>(HitProxy->GetElementHandle()))
96         Если (UActorComponent* ObjectInterfaceActorComponent = ObjectInterface.GetObjectAs<UActorComponent>())
98           Если (AActor* Actor = ObjectInterfaceActorComponent->GetOwner())
100             Объявляет — TArray<UActorComponent*> CandidateComponents = Actor->K2_GetComponentsByClass(UMeshComponent::StaticClass());
101             Перебор — for (UActorComponent* CandidateComponent : CandidateComponents)
103               Объявляет — UMeshComponent* MeshComponent = Cast<UMeshComponent>(CandidateComponent);
104               Объявляет — TSharedPtr<IMeshPaintComponentAdapter> MeshAdapter = MeshPaintingSubsystem->GetAdapterForComponent(MeshComponent);
105               Если (!MeshAdapter.IsValid() || !MeshAdapter->IsValid())
107                 Записывает в MeshAdapter значение FMeshPaintComponentAdapterFactory::CreateAdapterForMesh(MeshComponent, 0)
108                 Если (MeshAdapter)
110                   Вызывает MeshPaintingSubsystem->AddToComponentToAdapterMap(MeshComponent, MeshAdapter)
113               Объявляет — IMeshPaintSelectionInterface* Interface = Cast<IMeshPaintSelectionInterface>(GetParentTool());
114               Если (MeshAdapter.IsValid() && Interface->IsMeshAdapterSupported(MeshAdapter))
116                 Вызывает CachedClickedComponents.AddUnique(MeshComponent)
117                 Вызывает CachedClickedActors.AddUnique(Cast<AActor>(MeshComponent->GetOuter()))
118                 Записывает в bFoundValidComponents значение true
127 Возвращает bFoundValidComponents
```

<a id="sym-475510"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMeshPaintSkeletalMeshAdapter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-475511"></a>

## PropagateVertexPaintToSkeletalMesh

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 23 · function

```
void PropagateVertexPaintToSkeletalMesh(USkeletalMesh * SkeletalMesh,int32 LODIndex)
```

AST · строки 23–107

```
25 Операция — struct FMatchFaceData { int32 SoftVertexIndexes[3]; }
30 Если (!SkeletalMesh || !SkeletalMesh->HasMeshDescription(LODIndex))
33   Завершает вызов без значения
36 Объявляет — auto GetMatchKey = [](const FVector3f& PositionA, const FVector3f& PositionB, const FVector3f& PositionC)->FSHAHash { FSHA1 SHA; FSHAHash SHAHash; SHA.Update(reinterpret_cast<const uint8*>(&PositionA), sizeof(FVector3f)); SHA.Update(reinterpret_cast<const uint8*>(&PositionB), sizeof(FVector3f)); SHA.Update(reinterpret_cast<const uint8*>(&PositionC), sizeof(FVector3f)); SHA.Final(); SHA.GetHash(&SHAHash.Hash[0]); return SHAHash; };
50 Объявляет — FSkeletalMeshLODModel& LODModel = SkeletalMesh->GetImportedModel()->LODModels[LODIndex];
51 Объявляет — const TArray<uint32>& SrcIndexBuffer = LODModel.IndexBuffer;
53 Объявляет — TArray<FSoftSkinVertex> SrcVertices;
54 Вызывает LODModel.GetVertices(SrcVertices)
56 Объявляет — FMeshDescription* MeshDescription = SkeletalMesh->GetMeshDescription(LODIndex);
58 Объявляет — TMap<FSHAHash, FMatchFaceData> MatchTriangles;
59 Вызывает MatchTriangles.Reserve(MeshDescription->Triangles().Num())
61 Цикл — for (int32 IndexBufferIndex = 0, SrcIndexBufferNum = SrcIndexBuffer.Num(); IndexBufferIndex < SrcIndexBufferNum; IndexBufferIndex += 3)
63   Объявляет — const FVector3f& PositionA = SrcVertices[SrcIndexBuffer[IndexBufferIndex]].Position;
64   Объявляет — const FVector3f& PositionB = SrcVertices[SrcIndexBuffer[IndexBufferIndex + 1]].Position;
65   Объявляет — const FVector3f& PositionC = SrcVertices[SrcIndexBuffer[IndexBufferIndex + 2]].Position;
67   Объявляет — FSHAHash Key = GetMatchKey(PositionA, PositionB, PositionC);
68   Объявляет — FMatchFaceData MatchFaceData;
69   Записывает в MatchFaceData.SoftVertexIndexes[0] значение SrcIndexBuffer[IndexBufferIndex]
70   Записывает в MatchFaceData.SoftVertexIndexes[1] значение SrcIndexBuffer[IndexBufferIndex + 1]
71   Записывает в MatchFaceData.SoftVertexIndexes[2] значение SrcIndexBuffer[IndexBufferIndex + 2]
72   Вызывает MatchTriangles.Add(Key, MatchFaceData)
75 Объявляет — FStaticMeshAttributes MeshAttributes(*MeshDescription);
76 Объявляет — TVertexInstanceAttributesRef<FVector4f> ColorAttribute = MeshAttributes.GetVertexInstanceColors();
78 Объявляет — bool bAllVertexFound = true;
79 Перебор — for (const FTriangleID TriangleID: MeshDescription->Triangles().GetElementIDs())
81   Объявляет — TArrayView<const FVertexID> TriangleVertexIDs = MeshDescription->GetTriangleVertices(TriangleID);
83   Объявляет — FVector3f PositionA = MeshDescription->GetVertexPosition(TriangleVertexIDs[0]);
84   Объявляет — FVector3f PositionB = MeshDescription->GetVertexPosition(TriangleVertexIDs[1]);
85   Объявляет — FVector3f PositionC = MeshDescription->GetVertexPosition(TriangleVertexIDs[2]);
87   Объявляет — const FSHAHash Key = GetMatchKey(PositionA, PositionB, PositionC);
88   Если (const FMatchFaceData* MatchFaceData = MatchTriangles.Find(Key))
90     Объявляет — TArrayView<const FVertexInstanceID> TriangleVertexIndexIDs = MeshDescription->GetTriangleVertexInstances(TriangleID);
92     Цикл — for (int32 Index = 0; Index < 3; Index++)
94       Объявляет — FLinearColor Color(SrcVertices[MatchFaceData->SoftVertexIndexes[Index]].Color.ReinterpretAsLinear());
95       Вызывает ColorAttribute.Set(TriangleVertexIndexIDs[Index], Color)
98   Иначе
98     Если (bAllVertexFound)
100       Записывает в bAllVertexFound значение false
101       Объявляет — FString SkeletalMeshName(SkeletalMesh->GetName());
102       Вызывает UE_LOGF(LogMeshPaintSkeletalMeshAdapter, Warning, "Some vertex color data could not be applied to the %ls SkeletalMesh asset.", *SkeletalMeshName)
106 Вызывает SkeletalMesh->CommitMeshDescription(LODIndex)
```

<a id="sym-475512"></a>

## PropagateVertexPaintToSkeletalMesh::__anon32bd2eb30102

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 37 · function

```
FSHAHash PropagateVertexPaintToSkeletalMesh::__anon32bd2eb30102(const FVector3f& PositionA, const FVector3f& PositionB, const FVector3f& PositionC)
```

Лямбда AST · строки 37–48

```
36 Захват лямбды — []
38 Объявляет — FSHA1 SHA;
39 Объявляет — FSHAHash SHAHash;
41 Вызывает SHA.Update(reinterpret_cast<const uint8*>(&PositionA), sizeof(FVector3f))
42 Вызывает SHA.Update(reinterpret_cast<const uint8*>(&PositionB), sizeof(FVector3f))
43 Вызывает SHA.Update(reinterpret_cast<const uint8*>(&PositionC), sizeof(FVector3f))
44 Вызывает SHA.Final()
45 Вызывает SHA.GetHash(&SHAHash.Hash[0])
47 Возвращает SHAHash
```

<a id="sym-475513"></a>

## FMeshPaintSkeletalMeshComponentAdapter::Construct

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 110 · function

```
bool FMeshPaintSkeletalMeshComponentAdapter::Construct(UMeshComponent * InComponent,int32 InMeshLODIndex)
```

AST · строки 110–127

```
112 Записывает в SkeletalMeshComponent значение Cast<USkeletalMeshComponent>(InComponent)
113 Если (SkeletalMeshComponent.IsValid())
115   Записывает в SkeletalMeshChangedHandle значение SkeletalMeshComponent->RegisterOnSkeletalMeshPropertyChanged(USkeletalMeshComponent::FOnSkeletalMeshPropertyChanged::CreateSP(this, &FMeshPaintSkeletalMeshComponentAdapter::OnSkeletalMeshChanged))
117   Если (SkeletalMeshComponent->GetSkeletalMeshAsset() != nullptr)
119     Записывает в ReferencedSkeletalMesh значение SkeletalMeshComponent->GetSkeletalMeshAsset()
120     Записывает в MeshLODIndex значение InMeshLODIndex
121     Объявляет — const bool bSuccess = Initialize();
122     Возвращает bSuccess
126 Возвращает false
```

<a id="sym-475514"></a>

## FMeshPaintSkeletalMeshComponentAdapter::~FMeshPaintSkeletalMeshComponentAdapter

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 129 · function

```
FMeshPaintSkeletalMeshComponentAdapter::~FMeshPaintSkeletalMeshComponentAdapter()
```

AST · строки 129–139

```
131 Если (SkeletalMeshComponent.IsValid())
133   Вызывает SkeletalMeshComponent->UnregisterOnSkeletalMeshPropertyChanged(SkeletalMeshChangedHandle)
135 Если (ReferencedSkeletalMesh != nullptr)
137   Вызывает ReferencedSkeletalMesh->OnPostMeshCached().RemoveAll(this)
```

<a id="sym-475515"></a>

## FMeshPaintSkeletalMeshComponentAdapter::OnSkeletalMeshChanged

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 141 · function

```
void FMeshPaintSkeletalMeshComponentAdapter::OnSkeletalMeshChanged()
```

AST · строки 141–153

```
143 Вызывает OnRemoved()
144 Если (SkeletalMeshComponent.IsValid())
146   Записывает в ReferencedSkeletalMesh значение SkeletalMeshComponent->GetSkeletalMeshAsset()
147   Если (SkeletalMeshComponent->GetSkeletalMeshAsset() != nullptr)
149     Вызывает Initialize()
150     Вызывает OnAdded()
```

<a id="sym-475516"></a>

## FMeshPaintSkeletalMeshComponentAdapter::OnPostMeshCached

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 155 · function

```
void FMeshPaintSkeletalMeshComponentAdapter::OnPostMeshCached(USkeletalMesh * SkeletalMesh)
```

AST · строки 155–161

```
157 Если (ReferencedSkeletalMesh == SkeletalMesh)
159   Вызывает OnSkeletalMeshChanged()
```

<a id="sym-475517"></a>

## FMeshPaintSkeletalMeshComponentAdapter::Initialize

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 163 · function

```
bool FMeshPaintSkeletalMeshComponentAdapter::Initialize()
```

AST · строки 163–184

```
165 Объявляет — bool bInitializationResult = false;
167 Если (SkeletalMeshComponent.IsValid())
169   Вызывает check(ReferencedSkeletalMesh == SkeletalMeshComponent->GetSkeletalMeshAsset())
171   Записывает в MeshResource значение ReferencedSkeletalMesh->GetResourceForRendering()
172   Если (MeshResource != nullptr)
174     Записывает в LODData значение &MeshResource->LODRenderData[MeshLODIndex]
175     Вызывает checkf(ReferencedSkeletalMesh->GetImportedModel()->LODModels.IsValidIndex(MeshLODIndex), TEXT("Invalid Imported Model index for vertex painting"))
176     Записывает в LODModel значение &ReferencedSkeletalMesh->GetImportedModel()->LODModels[MeshLODIndex]
178     Записывает в bInitializationResult значение FBaseMeshPaintComponentAdapter::Initialize()
183 Возвращает bInitializationResult
```

<a id="sym-475518"></a>

## FMeshPaintSkeletalMeshComponentAdapter::InitializeVertexData

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 186 · function

```
bool FMeshPaintSkeletalMeshComponentAdapter::InitializeVertexData()
```

AST · строки 186–202

```
189 Объявляет — const int32 NumVertices = LODData->GetNumVertices();
190 Вызывает MeshVertices.Reset()
191 Вызывает MeshVertices.AddDefaulted(NumVertices)
192 Цикл — for (int32 Index = 0; Index < NumVertices; Index++)
194   Объявляет — const FVector& Position = (FVector)LODData->StaticVertexBuffers.PositionVertexBuffer.VertexPosition(Index);
195   Записывает в MeshVertices[Index] значение Position
198 Вызывает MeshIndices.Reserve(LODData->MultiSizeIndexContainer.GetIndexBuffer()->Num())
199 Вызывает LODData->MultiSizeIndexContainer.GetIndexBuffer(MeshIndices)
201 Возвращает (MeshVertices.Num() >= 0 && MeshIndices.Num() > 0)
```

<a id="sym-475519"></a>

## FMeshPaintSkeletalMeshComponentAdapter::InitializeAdapterGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 204 · function

```
void FMeshPaintSkeletalMeshComponentAdapter::InitializeAdapterGlobals()
```

AST · строки 204–211

```
206 Объявляет — static bool bInitialized = false;
207 Если (!bInitialized)
209   Записывает в bInitialized значение true
```

<a id="sym-475520"></a>

## FMeshPaintSkeletalMeshComponentAdapter::AddReferencedObjectsGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 213 · function

```
void FMeshPaintSkeletalMeshComponentAdapter::AddReferencedObjectsGlobals(FReferenceCollector & Collector)
```

AST · строки 213–215

```
214 Пустое тело функции.
```

<a id="sym-475521"></a>

## FMeshPaintSkeletalMeshComponentAdapter::AddReferencedObjects

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 217 · function

```
void FMeshPaintSkeletalMeshComponentAdapter::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами ReferencedSkeletalMesh. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает Collector.AddReferencedObject(ReferencedSkeletalMesh)
```

<a id="sym-475522"></a>

## FMeshPaintSkeletalMeshComponentAdapter::CleanupGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 222 · function

```
void FMeshPaintSkeletalMeshComponentAdapter::CleanupGlobals()
```

AST · строки 222–224

```
223 Пустое тело функции.
```

<a id="sym-475523"></a>

## FMeshPaintSkeletalMeshComponentAdapter::OnAdded

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 226 · function

```
void FMeshPaintSkeletalMeshComponentAdapter::OnAdded()
```

AST · строки 226–243

```
230 Если (!SkeletalMeshComponent.IsValid())
232   Завершает вызов без значения
235 Вызывает checkf(ReferencedSkeletalMesh, TEXT("Invalid reference to Skeletal Mesh"))
236 Вызывает checkf(ReferencedSkeletalMesh == SkeletalMeshComponent->GetSkeletalMeshAsset(), TEXT("Referenced Skeletal Mesh does not match one in Component"))
238 Записывает в SkeletalMeshComponent->bUseRefPoseOnInitAnim значение true
239 Вызывает SkeletalMeshComponent->InitAnim(true)
242 Вызывает ReferencedSkeletalMesh->OnPostMeshCached().AddRaw(this, &FMeshPaintSkeletalMeshComponentAdapter::OnPostMeshCached)
```

<a id="sym-475524"></a>

## FMeshPaintSkeletalMeshComponentAdapter::OnRemoved

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 245 · function

```
void FMeshPaintSkeletalMeshComponentAdapter::OnRemoved()
```

AST · строки 245–265

```
249 Если (!SkeletalMeshComponent.IsValid())
251   Завершает вызов без значения
256 Если (!ReferencedSkeletalMesh)
258   Завершает вызов без значения
260 Вызывает PropagateVertexPaintToSkeletalMesh(ReferencedSkeletalMesh, MeshLODIndex)
261 Записывает в SkeletalMeshComponent->bUseRefPoseOnInitAnim значение false
262 Вызывает SkeletalMeshComponent->InitAnim(true)
264 Вызывает ReferencedSkeletalMesh->OnPostMeshCached().RemoveAll(this)
```

<a id="sym-475525"></a>

## FMeshPaintSkeletalMeshComponentAdapter::GetNumUVChannels

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 267 · function

```
int32 FMeshPaintSkeletalMeshComponentAdapter::GetNumUVChannels() const
```

AST · строки 267–270

```
269 Возвращает LODData == nullptr ? 0 : LODData->GetNumTexCoords()
```

<a id="sym-475526"></a>

## FMeshPaintSkeletalMeshComponentAdapter::LineTraceComponent

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 272 · function

```
bool FMeshPaintSkeletalMeshComponentAdapter::LineTraceComponent(struct FHitResult & OutHit,const FVector Start,const FVector End,const struct FCollisionQueryParams & Params) const
```

AST · строки 272–341

```
274 Если (!SkeletalMeshComponent.IsValid())
276   Возвращает false
279 Объявляет — const bool bHitBounds = FMath::LineSphereIntersection(Start, End.GetSafeNormal(), (End - Start).SizeSquared(), SkeletalMeshComponent->Bounds.Origin, SkeletalMeshComponent->Bounds.SphereRadius);
280 Объявляет — const float SqrRadius = FMath::Square(SkeletalMeshComponent->Bounds.SphereRadius);
281 Объявляет — const bool bInsideBounds = (SkeletalMeshComponent->Bounds.ComputeSquaredDistanceFromBoxToPoint(Start) <= SqrRadius) || (SkeletalMeshComponent->Bounds.ComputeSquaredDistanceFromBoxToPoint(End) <= SqrRadius);
283 Объявляет — bool bHitTriangle = false;
284 Если (bHitBounds || bInsideBounds)
286   Объявляет — const FTransform& ComponentTransform = SkeletalMeshComponent->GetComponentTransform();
287   Объявляет — const FVector LocalStart = ComponentTransform.InverseTransformPosition(Start);
288   Объявляет — const FVector LocalEnd = ComponentTransform.InverseTransformPosition(End);
289   Объявляет — float MinDistance = FLT_MAX;
290   Объявляет — FVector Intersect;
291   Объявляет — FVector Normal;
292   Объявляет — UE::Geometry::FIndex3i FoundTriangle;
293   Объявляет — FVector HitPosition;
294   Если (!RayIntersectAdapter(FoundTriangle, HitPosition, LocalStart, LocalEnd))
296     Возвращает false
300   Объявляет — const FVector& P0 = MeshVertices[FoundTriangle.A];
301   Объявляет — const FVector& P1 = MeshVertices[FoundTriangle.B];
302   Объявляет — const FVector& P2 = MeshVertices[FoundTriangle.C];
304   Объявляет — const FVector TriNorm = (P1 - P0) ^ (P2 - P0);
307   Если (TriNorm.SizeSquared() > SMALL_NUMBER)
309     Объявляет — FVector IntersectPoint;
310     Объявляет — FVector HitNormal;
312     Объявляет — bool bHit = FMath::SegmentTriangleIntersection(LocalStart, LocalEnd, P0, P1, P2, IntersectPoint, HitNormal);
314     Если (bHit)
316       Объявляет — const float Distance = (LocalStart - IntersectPoint).SizeSquared();
317       Если (Distance < MinDistance)
319         Записывает в MinDistance значение Distance
320         Записывает в Intersect значение IntersectPoint
321         Записывает в Normal значение HitNormal
327   Если (MinDistance != FLT_MAX)
329     Записывает в OutHit.Component значение SkeletalMeshComponent
330     Записывает в OutHit.Normal значение ComponentTransform.TransformVector(Normal).GetSafeNormal()
331     Записывает в OutHit.ImpactNormal значение OutHit.Normal
332     Записывает в OutHit.ImpactPoint значение ComponentTransform.TransformPosition(Intersect)
333     Записывает в OutHit.Location значение OutHit.ImpactPoint
334     Записывает в OutHit.bBlockingHit значение true
335     Записывает в OutHit.Distance значение MinDistance
336     Записывает в bHitTriangle значение true
340 Возвращает bHitTriangle
```

<a id="sym-475527"></a>

## FMeshPaintSkeletalMeshComponentAdapter::QueryPaintableTextures

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 343 · function

```
void FMeshPaintSkeletalMeshComponentAdapter::QueryPaintableTextures(int32 MaterialIndex,int32 & OutDefaultIndex,TArray<struct FPaintableTexture> & InOutTextureList)
```

AST · строки 343–349

```
345 Если (SkeletalMeshComponent.IsValid())
347   Вызывает DefaultQueryPaintableTextures(MaterialIndex, SkeletalMeshComponent.Get(), OutDefaultIndex, InOutTextureList)
```

<a id="sym-475528"></a>

## FMeshPaintSkeletalMeshComponentAdapter::ApplyOrRemoveTextureOverride

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 351 · function

```
void FMeshPaintSkeletalMeshComponentAdapter::ApplyOrRemoveTextureOverride(UTexture * SourceTexture,UTexture * OverrideTexture,FMaterialUpdateContext & MaterialUpdateContext) const
```

AST · строки 351–357

```
353 Если (SkeletalMeshComponent.IsValid())
355   Вызывает TextureOverridesState.ApplyOrRemoveTextureOverride(SkeletalMeshComponent.Get(), SourceTexture, OverrideTexture, MaterialUpdateContext)
```

<a id="sym-475529"></a>

## FMeshPaintSkeletalMeshComponentAdapter::GetTextureCoordinate

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 359 · function

```
void FMeshPaintSkeletalMeshComponentAdapter::GetTextureCoordinate(int32 VertexIndex,int32 ChannelIndex,FVector2D & OutTextureCoordinate) const
```

AST · строки 359–362

```
361 Записывает в OutTextureCoordinate значение FVector2D(LODData->StaticVertexBuffers.StaticMeshVertexBuffer.GetVertexUV(VertexIndex, ChannelIndex))
```

<a id="sym-475530"></a>

## FMeshPaintSkeletalMeshComponentAdapter::PreEdit

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 364 · function

```
void FMeshPaintSkeletalMeshComponentAdapter::PreEdit()
```

AST · строки 364–427

```
366 Если (!SkeletalMeshComponent.IsValid())
368   Завершает вызов без значения
371 Вызывает FlushRenderingCommands()
373 Вызывает SkeletalMeshComponent->Modify()
375 Вызывает ReferencedSkeletalMesh->SetFlags(RF_Transactional)
376 Вызывает ReferencedSkeletalMesh->Modify()
378 Вызывает ReferencedSkeletalMesh->SetHasVertexColors(true)
379 Вызывает ReferencedSkeletalMesh->SetVertexColorGuid(FGuid::NewGuid())
382 Вызывает ReferencedSkeletalMesh->ReleaseResources()
386 Вызывает ReferencedSkeletalMesh->ReleaseResourcesFence.Wait()
388 Если (LODData->StaticVertexBuffers.ColorVertexBuffer.GetNumVertices() == 0)
391   Вызывает LODData->StaticVertexBuffers.ColorVertexBuffer.InitFromSingleColor(FColor(255, 255, 255, 255), LODData->GetNumVertices())
392   Вызывает ReferencedSkeletalMesh->SetHasVertexColors(true)
393   Вызывает ReferencedSkeletalMesh->SetVertexColorGuid(FGuid::NewGuid())
394   Вызывает BeginInitResource(&LODData->StaticVertexBuffers.ColorVertexBuffer, &UE::RenderCommandPipe::SkeletalMesh)
397 Если (ReferencedSkeletalMesh->GetAssetImportData())
399   Объявляет — UFbxSkeletalMeshImportData* ImportData = Cast<UFbxSkeletalMeshImportData>(ReferencedSkeletalMesh->GetAssetImportData());
400   Если (ImportData && ImportData->VertexColorImportOption != EVertexColorImportOption::Ignore)
402     Вызывает ImportData->SetFlags(RF_Transactional)
403     Вызывает ImportData->Modify()
404     Записывает в ImportData->VertexColorImportOption значение EVertexColorImportOption::Ignore
407   Объявляет — UInterchangeAssetImportData* InterchangeAssetImportData = Cast<UInterchangeAssetImportData>(ReferencedSkeletalMesh->GetAssetImportData());
408   Если (InterchangeAssetImportData)
410     Объявляет — TArray<UObject*> Pipelines = InterchangeAssetImportData->GetPipelines();
411     Перебор — for (UObject* PipelineBase : Pipelines)
413       Объявляет — UInterchangeGenericAssetsPipeline* GenericAssetPipeline = Cast<UInterchangeGenericAssetsPipeline>(PipelineBase);
415       Если (GenericAssetPipeline)
417         Если (GenericAssetPipeline->CommonMeshesProperties && GenericAssetPipeline->CommonMeshesProperties->VertexColorImportOption != EInterchangeVertexColorImportOption::IVCIO_Ignore)
419           Вызывает GenericAssetPipeline->SetFlags(RF_Transactional)
420           Вызывает GenericAssetPipeline->Modify()
421           Записывает в GenericAssetPipeline->CommonMeshesProperties->VertexColorImportOption значение EInterchangeVertexColorImportOption::IVCIO_Ignore
```

<a id="sym-475531"></a>

## FMeshPaintSkeletalMeshComponentAdapter::PostEdit

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 429 · function

```
void FMeshPaintSkeletalMeshComponentAdapter::PostEdit()
```

AST · строки 429–434

```
431 Объявляет — TUniquePtr< FSkinnedMeshComponentRecreateRenderStateContext > RecreateRenderStateContext = MakeUnique<FSkinnedMeshComponentRecreateRenderStateContext>(ReferencedSkeletalMesh);
432 Вызывает ReferencedSkeletalMesh->InitResources()
433 Вызывает ReferencedSkeletalMesh->GetOnMeshChanged().Broadcast()
```

<a id="sym-475532"></a>

## FMeshPaintSkeletalMeshComponentAdapter::GetVertexColor

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 436 · function

```
void FMeshPaintSkeletalMeshComponentAdapter::GetVertexColor(int32 VertexIndex,FColor & OutColor,bool bInstance) const
```

AST · строки 436–443

```
438 Если (LODData->StaticVertexBuffers.ColorVertexBuffer.GetNumVertices() > 0)
440   Вызывает check((int32)LODData->StaticVertexBuffers.ColorVertexBuffer.GetNumVertices() > VertexIndex)
441   Записывает в OutColor значение LODData->StaticVertexBuffers.ColorVertexBuffer.VertexColor(VertexIndex)
```

<a id="sym-475533"></a>

## FMeshPaintSkeletalMeshComponentAdapter::SetVertexColor

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 445 · function

```
void FMeshPaintSkeletalMeshComponentAdapter::SetVertexColor(int32 VertexIndex,FColor Color,bool bInstance)
```

AST · строки 445–461

```
447 Если (LODData->StaticVertexBuffers.ColorVertexBuffer.GetNumVertices() > 0)
449   Записывает в LODData->StaticVertexBuffers.ColorVertexBuffer.VertexColor(VertexIndex) значение Color
451   Объявляет — int32 SectionIndex = INDEX_NONE;
452   Объявляет — int32 SectionVertexIndex = INDEX_NONE;
453   Вызывает LODModel->GetSectionFromVertexIndex(VertexIndex, SectionIndex, SectionVertexIndex)
454   Записывает в LODModel->Sections[SectionIndex].SoftVertices[SectionVertexIndex].Color значение Color
456   Если (!ReferencedSkeletalMesh->GetLODInfo(MeshLODIndex)->bHasPerLODVertexColors)
458     Записывает в ReferencedSkeletalMesh->GetLODInfo(MeshLODIndex)->bHasPerLODVertexColors значение true
```

<a id="sym-475534"></a>

## FMeshPaintSkeletalMeshComponentAdapter::GetComponentToWorldMatrix

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 463 · function

```
FMatrix FMeshPaintSkeletalMeshComponentAdapter::GetComponentToWorldMatrix() const
```

AST · строки 463–471

```
465 Если (!SkeletalMeshComponent.IsValid())
467   Возвращает FMatrix::Identity
470 Возвращает SkeletalMeshComponent->GetComponentToWorld().ToMatrixWithScale()
```

<a id="sym-475535"></a>

## FMeshPaintSkeletalMeshComponentAdapterFactory::Construct

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSkeletalMeshAdapter.cpp, строка 476 · function

```
TSharedPtr<IMeshPaintComponentAdapter> FMeshPaintSkeletalMeshComponentAdapterFactory::Construct(class UMeshComponent * InComponent,int32 InMeshLODIndex) const
```

AST · строки 476–491

```
478 Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(InComponent))
480   Если (SkeletalMeshComponent->GetSkeletalMeshAsset() != nullptr)
482     Объявляет — TSharedRef<FMeshPaintSkeletalMeshComponentAdapter> Result = MakeShareable(new FMeshPaintSkeletalMeshComponentAdapter());
483     Если (Result->Construct(InComponent, InMeshLODIndex))
485       Возвращает Result
490 Возвращает nullptr
```

<a id="sym-475536"></a>

## FMeshPaintSplineMeshComponentAdapter::InitializeVertexData

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSplineMeshAdapter.cpp, строка 11 · function

```
bool FMeshPaintSplineMeshComponentAdapter::InitializeVertexData()
```

AST · строки 11–52

```
13 Если (!StaticMeshComponent.IsValid())
15   Возвращает false
19 Объявляет — USplineMeshComponent* SplineMeshComponent = Cast<USplineMeshComponent>(StaticMeshComponent.Get());
20 Вызывает check(SplineMeshComponent)
22 Объявляет — bool bValid = false;
23 Если (LODModel)
26   Объявляет — const int32 NumVertices = LODModel->VertexBuffers.PositionVertexBuffer.GetNumVertices();
27   Вызывает MeshVertices.Reset()
28   Вызывает MeshVertices.AddDefaulted(NumVertices)
31   Цикл — for (int32 Index = 0; Index < NumVertices; Index++)
33     Объявляет — FVector Position = (FVector)LODModel->VertexBuffers.PositionVertexBuffer.VertexPosition(Index);
34     Объявляет — const FTransform SliceTransform = SplineMeshComponent->CalcSliceTransform(USplineMeshComponent::GetAxisValueRef(Position, SplineMeshComponent->ForwardAxis));
35     Записывает в USplineMeshComponent::GetAxisValueRef(Position, SplineMeshComponent->ForwardAxis) значение 0
36     Записывает в MeshVertices[Index] значение SliceTransform.TransformPosition(Position)
39   Объявляет — const int32 NumIndices = LODModel->IndexBuffer.GetNumIndices();
40   Вызывает MeshIndices.Reset()
41   Вызывает MeshIndices.AddDefaulted(NumIndices)
42   Объявляет — const FIndexArrayView ArrayView = LODModel->IndexBuffer.GetArrayView();
43   Цикл — for (int32 Index = 0; Index < NumIndices; Index++)
45     Записывает в MeshIndices[Index] значение ArrayView[Index]
48   Записывает в bValid значение (MeshVertices.Num() > 0 && MeshIndices.Num() > 0)
51 Возвращает bValid
```

<a id="sym-475537"></a>

## FMeshPaintSplineMeshComponentAdapterFactory::Construct

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintSplineMeshAdapter.cpp, строка 58 · function

```
TSharedPtr<IMeshPaintComponentAdapter> FMeshPaintSplineMeshComponentAdapterFactory::Construct(class UMeshComponent * InComponent,int32 MeshLODIndex) const
```

AST · строки 58–73

```
60 Если (USplineMeshComponent* SplineMeshComponent = Cast<USplineMeshComponent>(InComponent))
62   Если (SplineMeshComponent->GetStaticMesh() != nullptr)
64     Объявляет — TSharedRef<FMeshPaintSplineMeshComponentAdapter> Result = MakeShareable(new FMeshPaintSplineMeshComponentAdapter());
65     Если (Result->Construct(InComponent, MeshLODIndex))
67       Возвращает Result
72 Возвращает nullptr
```

<a id="sym-475538"></a>

## FMeshPaintStaticMeshComponentAdapter::Construct

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintStaticMeshAdapter.cpp, строка 12 · function

```
bool FMeshPaintStaticMeshComponentAdapter::Construct(UMeshComponent * InComponent,int32 InMeshLODIndex)
```

AST · строки 12–33

```
14 Записывает в StaticMeshComponent значение Cast<UStaticMeshComponent>(InComponent)
15 Если (StaticMeshComponent.IsValid())
17   Ветка препроцессора — #if WITH_EDITOR
18     Вызывает StaticMeshComponent->OnStaticMeshChanged().AddRaw(this, &FMeshPaintStaticMeshComponentAdapter::OnStaticMeshChanged)
20   Если (StaticMeshComponent->GetStaticMesh() != nullptr)
22     Записывает в ReferencedStaticMesh значение StaticMeshComponent->GetStaticMesh()
23     Записывает в MeshLODIndex значение InMeshLODIndex
24     Ветка препроцессора — #if WITH_EDITOR
25       Вызывает ReferencedStaticMesh->OnPostMeshBuild().AddRaw(this, &FMeshPaintStaticMeshComponentAdapter::OnPostMeshBuild)
27     Объявляет — const bool bSuccess = Initialize();
28     Возвращает bSuccess
32 Возвращает false
```

<a id="sym-475539"></a>

## FMeshPaintStaticMeshComponentAdapter::~FMeshPaintStaticMeshComponentAdapter

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintStaticMeshAdapter.cpp, строка 35 · function

```
FMeshPaintStaticMeshComponentAdapter::~FMeshPaintStaticMeshComponentAdapter()
```

AST · строки 35–47

```
37 Ветка препроцессора — #if WITH_EDITOR
38   Если (StaticMeshComponent.IsValid())
40     Вызывает StaticMeshComponent->OnStaticMeshChanged().RemoveAll(this)
42   Если (ReferencedStaticMesh != nullptr)
44     Вызывает ReferencedStaticMesh->OnPostMeshBuild().RemoveAll(this)
```

<a id="sym-475540"></a>

## FMeshPaintStaticMeshComponentAdapter::OnPostMeshBuild

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintStaticMeshAdapter.cpp, строка 49 · function

```
void FMeshPaintStaticMeshComponentAdapter::OnPostMeshBuild(UStaticMesh * StaticMesh)
```

AST · строки 49–53

```
51 Вызывает check(StaticMesh == ReferencedStaticMesh)
52 Вызывает Initialize()
```

<a id="sym-475541"></a>

## FMeshPaintStaticMeshComponentAdapter::OnStaticMeshChanged

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintStaticMeshAdapter.cpp, строка 55 · function

```
void FMeshPaintStaticMeshComponentAdapter::OnStaticMeshChanged(UStaticMeshComponent * InStaticMeshComponent)
```

AST · строки 55–71

```
57 Вызывает check(StaticMeshComponent == InStaticMeshComponent)
58 Вызывает OnRemoved()
59 Если (ReferencedStaticMesh)
61   Ветка препроцессора — #if WITH_EDITOR
62     Вызывает ReferencedStaticMesh->OnPostMeshBuild().RemoveAll(this)
64   Записывает в ReferencedStaticMesh значение InStaticMeshComponent->GetStaticMesh()
65   Ветка препроцессора — #if WITH_EDITOR
66     Вызывает ReferencedStaticMesh->OnPostMeshBuild().AddRaw(this, &FMeshPaintStaticMeshComponentAdapter::OnPostMeshBuild)
68   Вызывает Initialize()
69   Вызывает OnAdded()
```

<a id="sym-475542"></a>

## FMeshPaintStaticMeshComponentAdapter::Initialize

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintStaticMeshAdapter.cpp, строка 73 · function

```
bool FMeshPaintStaticMeshComponentAdapter::Initialize()
```

AST · строки 73–86

```
75 Если (StaticMeshComponent.IsValid())
77   Вызывает check(ReferencedStaticMesh == StaticMeshComponent->GetStaticMesh())
78   Если (MeshLODIndex < ReferencedStaticMesh->GetNumLODs())
80     Записывает в LODModel значение &(ReferencedStaticMesh->GetRenderData()->LODResources[MeshLODIndex])
81     Возвращает FBaseMeshPaintComponentAdapter::Initialize()
85 Возвращает false
```

<a id="sym-475543"></a>

## FMeshPaintStaticMeshComponentAdapter::InitializeVertexData

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintStaticMeshAdapter.cpp, строка 88 · function

```
bool FMeshPaintStaticMeshComponentAdapter::InitializeVertexData()
```

AST · строки 88–110

```
91 Объявляет — const int32 NumVertices = LODModel->VertexBuffers.PositionVertexBuffer.GetNumVertices();
92 Вызывает MeshVertices.Reset()
93 Вызывает MeshVertices.AddDefaulted(NumVertices)
94 Цикл — for (int32 Index = 0; Index < NumVertices; Index++)
96   Объявляет — const FVector& Position = (FVector)LODModel->VertexBuffers.PositionVertexBuffer.VertexPosition(Index);
97   Записывает в MeshVertices[Index] значение Position
100 Объявляет — const int32 NumIndices = LODModel->IndexBuffer.GetNumIndices();
101 Вызывает MeshIndices.Reset()
102 Вызывает MeshIndices.AddDefaulted(NumIndices)
103 Объявляет — const FIndexArrayView ArrayView = LODModel->IndexBuffer.GetArrayView();
104 Цикл — for (int32 Index = 0; Index < NumIndices; Index++)
106   Записывает в MeshIndices[Index] значение ArrayView[Index]
109 Возвращает (MeshVertices.Num() > 0 && MeshIndices.Num() > 0)
```

<a id="sym-475544"></a>

## FMeshPaintStaticMeshComponentAdapter::PostEdit

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintStaticMeshAdapter.cpp, строка 112 · function

```
void FMeshPaintStaticMeshComponentAdapter::PostEdit()
```

AST · строки 112–148

```
116 Если (!StaticMeshComponent.IsValid())
118   Завершает вызов без значения
122 Объявляет — const bool bUnbuildLighting = false;
125 Объявляет — FStaticMeshComponentRecreateRenderStateContext RecreateRenderStateContext(ReferencedStaticMesh, bUnbuildLighting);
127 Объявляет — const bool bUsingInstancedVertexColors = true;
129 Если (bUsingInstancedVertexColors)
133   Объявляет — FComponentReregisterContext ComponentReregisterContext(StaticMeshComponent.Get());
137   Объявляет — const int32 MaxLOD = (MeshLODIndex == 0) ? StaticMeshComponent->LODData.Num() : (MeshLODIndex + 1);
138   Цикл — for (int32 Index = MeshLODIndex; Index < MaxLOD; ++Index)
140     Вызывает BeginInitResource(StaticMeshComponent->LODData[Index].OverrideVertexColors)
143 Иначе
146   Вызывает ReferencedStaticMesh->InitResources()
```

<a id="sym-475545"></a>

## FMeshPaintStaticMeshComponentAdapter::InitializeAdapterGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintStaticMeshAdapter.cpp, строка 150 · function

```
void FMeshPaintStaticMeshComponentAdapter::InitializeAdapterGlobals()
```

AST · строки 150–157

```
152 Объявляет — static bool bInitialized = false;
153 Если (!bInitialized)
155   Записывает в bInitialized значение true
```

<a id="sym-475546"></a>

## FMeshPaintStaticMeshComponentAdapter::AddReferencedObjectsGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintStaticMeshAdapter.cpp, строка 159 · function

```
void FMeshPaintStaticMeshComponentAdapter::AddReferencedObjectsGlobals(FReferenceCollector & Collector)
```

AST · строки 159–162

```
160 Пустое тело функции.
```

<a id="sym-475547"></a>

## FMeshPaintStaticMeshComponentAdapter::CleanupGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintStaticMeshAdapter.cpp, строка 164 · function

```
void FMeshPaintStaticMeshComponentAdapter::CleanupGlobals()
```

AST · строки 164–166

```
165 Пустое тело функции.
```

<a id="sym-475548"></a>

## FMeshPaintStaticMeshComponentAdapter::AddReferencedObjects

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintStaticMeshAdapter.cpp, строка 168 · function

```
void FMeshPaintStaticMeshComponentAdapter::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами ReferencedStaticMesh. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает Collector.AddReferencedObject(ReferencedStaticMesh)
```

<a id="sym-475549"></a>

## FMeshPaintStaticMeshComponentAdapter::GetNumUVChannels

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintStaticMeshAdapter.cpp, строка 173 · function

```
int32 FMeshPaintStaticMeshComponentAdapter::GetNumUVChannels() const
```

AST · строки 173–176

```
175 Возвращает LODModel == nullptr ? 0 : LODModel->GetNumTexCoords()
```

<a id="sym-475550"></a>

## FMeshPaintStaticMeshComponentAdapter::LineTraceComponent

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintStaticMeshAdapter.cpp, строка 178 · function

```
bool FMeshPaintStaticMeshComponentAdapter::LineTraceComponent(struct FHitResult & OutHit,const FVector Start,const FVector End,const struct FCollisionQueryParams & Params) const
```

AST · строки 178–246

```
180 Если (!StaticMeshComponent.IsValid())
182   Возвращает false
186 Объявляет — const bool bHitBounds = FMath::LineSphereIntersection(Start, End.GetSafeNormal(), (End - Start).SizeSquared(), StaticMeshComponent->Bounds.Origin, StaticMeshComponent->Bounds.SphereRadius);
187 Объявляет — const float SqrRadius = FMath::Square(StaticMeshComponent->Bounds.SphereRadius);
188 Объявляет — const bool bInsideBounds = (StaticMeshComponent->Bounds.ComputeSquaredDistanceFromBoxToPoint(Start) <= SqrRadius) || (StaticMeshComponent->Bounds.ComputeSquaredDistanceFromBoxToPoint(End) <= SqrRadius);
190 Объявляет — bool bHitTriangle = false;
191 Если (bHitBounds || bInsideBounds)
193   Объявляет — const FTransform& ComponentTransform = StaticMeshComponent->GetComponentTransform();
194   Объявляет — const FVector LocalStart = ComponentTransform.InverseTransformPosition(Start);
195   Объявляет — const FVector LocalEnd = ComponentTransform.InverseTransformPosition(End);
196   Объявляет — float MinDistance = FLT_MAX;
197   Объявляет — FVector Intersect;
198   Объявляет — FVector Normal;
199   Объявляет — UE::Geometry::FIndex3i FoundTriangle;
200   Объявляет — FVector HitPosition;
201   Если (!RayIntersectAdapter(FoundTriangle, HitPosition, LocalStart, LocalEnd))
203     Возвращает false
207   Объявляет — const FVector& P0 = MeshVertices[FoundTriangle.A];
208   Объявляет — const FVector& P1 = MeshVertices[FoundTriangle.B];
209   Объявляет — const FVector& P2 = MeshVertices[FoundTriangle.C];
211   Объявляет — UE::Geometry::FTriangle3d Triangle((FVector3d)P0, (FVector3d)P1, (FVector3d)P2);
212   Объявляет — FVector3d TriNormal = Triangle.Normal();
215   Если (TriNormal.SquaredLength() > (double)SMALL_NUMBER)
217     Объявляет — FVector3d RayDirection = ((FVector3d)LocalEnd - (FVector3d)LocalStart);
218     Объявляет — FRay3d LocalRay((FVector3d)LocalStart, UE::Geometry::Normalized(RayDirection));
219     Объявляет — UE::Geometry::FIntrRay3Triangle3d RayTriIntersection(LocalRay, Triangle);
220     Если (RayTriIntersection.Find())
222       Объявляет — double Distance = RayTriIntersection.RayParameter;
223       Если (Distance < MinDistance)
225         Записывает в MinDistance значение (float)Distance
226         Записывает в Intersect значение (FVector)LocalRay.PointAt(RayTriIntersection.RayParameter)
227         Записывает в Normal значение (FVector)TriNormal
232   Если (MinDistance != FLT_MAX)
234     Записывает в OutHit.Component значение StaticMeshComponent
235     Записывает в OutHit.Normal значение ComponentTransform.TransformVector(Normal).GetSafeNormal()
236     Записывает в OutHit.ImpactNormal значение OutHit.Normal
237     Записывает в OutHit.ImpactPoint значение ComponentTransform.TransformPosition(Intersect)
238     Записывает в OutHit.Location значение OutHit.ImpactPoint
239     Записывает в OutHit.bBlockingHit значение true
240     Записывает в OutHit.Distance значение MinDistance
241     Записывает в bHitTriangle значение true
245 Возвращает bHitTriangle
```

<a id="sym-475551"></a>

## FMeshPaintStaticMeshComponentAdapter::QueryPaintableTextures

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintStaticMeshAdapter.cpp, строка 248 · function

```
void FMeshPaintStaticMeshComponentAdapter::QueryPaintableTextures(int32 MaterialIndex,int32 & OutDefaultIndex,TArray<struct FPaintableTexture> & InOutTextureList)
```

AST · строки 248–254

```
250 Если (StaticMeshComponent.IsValid())
252   Вызывает DefaultQueryPaintableTextures(MaterialIndex, StaticMeshComponent.Get(), OutDefaultIndex, InOutTextureList)
```

<a id="sym-475552"></a>

## FMeshPaintStaticMeshComponentAdapter::ApplyOrRemoveTextureOverride

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintStaticMeshAdapter.cpp, строка 256 · function

```
void FMeshPaintStaticMeshComponentAdapter::ApplyOrRemoveTextureOverride(UTexture * SourceTexture,UTexture * OverrideTexture,FMaterialUpdateContext & MaterialUpdateContext) const
```

AST · строки 256–262

```
258 Если (StaticMeshComponent.IsValid())
260   Вызывает TextureOverridesState.ApplyOrRemoveTextureOverride(StaticMeshComponent.Get(), SourceTexture, OverrideTexture, MaterialUpdateContext)
```

<a id="sym-475553"></a>

## FMeshPaintStaticMeshComponentAdapter::GetVertexColor

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintStaticMeshAdapter.cpp, строка 264 · function

```
void FMeshPaintStaticMeshComponentAdapter::GetVertexColor(int32 VertexIndex,FColor & OutColor,bool bInstance) const
```

AST · строки 264–302

```
266 Если (bInstance)
268   Если (!StaticMeshComponent.IsValid())
270     Записывает в OutColor значение FColor::White
271     Завершает вызов без значения
274   Объявляет — FStaticMeshComponentLODInfo* InstanceMeshLODInfo = &StaticMeshComponent->LODData[MeshLODIndex];
275   Если (!bInstance && LODModel->VertexBuffers.ColorVertexBuffer.GetNumVertices() == 0)
278     Вызывает LODModel->VertexBuffers.ColorVertexBuffer.InitFromSingleColor(FColor(255, 255, 255, 255), LODModel->GetNumVertices())
281     Вызывает BeginInitResource(&LODModel->VertexBuffers.ColorVertexBuffer)
285   Объявляет — const bool bValidInstanceData = InstanceMeshLODInfo && InstanceMeshLODInfo->OverrideVertexColors && InstanceMeshLODInfo->OverrideVertexColors->GetNumVertices() == LODModel->GetNumVertices();
288   Если (bValidInstanceData)
290     Записывает в OutColor значение InstanceMeshLODInfo->OverrideVertexColors->VertexColor(VertexIndex)
293 Иначе
296   Объявляет — const bool bValidMeshData = LODModel->VertexBuffers.ColorVertexBuffer.GetNumVertices() > (uint32)VertexIndex;
297   Если (bValidMeshData)
299     Записывает в OutColor значение LODModel->VertexBuffers.ColorVertexBuffer.VertexColor(VertexIndex)
```

<a id="sym-475554"></a>

## FMeshPaintStaticMeshComponentAdapter::SetVertexColor

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintStaticMeshAdapter.cpp, строка 304 · function

```
void FMeshPaintStaticMeshComponentAdapter::SetVertexColor(int32 VertexIndex,FColor Color,bool bInstance)
```

AST · строки 304–345

```
307 Если (bInstance)
309   Если (!StaticMeshComponent.IsValid())
311     Завершает вызов без значения
314   Объявляет — FStaticMeshComponentLODInfo* InstanceMeshLODInfo = &StaticMeshComponent->LODData[MeshLODIndex];
315   Объявляет — const bool bValidInstanceData = InstanceMeshLODInfo && InstanceMeshLODInfo->OverrideVertexColors && InstanceMeshLODInfo->OverrideVertexColors->GetNumVertices() == LODModel->GetNumVertices();
320   Если (bValidInstanceData)
322     Вызывает check(InstanceMeshLODInfo->OverrideVertexColors)
323     Вызывает check((uint32)VertexIndex < InstanceMeshLODInfo->OverrideVertexColors->GetNumVertices())
324     Вызывает check(InstanceMeshLODInfo->OverrideVertexColors->GetNumVertices() == InstanceMeshLODInfo->PaintedVertices.Num())
325     Записывает в InstanceMeshLODInfo->OverrideVertexColors->VertexColor(VertexIndex) значение Color
326     Записывает в InstanceMeshLODInfo->PaintedVertices[VertexIndex].Color значение Color
328     Ветка препроцессора — #if WITH_EDITOR
330       Если (MeshLODIndex > 0)
332         Записывает в StaticMeshComponent->bCustomOverrideVertexColorPerLOD значение true
337 Иначе
339   Объявляет — const bool bValidMeshData = LODModel->VertexBuffers.ColorVertexBuffer.GetNumVertices() >(uint32)VertexIndex;
340   Если (bValidMeshData)
342     Записывает в LODModel->VertexBuffers.ColorVertexBuffer.VertexColor(VertexIndex) значение Color
```

<a id="sym-475555"></a>

## FMeshPaintStaticMeshComponentAdapter::GetComponentToWorldMatrix

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintStaticMeshAdapter.cpp, строка 347 · function

```
FMatrix FMeshPaintStaticMeshComponentAdapter::GetComponentToWorldMatrix() const
```

AST · строки 347–355

```
349 Если (!StaticMeshComponent.IsValid())
351   Возвращает FMatrix::Identity
354 Возвращает StaticMeshComponent->GetComponentToWorld().ToMatrixWithScale()
```

<a id="sym-475556"></a>

## FMeshPaintStaticMeshComponentAdapter::GetTextureCoordinate

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintStaticMeshAdapter.cpp, строка 357 · function

```
void FMeshPaintStaticMeshComponentAdapter::GetTextureCoordinate(int32 VertexIndex,int32 ChannelIndex,FVector2D & OutTextureCoordinate) const
```

AST · строки 357–360

```
359 Записывает в OutTextureCoordinate значение FVector2D(LODModel->VertexBuffers.StaticMeshVertexBuffer.GetVertexUV(VertexIndex, ChannelIndex))
```

<a id="sym-475557"></a>

## FMeshPaintStaticMeshComponentAdapter::PreEdit

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintStaticMeshAdapter.cpp, строка 363 · function

```
void FMeshPaintStaticMeshComponentAdapter::PreEdit()
```

AST · строки 363–444

```
365 Если (!StaticMeshComponent.IsValid())
367   Завершает вызов без значения
370 Объявляет — const bool bUsingInstancedVertexColors = true;
371 Объявляет — UStaticMesh* StaticMesh = ReferencedStaticMesh;
372 Если (bUsingInstancedVertexColors)
375   Вызывает StaticMeshComponent->SetFlags(RF_Transactional)
376   Ветка препроцессора — #if WITH_EDITOR
377     Вызывает StaticMeshComponent->Modify()
378     Записывает в StaticMeshComponent->bCustomOverrideVertexColorPerLOD значение (MeshLODIndex > 0)
380   Объявляет — const int32 NumLODs = StaticMesh->GetNumLODs();
381   Объявляет — const int32 MaxIndex = (MeshLODIndex == 0) ? NumLODs : (MeshLODIndex + 1);
384   Вызывает StaticMeshComponent->SetLODDataCount(NumLODs, NumLODs)
388   Цикл — for (int32 Index = MeshLODIndex; Index < MaxIndex; ++Index)
390     Объявляет — FStaticMeshComponentLODInfo& InstanceMeshLODInfo = StaticMeshComponent->LODData[Index];
391     Объявляет — FStaticMeshLODResources& LODResource = StaticMesh->GetRenderData()->LODResources[Index];
394     Если (InstanceMeshLODInfo.OverrideVertexColors && InstanceMeshLODInfo.OverrideVertexColors->GetNumVertices() != LODResource.GetNumVertices())
397       Вызывает InstanceMeshLODInfo.ReleaseOverrideVertexColorsAndBlock()
400     Если (InstanceMeshLODInfo.OverrideVertexColors)
403       Вызывает InstanceMeshLODInfo.PaintedVertices.Empty()
404       Вызывает InstanceMeshLODInfo.BeginReleaseOverrideVertexColors()
405       Вызывает FlushRenderingCommands()
407     Иначе
410       Записывает в InstanceMeshLODInfo.OverrideVertexColors значение new FColorVertexBuffer
412       Если ((int32)LODResource.VertexBuffers.ColorVertexBuffer.GetNumVertices() >= LODResource.GetNumVertices())
415         Вызывает InstanceMeshLODInfo.OverrideVertexColors->InitFromColorArray(&LODResource.VertexBuffers.ColorVertexBuffer.VertexColor(0), LODResource.GetNumVertices())
417       Иначе
420         Вызывает InstanceMeshLODInfo.OverrideVertexColors->InitFromSingleColor(FColor::White, LODResource.GetNumVertices())
426   Ветка препроцессора — #if WITH_EDITOR
427     Вызывает StaticMeshComponent->CachePaintedDataIfNecessary()
428     Записывает в StaticMeshComponent->StaticMeshDerivedDataKey значение StaticMesh->GetRenderData()->DerivedDataKey
431 Иначе
434   Вызывает StaticMesh->SetFlags(RF_Transactional)
435   Вызывает StaticMesh->Modify()
438   Вызывает StaticMesh->ReleaseResources()
442   Вызывает StaticMesh->ReleaseResourcesFence.Wait()
```

<a id="sym-475558"></a>

## FMeshPaintStaticMeshComponentAdapterFactory::Construct

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintStaticMeshAdapter.cpp, строка 449 · function

```
TSharedPtr<IMeshPaintComponentAdapter> FMeshPaintStaticMeshComponentAdapterFactory::Construct(class UMeshComponent * InComponent,int32 InMeshLODIndex) const
```

AST · строки 449–464

```
451 Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(InComponent))
453   Если (StaticMeshComponent->GetStaticMesh() != nullptr)
455     Объявляет — TSharedRef<FMeshPaintStaticMeshComponentAdapter> Result = MakeShareable(new FMeshPaintStaticMeshComponentAdapter());
456     Если (Result->Construct(InComponent, InMeshLODIndex))
458       Возвращает Result
463 Возвращает nullptr
```

<a id="sym-475559"></a>

## FMeshPaintingToolsetModule::FMeshPaintingToolsetModule

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintingToolset.cpp, строка 13 · function

```
FMeshPaintingToolsetModule::FMeshPaintingToolsetModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-475560"></a>

## FMeshPaintingToolsetModule::StartupModule

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintingToolset.cpp, строка 18 · prototype

```
void FMeshPaintingToolsetModule::StartupModule()
```

[Разбор связанной реализации](symbols-0476.md#sym-475563)

Комментарий исходника

```
FModuleInterface overrides
```

<a id="sym-475561"></a>

## FMeshPaintingToolsetModule::ShutdownModule

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintingToolset.cpp, строка 19 · prototype

```
void FMeshPaintingToolsetModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0476.md#sym-475564)

<a id="sym-475562"></a>

## FMeshPaintingToolsetModule::SupportsDynamicReloading

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintingToolset.cpp, строка 20 · function

```
bool FMeshPaintingToolsetModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–23

```
22 Возвращает true
```

<a id="sym-475563"></a>

## FMeshPaintingToolsetModule::StartupModule

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintingToolset.cpp, строка 31 · function

```
void FMeshPaintingToolsetModule::StartupModule()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-475564"></a>

## FMeshPaintingToolsetModule::ShutdownModule

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshPaintingToolset.cpp, строка 36 · function

```
void FMeshPaintingToolsetModule::ShutdownModule()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-475565"></a>

## UVertexAdapterClickToolBuilder::CanBuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshSelect.cpp, строка 15 · function

```
bool UVertexAdapterClickToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–18

```
17 Возвращает true
```

<a id="sym-475566"></a>

## UVertexAdapterClickToolBuilder::BuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshSelect.cpp, строка 20 · function

```
UInteractiveTool * UVertexAdapterClickToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 20–24

```
22 Объявляет — UVertexAdapterClickTool* NewTool = NewObject<UVertexAdapterClickTool>(SceneState.ToolManager);
23 Возвращает NewTool
```

<a id="sym-475567"></a>

## UTextureColorAdapterClickToolBuilder::CanBuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshSelect.cpp, строка 26 · function

```
bool UTextureColorAdapterClickToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–29

```
28 Возвращает true
```

<a id="sym-475568"></a>

## UTextureColorAdapterClickToolBuilder::BuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshSelect.cpp, строка 31 · function

```
UInteractiveTool * UTextureColorAdapterClickToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 31–35

```
33 Объявляет — UTextureColorAdapterClickTool* NewTool = NewObject<UTextureColorAdapterClickTool>(SceneState.ToolManager);
34 Возвращает NewTool
```

<a id="sym-475569"></a>

## UTextureAssetAdapterClickToolBuilder::CanBuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshSelect.cpp, строка 37 · function

```
bool UTextureAssetAdapterClickToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–40

```
39 Возвращает true
```

<a id="sym-475570"></a>

## UTextureAssetAdapterClickToolBuilder::BuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshSelect.cpp, строка 42 · function

```
UInteractiveTool * UTextureAssetAdapterClickToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 42–46

```
44 Объявляет — UTextureAssetAdapterClickTool* NewTool = NewObject<UTextureAssetAdapterClickTool>(SceneState.ToolManager);
45 Возвращает NewTool
```

<a id="sym-475571"></a>

## UMeshClickTool::UMeshClickTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshSelect.cpp, строка 49 · function

```
UMeshClickTool::UMeshClickTool()
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-475572"></a>

## UMeshClickTool::Setup

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshSelect.cpp, строка 53 · function

```
void UMeshClickTool::Setup()
```

AST · строки 53–70

```
55 Вызывает UInteractiveTool::Setup()
58 Объявляет — USingleClickInputBehavior* MouseBehavior = NewObject<USingleClickInputBehavior>();
59 Вызывает MouseBehavior->Initialize(this)
60 Вызывает MouseBehavior->Modifiers.RegisterModifier(AdditiveSelectionModifier, FInputDeviceState::IsShiftKeyDown)
61 Вызывает AddInputBehavior(MouseBehavior)
63 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartMeshSelectTool", "Select a mesh. Switch tools to paint vertex colors, blend between textures, or paint directly onto a texture file."), EToolMessageLevel::UserNotification)
68 Записывает в SelectionMechanic значение NewObject<UMeshPaintSelectionMechanic>(this)
69 Вызывает SelectionMechanic->Setup(this)
```

<a id="sym-475573"></a>

## UMeshClickTool::OnUpdateModifierState

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshSelect.cpp, строка 72 · function

```
void UMeshClickTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 72–78

```
74 Если (ModifierID == AdditiveSelectionModifier)
76   Вызывает SelectionMechanic->SetAddToSelectionSet(bIsOn)
```

<a id="sym-475574"></a>

## UMeshClickTool::IsHitByClick

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshSelect.cpp, строка 80 · function

```
FInputRayHit UMeshClickTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

Возвращает результат SelectionMechanic->IsHitByClick с аргументами ClickPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает SelectionMechanic->IsHitByClick(ClickPos)
```

<a id="sym-475575"></a>

## UMeshClickTool::OnClicked

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshSelect.cpp, строка 85 · function

```
void UMeshClickTool::OnClicked(const FInputDeviceRay & ClickPos)
```

Передаёт управление SelectionMechanic->OnClicked с аргументами ClickPos. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает SelectionMechanic->OnClicked(ClickPos)
```

<a id="sym-475576"></a>

## UMeshClickTool::IsMeshAdapterSupported

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshSelect.cpp, строка 90 · function

```
bool UMeshClickTool::IsMeshAdapterSupported(TSharedPtr<IMeshPaintComponentAdapter> MeshAdapter) const
```

Возвращает результат MeshAdapter.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает MeshAdapter.IsValid()
```

<a id="sym-475577"></a>

## UMeshTextureColorPaintingToolBuilder::CanBuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 46 · function

```
bool UMeshTextureColorPaintingToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 46–49

```
48 Возвращает GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->GetSelectionSupportsTextureColorPaint()
```

<a id="sym-475578"></a>

## UMeshTextureColorPaintingToolBuilder::BuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 51 · function

```
UInteractiveTool * UMeshTextureColorPaintingToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 51–54

```
53 Возвращает NewObject<UMeshTextureColorPaintingTool>(SceneState.ToolManager)
```

<a id="sym-475579"></a>

## UMeshTextureAssetPaintingToolBuilder::CanBuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 56 · function

```
bool UMeshTextureAssetPaintingToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 56–59

```
58 Возвращает GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->GetSelectionSupportsTextureAssetPaint()
```

<a id="sym-475580"></a>

## UMeshTextureAssetPaintingToolBuilder::BuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 61 · function

```
UInteractiveTool * UMeshTextureAssetPaintingToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 61–64

```
63 Возвращает NewObject<UMeshTextureAssetPaintingTool>(SceneState.ToolManager)
```

<a id="sym-475581"></a>

## UMeshTexturePaintingTool::UMeshTexturePaintingTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 71 · function

```
UMeshTexturePaintingTool::UMeshTexturePaintingTool()
```

AST · строки 71–74

```
73 Записывает в PropertyClass значение UMeshTexturePaintingToolProperties::StaticClass()
```

<a id="sym-475582"></a>

## UMeshTexturePaintingTool::Setup

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 76 · function

```
void UMeshTexturePaintingTool::Setup()
```

AST · строки 76–101

```
78 Вызывает Super::Setup()
80 Записывает в bResultValid значение false
81 Записывает в bStampPending значение false
83 Вызывает FMeshPaintToolSettingHelpers::RestorePropertiesForClassHeirachy(this, BrushProperties)
84 Записывает в TextureProperties значение Cast<UMeshTexturePaintingToolProperties>(BrushProperties)
90 Вызывает RecalculateBrushRadius()
92 Записывает в BrushStampIndicator->LineColor значение FLinearColor::Green
94 Записывает в SelectionMechanic значение NewObject<UMeshPaintSelectionMechanic>(this)
95 Вызывает SelectionMechanic->Setup(this)
97 Если (UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>())
99   Вызывает MeshPaintingSubsystem->Refresh()
```

<a id="sym-475583"></a>

## UMeshTexturePaintingTool::Shutdown

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 103 · function

```
void UMeshTexturePaintingTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 103–122

```
105 Вызывает FinishPainting()
108 Объявляет — FMaterialUpdateContext MaterialUpdateContext(FMaterialUpdateContext::EOptions::Default|FMaterialUpdateContext::EOptions::SkipRecacheStaticPermutations);
109 Вызывает ClearAllTextureOverrides(MaterialUpdateContext)
112 Вызывает PaintTargetData.Empty()
114 Если (UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>())
116   Вызывает MeshPaintingSubsystem->Refresh()
119 Вызывает FMeshPaintToolSettingHelpers::SavePropertiesForClassHeirachy(this, BrushProperties)
121 Вызывает Super::Shutdown(ShutdownType)
```

<a id="sym-475584"></a>

## UMeshTexturePaintingTool::Render

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 124 · function

```
void UMeshTexturePaintingTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 124–167

```
126 Вызывает Super::Render(RenderAPI)
127 Объявляет — FToolDataVisualizer Draw;
128 Вызывает Draw.BeginFrame(RenderAPI)
129 Объявляет — UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>();
130 Если (MeshPaintingSubsystem && LastBestHitResult.Component != nullptr)
132   Записывает в BrushStampIndicator->bDrawIndicatorLines значение true
133   Объявляет — static float WidgetLineThickness = 1.0f;
134   Объявляет — static FLinearColor VertexPointColor = FLinearColor::White;
135   Объявляет — static FLinearColor HoverVertexPointColor = FLinearColor(0.3f, 1.0f, 0.3f);
136   Объявляет — const float NormalLineSize(BrushProperties->BrushRadius * 0.35f);
137   Объявляет — static const FLinearColor NormalLineColor(0.3f, 1.0f, 0.3f);
138   Объявляет — const FLinearColor BrushCueColor = (bArePainting ? FLinearColor(1.0f, 1.0f, 0.3f) : FLinearColor(0.3f, 1.0f, 0.3f));
139   Объявляет — const FLinearColor InnerBrushCueColor = (bArePainting ? FLinearColor(0.5f, 0.5f, 0.1f) : FLinearColor(0.1f, 0.5f, 0.1f));
141   Объявляет — const FVector NormalLineEnd(LastBestHitResult.Location + LastBestHitResult.Normal * NormalLineSize);
142   Вызывает Draw.DrawLine(FVector(LastBestHitResult.Location), NormalLineEnd, NormalLineColor, WidgetLineThickness)
144   Перебор — for (UMeshComponent* CurrentComponent : MeshPaintingSubsystem->GetPaintableMeshComponents())
146     Объявляет — TSharedPtr<IMeshPaintComponentAdapter> MeshAdapter = MeshPaintingSubsystem->GetAdapterForComponent(Cast<UMeshComponent>(CurrentComponent));
147     Если (IsMeshAdapterSupported(MeshAdapter))
149       Объявляет — const FMatrix ComponentToWorldMatrix = MeshAdapter->GetComponentToWorldMatrix();
150       Объявляет — FViewCameraState CameraState;
151       Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
152       Объявляет — const FVector ComponentSpaceCameraPosition(ComponentToWorldMatrix.InverseTransformPosition(CameraState.Position));
153       Объявляет — const FVector ComponentSpaceBrushPosition(ComponentToWorldMatrix.InverseTransformPosition(LastBestHitResult.Location));
156       Объявляет — const float ComponentSpaceBrushRadius = ComponentToWorldMatrix.InverseTransformVector(FVector(BrushProperties->BrushRadius, 0.0f, 0.0f)).Size();
157       Объявляет — const float ComponentSpaceSquaredBrushRadius = ComponentSpaceBrushRadius * ComponentSpaceBrushRadius;
161 Иначе
163   Записывает в BrushStampIndicator->bDrawIndicatorLines значение false
165 Вызывает Draw.EndFrame()
166 Вызывает UpdateResult()
```

<a id="sym-475585"></a>

## UMeshTexturePaintingTool::OnTick

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 169 · function

```
void UMeshTexturePaintingTool::OnTick(float DeltaTime)
```

AST · строки 169–298

```
171 Объявляет — UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>();
172 Если (MeshPaintingSubsystem)
174   Объявляет — TArray<UMeshComponent*> SelectedMeshComponents = MeshPaintingSubsystem->GetSelectedMeshComponents();
176   Если (bRequestPaintBucketFill)
178     Объявляет — FMeshPaintParameters BucketFillParams;
181     Объявляет — const float BrushStrength = BrushProperties->BrushStrength * BrushProperties->BrushStrength;
185     Записывает в BucketFillParams.PaintAction значение EMeshPaintModeAction::Paint
186     Записывает в BucketFillParams.BrushColor значение TextureProperties->PaintColor
187     Записывает в BucketFillParams.BrushStrength значение BrushStrength
188     Вызывает TextureProperties->GetWriteMask(BucketFillParams.bWriteRed, BucketFillParams.bWriteGreen, BucketFillParams.bWriteBlue, BucketFillParams.bWriteAlpha)
189     Записывает в BucketFillParams.bUseFillBucket значение true
192     Цикл — for (int32 j = 0; j < SelectedMeshComponents.Num(); ++j)
194       Объявляет — UMeshComponent* SelectedComponent = SelectedMeshComponents[j];
195       Объявляет — TSharedPtr<IMeshPaintComponentAdapter> MeshAdapter = MeshPaintingSubsystem->GetAdapterForComponent(SelectedComponent);
196       Если (!IsMeshAdapterSupported(MeshAdapter))
198         Переходит к следующей итерации — continue;
201       Объявляет — const int32 UVChannel = GetSelectedUVChannel(SelectedComponent);
202       Если (UVChannel < 0 || UVChannel >= MeshAdapter->GetNumUVChannels())
204         Переходит к следующей итерации — continue;
207       Объявляет — TArray<UTexture const*> Textures;
208       Объявляет — const UTexture2D* TargetTexture2D = GetSelectedPaintTexture(SelectedComponent);
209       Если (TargetTexture2D == nullptr)
211         Переходит к следующей итерации — continue;
214       Вызывает Textures.Add(TargetTexture2D)
216       Объявляет — FPaintTexture2DData* TextureData = GetPaintTargetData(TargetTexture2D);
217       Если (TextureData)
219         Вызывает Textures.Add(TextureData->PaintRenderTargetTexture)
222       Объявляет — TArray<FTexturePaintMeshSectionInfo> MaterialSections;
223       Вызывает UTexturePaintToolset::RetrieveMeshSectionsForTextures(SelectedComponent, 0 /*CachedLODIndex*/, Textures, MaterialSections)
225       Объявляет — TArray<FTexturePaintTriangleInfo> TrianglePaintInfoArray;
226       Объявляет — FPerTrianglePaintAction TempAction = FPerTrianglePaintAction::CreateUObject(this, &UMeshTexturePaintingTool::GatherTextureTriangles, &TrianglePaintInfoArray, &MaterialSections, UVChannel);
230       Объявляет — const TArray<uint32>& MeshIndices = MeshAdapter->GetMeshIndices();
231       Объявляет — int32 TriangleIndices[3];
233       Цикл — for (int32 i = 0; i < MeshIndices.Num(); i += 3)
235         Записывает в TriangleIndices[0] значение MeshIndices[i + 0]
236         Записывает в TriangleIndices[1] значение MeshIndices[i + 1]
237         Записывает в TriangleIndices[2] значение MeshIndices[i + 2]
238         Вызывает TempAction.Execute(MeshAdapter.Get(), i / 3, TriangleIndices)
241       Вызывает ApplyWorldChannelUVs(TrianglePaintInfoArray)
244       Объявляет — UTexture2D* SelectedPaintTexure = GetSelectedPaintTexture(SelectedComponent);
245       Если (PaintingTexture2D != nullptr && PaintingTexture2D != SelectedPaintTexure)
248         Вызывает FinishPaintingTexture()
251       Если (PaintingTexture2D == nullptr)
253         Вызывает StartPaintingTexture(SelectedComponent, *MeshAdapter)
256       Объявляет — FMeshPaintParameters* LastParams = nullptr;
257       Вызывает PaintTexture(BucketFillParams, UVChannel, TrianglePaintInfoArray, SelectedComponent, *MeshAdapter, LastParams)
261   Объявляет — UMeshComponent* FirstSelectedComponent = SelectedMeshComponents.IsValidIndex(0) ? SelectedMeshComponents[0] : nullptr;
262   Если (MeshPaintingSubsystem->bNeedsRecache || (PaintableTextures.Num() > 0 && GetSelectedPaintTexture(FirstSelectedComponent) == nullptr))
264     Объявляет — FMaterialUpdateContext MaterialUpdateContext(FMaterialUpdateContext::EOptions::Default|FMaterialUpdateContext::EOptions::SkipRecacheStaticPermutations);
266     Вызывает ClearAllTextureOverrides(MaterialUpdateContext)
268     Вызывает CacheSelectionData()
269     Вызывает CacheTexturePaintData()
271     Вызывает SetAllTextureOverrides(MaterialUpdateContext)
275 Если (bStampPending)
277   Вызывает Paint(PendingStampRay.Origin, PendingStampRay.Direction)
278   Записывает в bStampPending значение false
281   Если (bInDrag && TextureProperties && TextureProperties->bEnableFlow)
283     Записывает в bStampPending значение true
288 Если (bRequestPaintBucketFill)
290   Если (PaintingTexture2D != nullptr)
292     Вызывает FinishPaintingTexture()
293     Вызывает FinishPainting()
296   Записывает в bRequestPaintBucketFill значение false
```

<a id="sym-475586"></a>

## UMeshTexturePaintingTool::OnPropertyModified

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 300 · function

```
void UMeshTexturePaintingTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 300–304

```
302 Вызывает Super::OnPropertyModified(PropertySet, Property)
303 Записывает в bResultValid значение false
```

<a id="sym-475587"></a>

## UMeshTexturePaintingTool::EstimateMaximumTargetDimension

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 307 · function

```
double UMeshTexturePaintingTool::EstimateMaximumTargetDimension()
```

AST · строки 307–325

```
309 Объявляет — UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>();
310 Если (MeshPaintingSubsystem)
312   Объявляет — FBoxSphereBounds::Builder ExtentsBuilder;
313   Перебор — for (UMeshComponent* SelectedComponent : MeshPaintingSubsystem->GetSelectedMeshComponents())
315     Обновляет ExtentsBuilder операцией += с SelectedComponent->Bounds
318   Если (ExtentsBuilder.IsValid())
320     Возвращает FBoxSphereBounds(ExtentsBuilder).BoxExtent.GetAbsMax()
324 Возвращает Super::EstimateMaximumTargetDimension()
```

<a id="sym-475588"></a>

## UMeshTexturePaintingTool::CalculateTargetEdgeLength

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 327 · function

```
double UMeshTexturePaintingTool::CalculateTargetEdgeLength(int TargetTriCount)
```

AST · строки 327–332

```
329 Объявляет — double TargetTriArea = InitialMeshArea / (double)TargetTriCount;
330 Объявляет — double EdgeLen = (TargetTriArea);
331 Возвращает (double)FMath::RoundToInt(EdgeLen*100.0) / 100.0
```

<a id="sym-475589"></a>

## UMeshTexturePaintingTool::Paint

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 334 · function

```
bool UMeshTexturePaintingTool::Paint(const FVector & InRayOrigin,const FVector & InRayDirection)
```

AST · строки 334–342

```
337 Объявляет — const EMeshPaintModeAction PaintAction = GetShiftToggle() ? EMeshPaintModeAction::Erase : EMeshPaintModeAction::Paint;
338 Объявляет — const float PaintStrength = 1.0f;
340 Объявляет — TPair<FVector, FVector> Ray(InRayOrigin, InRayDirection);
341 Возвращает PaintInternal(MakeArrayView(&Ray, 1), PaintAction, PaintStrength)
```

<a id="sym-475590"></a>

## UMeshTexturePaintingTool::Paint

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 344 · function

```
bool UMeshTexturePaintingTool::Paint(const TArrayView<TPair<FVector,FVector>> & Rays)
```

AST · строки 344–352

```
347 Объявляет — const EMeshPaintModeAction PaintAction = GetShiftToggle() ? EMeshPaintModeAction::Erase : EMeshPaintModeAction::Paint;
349 Объявляет — const float PaintStrength = 1.0f;
351 Возвращает PaintInternal(Rays, PaintAction, PaintStrength)
```

<a id="sym-475591"></a>

## UMeshTexturePaintingTool::CacheSelectionData

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 354 · function

```
void UMeshTexturePaintingTool::CacheSelectionData()
```

AST · строки 354–368

```
356 Объявляет — UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>();
357 Если (MeshPaintingSubsystem)
359   Вызывает MeshPaintingSubsystem->ClearPaintableMeshComponents()
362   Объявляет — const int32 PaintLODIndex = 0;
364   Объявляет — const int32 UVChannel = 0;
366   Вызывает MeshPaintingSubsystem->CacheSelectionData(PaintLODIndex, UVChannel)
```

<a id="sym-475592"></a>

## UMeshTexturePaintingTool::PaintInternal

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 370 · function

```
bool UMeshTexturePaintingTool::PaintInternal(const TArrayView<TPair<FVector,FVector>> & Rays,EMeshPaintModeAction PaintAction,float PaintStrength)
```

AST · строки 370–571

```
372 Объявляет — TArray<FPaintRayResults> PaintRayResults;
373 Вызывает PaintRayResults.AddDefaulted(Rays.Num())
375 Объявляет — bool bAnyPaintApplied = false;
377 Если (UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>())
379   Объявляет — TMap<UMeshComponent*, TArray<int32>> HoveredComponents;
381   Объявляет — const float BrushRadius = BrushProperties->BrushRadius;
382   Объявляет — const bool bIsPainting = (PaintAction == EMeshPaintModeAction::Paint);
383   Объявляет — const float InStrengthScale = PaintStrength;
383   Операция — ;
386   Цикл — for (int32 i = 0; i < Rays.Num(); ++i)
388     Объявляет — const FVector& RayOrigin = Rays[i].Key;
389     Объявляет — const FVector& RayDirection = Rays[i].Value;
390     Объявляет — FHitResult& BestTraceResult = PaintRayResults[i].BestTraceResult;
392     Объявляет — const FVector TraceStart(RayOrigin);
393     Объявляет — const FVector TraceEnd(RayOrigin + RayDirection * HALF_WORLD_MAX);
395     Перебор — for (UMeshComponent* MeshComponent : MeshPaintingSubsystem->GetPaintableMeshComponents())
397       Объявляет — TSharedPtr<IMeshPaintComponentAdapter> MeshAdapter = MeshPaintingSubsystem->GetAdapterForComponent(MeshComponent);
400       Объявляет — FHitResult TraceHitResult(1.0f);
402       Если (MeshAdapter->LineTraceComponent(TraceHitResult, TraceStart, TraceEnd, FCollisionQueryParams(SCENE_QUERY_STAT(Paint), true)))
405         Если ((BestTraceResult.GetComponent() == nullptr) || (TraceHitResult.Time < BestTraceResult.Time))
407           Записывает в BestTraceResult значение TraceHitResult
412     Объявляет — UMeshComponent* BestTraceMeshComponent = Cast<UMeshComponent>(BestTraceResult.GetComponent());
414     Объявляет — const bool bAllowMultiselect = AllowsMultiselect();
416     Объявляет — bool bUsed = false;
417     Перебор — for (UMeshComponent* MeshComponent : MeshPaintingSubsystem->GetPaintableMeshComponents())
419       Если (MeshComponent == BestTraceMeshComponent)
421         Вызывает HoveredComponents.FindOrAdd(MeshComponent).Add(i)
422         Записывает в bUsed значение true
424       Иначе
424         Если (bAllowMultiselect)
426           Объявляет — FSphere Sphere(BestTraceResult.Location, BrushRadius);
427           Если (MeshComponent->GetLocalBounds().GetSphere().TransformBy(MeshComponent->GetComponentTransform()).Intersects(Sphere))
429             Вызывает HoveredComponents.FindOrAdd(MeshComponent).Add(i)
430             Записывает в bUsed значение true
435     Если (bUsed)
437       Объявляет — FVector BrushXAxis, BrushYAxis;
438       Вызывает BestTraceResult.Normal.FindBestAxisVectors(BrushXAxis, BrushYAxis)
440       Объявляет — const float VisualBiasDistance = 0.15f;
441       Объявляет — const FVector BrushVisualPosition = BestTraceResult.Location + BestTraceResult.Normal * VisualBiasDistance;
443       Объявляет — const FLinearColor PaintColor = TextureProperties->PaintColor;
444       Объявляет — const FLinearColor EraseColor = TextureProperties->EraseColor;
447       Объявляет — const float BrushStrength = BrushProperties->BrushStrength * BrushProperties->BrushStrength * InStrengthScale;
449       Объявляет — const float BrushDepth = BrushRadius;
452       Объявляет — FMeshPaintParameters& Params = PaintRayResults[i].Params;
454       Записывает в Params.PaintAction значение PaintAction
455       Записывает в Params.BrushPosition значение BestTraceResult.Location
456       Записывает в Params.BrushNormal значение BestTraceResult.Normal
457       Записывает в Params.BrushColor значение bIsPainting ? PaintColor : EraseColor
458       Записывает в Params.SquaredBrushRadius значение BrushRadius * BrushRadius
459       Записывает в Params.BrushRadialFalloffRange значение BrushProperties->BrushFalloffAmount * BrushRadius
460       Записывает в Params.InnerBrushRadius значение BrushRadius - Params.BrushRadialFalloffRange
461       Записывает в Params.BrushDepth значение BrushDepth
462       Записывает в Params.BrushDepthFalloffRange значение BrushProperties->BrushFalloffAmount * BrushDepth
463       Записывает в Params.InnerBrushDepth значение BrushDepth - Params.BrushDepthFalloffRange
464       Записывает в Params.BrushStrength значение BrushStrength
465       Записывает в Params.BrushToWorldMatrix значение FMatrix(BrushXAxis, BrushYAxis, Params.BrushNormal, Params.BrushPosition)
466       Записывает в Params.InverseBrushToWorldMatrix значение Params.BrushToWorldMatrix.Inverse()
467       Вызывает TextureProperties->GetWriteMask(Params.bWriteRed, Params.bWriteGreen, Params.bWriteBlue, Params.bWriteAlpha)
468       Объявляет — FVector BrushSpaceVertexPosition = Params.InverseBrushToWorldMatrix.TransformVector(FVector4(Params.BrushPosition, 1.0f));
469       Записывает в Params.BrushPosition2D значение FVector2f(BrushSpaceVertexPosition.X, BrushSpaceVertexPosition.Y)
474   Если (HoveredComponents.Num() > 0)
476     Если (bArePainting == false)
478       Записывает в bArePainting значение true
482     Перебор — for (auto& Entry : HoveredComponents)
484       Объявляет — UMeshComponent* HoveredComponent = Entry.Key;
485       Объявляет — TArray<int32>& PaintRayResultIds = Entry.Value;
487       Объявляет — TSharedPtr<IMeshPaintComponentAdapter> MeshAdapter = MeshPaintingSubsystem->GetAdapterForComponent(HoveredComponent);
488       Если (!IsMeshAdapterSupported(MeshAdapter))
490         Переходит к следующей итерации — continue;
493       Объявляет — const int32 UVChannel = GetSelectedUVChannel(HoveredComponent);
494       Если (UVChannel < 0 || UVChannel >= MeshAdapter->GetNumUVChannels())
496         Переходит к следующей итерации — continue;
499       Объявляет — TArray<UTexture const*> Textures;
500       Объявляет — const UTexture2D* TargetTexture2D = GetSelectedPaintTexture(HoveredComponent);
501       Если (TargetTexture2D == nullptr)
503         Переходит к следующей итерации — continue;
506       Вызывает Textures.Add(TargetTexture2D)
508       Объявляет — FPaintTexture2DData* TextureData = GetPaintTargetData(TargetTexture2D);
509       Если (TextureData)
511         Вызывает Textures.Add(TextureData->PaintRenderTargetTexture)
514       Объявляет — TArray<FTexturePaintMeshSectionInfo> MaterialSections;
515       Вызывает UTexturePaintToolset::RetrieveMeshSectionsForTextures(HoveredComponent, 0/*CachedLODIndex*/, Textures, MaterialSections)
517       Объявляет — bool bPaintApplied = false;
518       Объявляет — TArray<FTexturePaintTriangleInfo> TrianglePaintInfoArray;
519       Если (PaintRayResultIds.Num() > 0)
521         Объявляет — const int32 PaintRayResultId = PaintRayResultIds[0];
522         Объявляет — const FVector& BestTraceResultLocation = PaintRayResults[PaintRayResultId].BestTraceResult.Location;
523         Объявляет — FViewCameraState CameraState;
524         Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
525         Обновляет bPaintApplied операцией |= с MeshPaintingSubsystem->ApplyPerTrianglePaintAction(MeshAdapter.Get(), CameraState.Position, BestTraceResultLocation, BrushProperties, FPerTrianglePaintAction::CreateUObject(this, &UMeshTexturePaintingTool::GatherTextureTriangles, &TrianglePaintInfoArray, &MaterialSections, UVChannel), TextureProperties->bOnlyFrontFacingTriangles)
528       Если (!bPaintApplied)
530         Переходит к следующей итерации — continue;
533       Вызывает ApplyWorldChannelUVs(TrianglePaintInfoArray)
536       Записывает в bAnyPaintApplied значение true
538       Объявляет — UTexture2D* SelectedPaintTexure = GetSelectedPaintTexture(HoveredComponent);
539       Если (PaintingTexture2D != nullptr && PaintingTexture2D != SelectedPaintTexure)
542         Вызывает FinishPaintingTexture()
545       Если (PaintingTexture2D == nullptr)
547         Вызывает StartPaintingTexture(HoveredComponent, *MeshAdapter)
550       Если (PaintingTexture2D != nullptr)
552         Если (PaintRayResultIds.Num() > 0)
554           Объявляет — const int32 PaintRayResultId = PaintRayResultIds[0];
555           Объявляет — FMeshPaintParameters& Params = PaintRayResults[PaintRayResultId].Params;
556           Объявляет — FMeshPaintParameters* LastParams = nullptr;
557           Если (LastPaintRayResults.Num() > PaintRayResultId)
559             Записывает в LastParams значение &LastPaintRayResults[PaintRayResultId].Params
562           Вызывает PaintTexture(Params, UVChannel, TrianglePaintInfoArray, HoveredComponent, *MeshAdapter, LastParams)
569 Записывает в LastPaintRayResults значение MoveTemp(PaintRayResults)
570 Возвращает bAnyPaintApplied
```

<a id="sym-475593"></a>

## GetTextureForMaterialOverride

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 574 · function

```
UTexture * GetTextureForMaterialOverride(FPaintTexture2DData const & TextureData)
```

AST · строки 574–579

```
576 Объявляет — UTexture* RenderTarget = TextureData.PaintRenderTargetTexture;
577 Объявляет — UTexture* RenderTargetAdapter = TextureData.PaintRenderTargetTextureAdapter;
578 Возвращает RenderTargetAdapter != nullptr ? RenderTargetAdapter : RenderTarget
```

<a id="sym-475594"></a>

## UMeshTexturePaintingTool::AddTextureOverrideToComponent

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 581 · function

```
void UMeshTexturePaintingTool::AddTextureOverrideToComponent(FPaintTexture2DData & TextureData,UMeshComponent * MeshComponent,const IMeshPaintComponentAdapter * MeshPaintAdapter,FMaterialUpdateContext & MaterialUpdateContext)
```

AST · строки 581–592

```
583 Если (MeshComponent && MeshPaintAdapter)
585   Если (!TextureData.TextureOverrideComponents.Contains(MeshComponent))
587     Вызывает TextureData.TextureOverrideComponents.AddUnique(MeshComponent)
589     Вызывает MeshPaintAdapter->ApplyOrRemoveTextureOverride(TextureData.PaintingTexture2D, GetTextureForMaterialOverride(TextureData), MaterialUpdateContext)
```

<a id="sym-475595"></a>

## UMeshTexturePaintingTool::UpdateResult

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 594 · function

```
void UMeshTexturePaintingTool::UpdateResult()
```

AST · строки 594–599

```
596 Вызывает GetToolManager()->PostInvalidation()
598 Записывает в bResultValid значение true
```

<a id="sym-475596"></a>

## UMeshTexturePaintingTool::CanBeginClickDragSequence

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 601 · function

```
FInputRayHit UMeshTexturePaintingTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

AST · строки 601–625

```
603 Объявляет — FHitResult OutHit;
604 Записывает в bCachedClickRay значение false
605 Если (!HitTest(PressPos.WorldRay, OutHit))
607   Объявляет — UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>();
608   Объявляет — const bool bFallbackClick = MeshPaintingSubsystem->GetSelectedMeshComponents().Num() > 0;
609   Если (SelectionMechanic->IsHitByClick(PressPos, bFallbackClick).bHit)
611     Записывает в bCachedClickRay значение true
612     Записывает в PendingClickRay значение PressPos.WorldRay
613     Записывает в PendingClickScreenPosition значение PressPos.ScreenPosition
614     Возвращает FInputRayHit(0.0)
618 Объявляет — UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>();
619 Если (MeshPaintingSubsystem && LastBestHitResult.Component != nullptr && MeshPaintingSubsystem->LastPaintedComponent != LastBestHitResult.Component)
621   Записывает в MeshPaintingSubsystem->LastPaintedComponent значение (UMeshComponent*)LastBestHitResult.Component.Get()
624 Возвращает Super::CanBeginClickDragSequence(PressPos)
```

<a id="sym-475597"></a>

## UMeshTexturePaintingTool::OnUpdateModifierState

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 627 · function

```
void UMeshTexturePaintingTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 627–631

```
629 Вызывает Super::OnUpdateModifierState(ModifierID, bIsOn)
630 Вызывает SelectionMechanic->SetAddToSelectionSet(bShiftToggle)
```

<a id="sym-475598"></a>

## UMeshTexturePaintingTool::OnBeginDrag

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 633 · function

```
void UMeshTexturePaintingTool::OnBeginDrag(const FRay & Ray)
```

AST · строки 633–653

```
635 Вызывает Super::OnBeginDrag(Ray)
636 Объявляет — FHitResult OutHit;
637 Если (HitTest(Ray, OutHit))
639   Записывает в bInDrag значение true
642   Записывает в PendingStampRay значение Ray
643   Записывает в bStampPending значение true
645 Иначе
645   Если (bCachedClickRay)
647     Объявляет — FInputDeviceRay InputDeviceRay = FInputDeviceRay(PendingClickRay, PendingClickScreenPosition);
648     Вызывает SelectionMechanic->SetAddToSelectionSet(bShiftToggle)
649     Вызывает SelectionMechanic->OnClicked(InputDeviceRay)
650     Записывает в bCachedClickRay значение false
651     Вызывает RecalculateBrushRadius()
```

<a id="sym-475599"></a>

## UMeshTexturePaintingTool::OnUpdateDrag

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 655 · function

```
void UMeshTexturePaintingTool::OnUpdateDrag(const FRay & Ray)
```

AST · строки 655–663

```
657 Вызывает Super::OnUpdateDrag(Ray)
658 Если (bInDrag)
660   Записывает в PendingStampRay значение Ray
661   Записывает в bStampPending значение true
```

<a id="sym-475600"></a>

## UMeshTexturePaintingTool::OnEndDrag

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 665 · function

```
void UMeshTexturePaintingTool::OnEndDrag(const FRay & Ray)
```

AST · строки 665–671

```
667 Вызывает FinishPaintingTexture()
668 Вызывает FinishPainting()
669 Записывает в bStampPending значение false
670 Записывает в bInDrag значение false
```

<a id="sym-475601"></a>

## UMeshTexturePaintingTool::HitTest

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 673 · function

```
bool UMeshTexturePaintingTool::HitTest(const FRay & Ray,FHitResult & OutHit)
```

AST · строки 673–683

```
675 Объявляет — bool bUsed = false;
676 Если (UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>())
678   Вызывает MeshPaintingSubsystem->FindHitResult(Ray, OutHit)
679   Записывает в LastBestHitResult значение OutHit
680   Записывает в bUsed значение OutHit.bBlockingHit
682 Возвращает bUsed
```

<a id="sym-475602"></a>

## UMeshTexturePaintingTool::FinishPainting

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 685 · function

```
void UMeshTexturePaintingTool::FinishPainting()
```

AST · строки 685–690

```
687 Вызывает PaintingTransaction.Reset()
688 Записывает в bArePainting значение false
689 Записывает в bRequiresRuntimeVirtualTextureUpdates значение false
```

<a id="sym-475603"></a>

## UMeshTexturePaintingTool::GetPaintTargetData

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 692 · function

```
FPaintTexture2DData * UMeshTexturePaintingTool::GetPaintTargetData(const UTexture2D * InTexture)
```

Возвращает результат PaintTargetData.Find с аргументами InTexture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 692–695

```
694 Возвращает PaintTargetData.Find(InTexture)
```

<a id="sym-475604"></a>

## UMeshTexturePaintingTool::AddPaintTargetData

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 697 · function

```
FPaintTexture2DData * UMeshTexturePaintingTool::AddPaintTargetData(UTexture2D * InTexture)
```

AST · строки 697–710

```
699 Вызывает checkf(InTexture != nullptr, TEXT("Invalid Texture ptr"))
702 Объявляет — FPaintTexture2DData* TextureData = GetPaintTargetData(InTexture);
703 Если (TextureData == nullptr)
707   Записывает в TextureData значение &PaintTargetData.Add(InTexture, FPaintTexture2DData(InTexture))
709 Возвращает TextureData
```

<a id="sym-475605"></a>

## UMeshTexturePaintingTool::GatherTextureTriangles

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 712 · function

```
void UMeshTexturePaintingTool::GatherTextureTriangles(IMeshPaintComponentAdapter * Adapter,int32 TriangleIndex,const int32 VertexIndices[3],TArray<FTexturePaintTriangleInfo> * TriangleInfo,TArray<FTexturePaintMeshSectionInfo> * SectionInfos,int32 UVChannelIndex)
```

AST · строки 712–739

```
715 Объявляет — bool bAdd = SectionInfos->Num() == 0;
716 Перебор — for (const FTexturePaintMeshSectionInfo& SectionInfo : *SectionInfos)
718   Если (TriangleIndex >= SectionInfo.FirstIndex && TriangleIndex < SectionInfo.LastIndex)
720     Записывает в bAdd значение true
721     Выходит из ближайшего цикла или switch — break;
725 Если (bAdd)
727   Объявляет — FTexturePaintTriangleInfo Info;
728   Вызывает Adapter->GetVertexPosition(VertexIndices[0], Info.TriVertices[0])
729   Вызывает Adapter->GetVertexPosition(VertexIndices[1], Info.TriVertices[1])
730   Вызывает Adapter->GetVertexPosition(VertexIndices[2], Info.TriVertices[2])
731   Записывает в Info.TriVertices[0] значение Adapter->GetComponentToWorldMatrix().TransformPosition(Info.TriVertices[0])
732   Записывает в Info.TriVertices[1] значение Adapter->GetComponentToWorldMatrix().TransformPosition(Info.TriVertices[1])
733   Записывает в Info.TriVertices[2] значение Adapter->GetComponentToWorldMatrix().TransformPosition(Info.TriVertices[2])
734   Вызывает Adapter->GetTextureCoordinate(VertexIndices[0], UVChannelIndex, Info.TriUVs[0])
735   Вызывает Adapter->GetTextureCoordinate(VertexIndices[1], UVChannelIndex, Info.TriUVs[1])
736   Вызывает Adapter->GetTextureCoordinate(VertexIndices[2], UVChannelIndex, Info.TriUVs[2])
737   Вызывает TriangleInfo->Add(Info)
```

<a id="sym-475606"></a>

## UMeshTexturePaintingTool::StartPaintingTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 741 · function

```
void UMeshTexturePaintingTool::StartPaintingTexture(UMeshComponent * InMeshComponent,const IMeshPaintComponentAdapter & GeometryInfo)
```

AST · строки 741–897

```
743 Вызывает check(InMeshComponent != nullptr)
744 Вызывает check(PaintingTexture2D == nullptr)
747 Если (!PaintingTransaction.IsValid())
749   Записывает в PaintingTransaction значение MakeUnique<FScopedTransaction>(LOCTEXT("MeshPaintMode_TexturePaint_Transaction", "Texture Paint"))
752 Объявляет — const auto FeatureLevel = InMeshComponent->GetWorld()->GetFeatureLevel();
754 Объявляет — UTexture2D* Texture2D = GetSelectedPaintTexture(InMeshComponent);
755 Если (Texture2D == nullptr)
757   Завершает вызов без значения
760 Объявляет — bool bStartedPainting = false;
761 Объявляет — FPaintTexture2DData* TextureData = GetPaintTargetData(Texture2D);
764 Объявляет — int32 MaterialIndex = 0;
765 Объявляет — UMaterialInterface* MaterialToCheck = InMeshComponent->GetMaterial(MaterialIndex);
767 Вызывает Texture2D->BlockOnAnyAsyncBuild()
768 Объявляет — bool bIsSourceTextureStreamedIn = Texture2D->IsFullyStreamedIn() && !Texture2D->HasPendingInitOrStreaming();
771 Если (!bIsSourceTextureStreamedIn)
773   Вызывает Texture2D->SetForceMipLevelsToBeResident(30.0f)
774   Записывает в Texture2D->bForceMiplevelsToBeResident значение true
775   Вызывает Texture2D->WaitForStreaming()
776   Записывает в bIsSourceTextureStreamedIn значение Texture2D->IsFullyStreamedIn() && !Texture2D->HasPendingInitOrStreaming()
779 Цикл с условием — while (MaterialToCheck != nullptr)
781   Если (!bStartedPainting)
783     Объявляет — const int32 TextureWidth = Texture2D->Source.GetSizeX();
784     Объявляет — const int32 TextureHeight = Texture2D->Source.GetSizeY();
786     Вызывает check(TextureData != nullptr)
788     Объявляет — const int32 BrushTargetTextureWidth = TextureWidth;
789     Объявляет — const int32 BrushTargetTextureHeight = TextureHeight;
792     Если (TextureData->BrushRenderTargetTexture == nullptr || TextureData->BrushRenderTargetTexture->GetSurfaceWidth() != BrushTargetTextureWidth || TextureData->BrushRenderTargetTexture->GetSurfaceHeight() != BrushTargetTextureHeight)
796       Записывает в TextureData->BrushRenderTargetTexture значение nullptr
797       Записывает в TextureData->BrushRenderTargetTexture значение NewObject<UTextureRenderTarget2D>(GetTransientPackage(), NAME_None, RF_Transient)
798       Объявляет — const bool bForceLinearGamma = true;
799       Записывает в TextureData->BrushRenderTargetTexture->ClearColor значение FLinearColor::Black
800       Записывает в TextureData->BrushRenderTargetTexture->bNeedsTwoCopies значение true
801       Вызывает TextureData->BrushRenderTargetTexture->InitCustomFormat(BrushTargetTextureWidth, BrushTargetTextureHeight, PF_A16B16G16R16, bForceLinearGamma)
802       Вызывает TextureData->BrushRenderTargetTexture->UpdateResourceImmediate()
803       Записывает в TextureData->BrushRenderTargetTexture->AddressX значение TextureData->PaintRenderTargetTexture->AddressX
804       Записывает в TextureData->BrushRenderTargetTexture->AddressY значение TextureData->PaintRenderTargetTexture->AddressY
807     Если (TextureProperties->bEnableSeamPainting)
810       Если (TextureData->BrushMaskRenderTargetTexture == nullptr || TextureData->BrushMaskRenderTargetTexture->GetSurfaceWidth() != BrushTargetTextureWidth || TextureData->BrushMaskRenderTargetTexture->GetSurfaceHeight() != BrushTargetTextureHeight)
814         Записывает в TextureData->BrushMaskRenderTargetTexture значение nullptr
815         Записывает в TextureData->BrushMaskRenderTargetTexture значение NewObject<UTextureRenderTarget2D>(GetTransientPackage(), NAME_None, RF_Transient)
816         Объявляет — const bool bForceLinearGamma = true;
817         Записывает в TextureData->BrushMaskRenderTargetTexture->ClearColor значение FLinearColor::Black
818         Записывает в TextureData->BrushMaskRenderTargetTexture->bNeedsTwoCopies значение true
819         Вызывает TextureData->BrushMaskRenderTargetTexture->InitCustomFormat(BrushTargetTextureWidth, BrushTargetTextureHeight, PF_G8, bForceLinearGamma)
820         Вызывает TextureData->BrushMaskRenderTargetTexture->UpdateResourceImmediate()
821         Записывает в TextureData->BrushMaskRenderTargetTexture->AddressX значение TextureData->PaintRenderTargetTexture->AddressX
822         Записывает в TextureData->BrushMaskRenderTargetTexture->AddressY значение TextureData->PaintRenderTargetTexture->AddressY
826       Если (TextureData->SeamMaskRenderTargetTexture == nullptr || TextureData->SeamMaskRenderTargetTexture->GetSurfaceWidth() != TextureWidth || TextureData->SeamMaskRenderTargetTexture->GetSurfaceHeight() != TextureHeight)
830         Записывает в TextureData->SeamMaskRenderTargetTexture значение nullptr
831         Записывает в TextureData->SeamMaskRenderTargetTexture значение NewObject<UTextureRenderTarget2D>(GetTransientPackage(), NAME_None, RF_Transient)
832         Объявляет — const bool bForceLinearGamma = true;
833         Записывает в TextureData->SeamMaskRenderTargetTexture->ClearColor значение FLinearColor::Black
834         Записывает в TextureData->SeamMaskRenderTargetTexture->bNeedsTwoCopies значение true
835         Вызывает TextureData->SeamMaskRenderTargetTexture->InitCustomFormat(BrushTargetTextureWidth, BrushTargetTextureHeight, PF_G8, bForceLinearGamma)
836         Вызывает TextureData->SeamMaskRenderTargetTexture->UpdateResourceImmediate()
837         Записывает в TextureData->SeamMaskRenderTargetTexture->AddressX значение TextureData->PaintRenderTargetTexture->AddressX
838         Записывает в TextureData->SeamMaskRenderTargetTexture->AddressY значение TextureData->PaintRenderTargetTexture->AddressY
839         Записывает в TextureData->SeamMaskComponent значение nullptr
843     Записывает в bStartedPainting значение true
844     Объявляет — UTexture2D* Texture2DPaintBrush = TextureProperties->PaintBrush;
845     Если (Texture2DPaintBrush)
847       Объявляет — const int32 PaintBrushTextureWidth = Texture2DPaintBrush->Source.GetSizeX();
848       Объявляет — const int32 PaintBrushTextureHeight = Texture2DPaintBrush->Source.GetSizeY();
849       Если (TextureData->PaintBrushRenderTargetTexture == nullptr || TextureData->PaintBrushRenderTargetTexture->GetSurfaceWidth() != PaintBrushTextureWidth || TextureData->PaintBrushRenderTargetTexture->GetSurfaceHeight() != PaintBrushTextureHeight)
853         Записывает в TextureData->PaintBrushRenderTargetTexture значение nullptr
854         Записывает в TextureData->PaintBrushRenderTargetTexture значение NewObject<UTextureRenderTarget2D>(GetTransientPackage(), NAME_None, RF_Transient)
855         Записывает в TextureData->PaintBrushRenderTargetTexture->bNeedsTwoCopies значение true
856         Объявляет — const bool bForceLinearGamma = true;
857         Записывает в TextureData->PaintBrushRenderTargetTexture->ClearColor значение FLinearColor::Black
858         Вызывает TextureData->PaintBrushRenderTargetTexture->InitCustomFormat(PaintBrushTextureWidth, PaintBrushTextureHeight, PF_A16B16G16R16, bForceLinearGamma)
859         Вызывает TextureData->PaintBrushRenderTargetTexture->UpdateResourceImmediate()
861       Записывает в TextureData->PaintBrushRenderTargetTexture->AddressX значение Texture2DPaintBrush->AddressX
862       Записывает в TextureData->PaintBrushRenderTargetTexture->AddressY значение Texture2DPaintBrush->AddressY
864     Иначе
866       Записывает в TextureData->PaintBrushRenderTargetTexture значение nullptr
869     Вызывает check(Texture2D != nullptr)
870     Записывает в PaintingTexture2D значение Texture2D
873   Операция — MaterialIndex++
874   Записывает в MaterialToCheck значение InMeshComponent->GetMaterial(MaterialIndex)
877 Если (bIsSourceTextureStreamedIn && bStartedPainting)
879   Вызывает check(Texture2D != nullptr)
880   Записывает в PaintingTexture2D значение Texture2D
882   Если (TextureProperties->PaintBrush != nullptr && TextureData->PaintBrushRenderTargetTexture != nullptr)
884     Вызывает UTexturePaintToolset::SetupInitialRenderTargetData(TextureProperties->PaintBrush, TextureData->PaintBrushRenderTargetTexture)
890 Записывает в bRequiresRuntimeVirtualTextureUpdates значение false
891 Объявляет — FObjectCacheContextScope ObjectCacheScope;
892 Перебор — for (UMaterialInterface* Material : ObjectCacheScope.GetContext().GetMaterialsAffectedByTexture(Texture2D))
894   Обновляет bRequiresRuntimeVirtualTextureUpdates операцией |= с Material->WritesToRuntimeVirtualTexture()
```

<a id="sym-475607"></a>

## UMeshTexturePaintingTool::PaintTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 899 · function

```
void UMeshTexturePaintingTool::PaintTexture(FMeshPaintParameters & InParams,int32 UVChannel,TArray<FTexturePaintTriangleInfo> & InInfluencedTriangles,UMeshComponent * MeshComponent,const IMeshPaintComponentAdapter & GeometryInfo,FMeshPaintParameters * LastParams)
```

AST · строки 899–1246

```
902 Если (InInfluencedTriangles.Num() <= 0)
904   Завершает вызов без значения
907 Вызывает check(GEditor && GEditor->GetEditorWorldContext().World())
908 Объявляет — const auto FeatureLevel = GEditor->GetEditorWorldContext().World()->GetFeatureLevel();
910 Объявляет — FPaintTexture2DData* TextureData = GetPaintTargetData(PaintingTexture2D);
911 Вызывает check(TextureData != nullptr && TextureData->PaintRenderTargetTexture != nullptr)
915 Вызывает check(TextureData->BrushRenderTargetTexture != nullptr)
916 Вызывает UTexturePaintToolset::CopyTextureToRenderTargetTexture(TextureData->PaintRenderTargetTexture, TextureData->BrushRenderTargetTexture, FeatureLevel)
919 Объявляет — const bool bEnableSeamPainting = TextureProperties->bEnableSeamPainting;
920 Объявляет — const FMatrix WorldToBrushMatrix = InParams.InverseBrushToWorldMatrix;
925 Объявляет — FTextureRenderTargetResource* BrushRenderTargetResource = TextureData->BrushRenderTargetTexture->GameThread_GetRenderTargetResource();
926 Вызывает check(BrushRenderTargetResource != nullptr)
929 Объявляет — FCanvas BrushPaintCanvas(BrushRenderTargetResource, nullptr, FGameTime(), FeatureLevel);
932 Объявляет — TRefCountPtr< FMeshPaintBatchedElementParameters > MeshPaintBatchedElementParameters(new FMeshPaintBatchedElementParameters());
934 Записывает в MeshPaintBatchedElementParameters->ShaderParams.PaintBrushTexture значение TextureData->PaintBrushRenderTargetTexture
935 Если (LastParams)
937   Записывает в MeshPaintBatchedElementParameters->ShaderParams.PaintBrushDirectionVector значение InParams.BrushPosition2D - LastParams->BrushPosition2D
938   Записывает в MeshPaintBatchedElementParameters->ShaderParams.bRotateBrushTowardsDirection значение TextureProperties->bRotateBrushTowardsDirection
940 Иначе
942   Записывает в MeshPaintBatchedElementParameters->ShaderParams.PaintBrushDirectionVector значение FVector2f(0.0f, 0.0f)
943   Записывает в MeshPaintBatchedElementParameters->ShaderParams.bRotateBrushTowardsDirection значение false
945 Записывает в MeshPaintBatchedElementParameters->ShaderParams.PaintBrushRotationOffset значение TextureProperties->PaintBrushRotationOffset
946 Записывает в MeshPaintBatchedElementParameters->ShaderParams.bUseFillBucket значение InParams.bUseFillBucket
947 Записывает в MeshPaintBatchedElementParameters->ShaderParams.CloneTexture значение TextureData->BrushRenderTargetTexture
948 Записывает в MeshPaintBatchedElementParameters->ShaderParams.WorldToBrushMatrix значение WorldToBrushMatrix
949 Записывает в MeshPaintBatchedElementParameters->ShaderParams.BrushRadius значение InParams.InnerBrushRadius + InParams.BrushRadialFalloffRange
950 Записывает в MeshPaintBatchedElementParameters->ShaderParams.BrushRadialFalloffRange значение InParams.BrushRadialFalloffRange
951 Записывает в MeshPaintBatchedElementParameters->ShaderParams.BrushDepth значение InParams.InnerBrushDepth + InParams.BrushDepthFalloffRange
952 Записывает в MeshPaintBatchedElementParameters->ShaderParams.BrushDepthFalloffRange значение InParams.BrushDepthFalloffRange
953 Записывает в MeshPaintBatchedElementParameters->ShaderParams.BrushStrength значение InParams.BrushStrength
954 Записывает в MeshPaintBatchedElementParameters->ShaderParams.BrushColor значение InParams.BrushColor
955 Записывает в MeshPaintBatchedElementParameters->ShaderParams.RedChannelFlag значение InParams.bWriteRed
956 Записывает в MeshPaintBatchedElementParameters->ShaderParams.GreenChannelFlag значение InParams.bWriteGreen
957 Записывает в MeshPaintBatchedElementParameters->ShaderParams.BlueChannelFlag значение InParams.bWriteBlue
958 Записывает в MeshPaintBatchedElementParameters->ShaderParams.AlphaChannelFlag значение InParams.bWriteAlpha
959 Записывает в MeshPaintBatchedElementParameters->ShaderParams.GenerateMaskFlag значение false
962 Объявляет — FBatchedElements* BrushPaintBatchedElements = BrushPaintCanvas.GetBatchedElements(FCanvas::ET_Triangle, MeshPaintBatchedElementParameters, nullptr, SE_BLEND_Opaque);
963 Вызывает BrushPaintBatchedElements->AddReserveVertices(InInfluencedTriangles.Num() * 3)
964 Вызывает BrushPaintBatchedElements->AddReserveTriangles(InInfluencedTriangles.Num(), nullptr, SE_BLEND_Opaque)
966 Объявляет — FHitProxyId BrushPaintHitProxyId = BrushPaintCanvas.GetHitProxyId();
968 Объявляет — TSharedPtr<FCanvas> BrushMaskCanvas;
969 Объявляет — TRefCountPtr< FMeshPaintBatchedElementParameters > MeshPaintMaskBatchedElementParameters;
970 Объявляет — FBatchedElements* BrushMaskBatchedElements = nullptr;
971 Объявляет — FHitProxyId BrushMaskHitProxyId;
972 Объявляет — FTextureRenderTargetResource* BrushMaskRenderTargetResource = nullptr;
974 Если (bEnableSeamPainting)
976   Записывает в BrushMaskRenderTargetResource значение TextureData->BrushMaskRenderTargetTexture->GameThread_GetRenderTargetResource()
977   Вызывает check(BrushMaskRenderTargetResource != nullptr)
980   Записывает в BrushMaskCanvas значение TSharedPtr<FCanvas>(new FCanvas(BrushMaskRenderTargetResource, nullptr, FGameTime(), FeatureLevel))
981   Вызывает BrushMaskCanvas->Clear(FLinearColor::Black)
984   Записывает в MeshPaintMaskBatchedElementParameters значение TRefCountPtr< FMeshPaintBatchedElementParameters >(new FMeshPaintBatchedElementParameters())
986   Записывает в MeshPaintMaskBatchedElementParameters->ShaderParams.PaintBrushTexture значение TextureData->PaintBrushRenderTargetTexture
987   Если (LastParams)
989     Записывает в MeshPaintMaskBatchedElementParameters->ShaderParams.PaintBrushDirectionVector значение InParams.BrushPosition2D - LastParams->BrushPosition2D
990     Записывает в MeshPaintMaskBatchedElementParameters->ShaderParams.bRotateBrushTowardsDirection значение TextureProperties->bRotateBrushTowardsDirection
992   Иначе
994     Записывает в MeshPaintMaskBatchedElementParameters->ShaderParams.PaintBrushDirectionVector значение FVector2f(0.0f, 0.0f)
995     Записывает в MeshPaintMaskBatchedElementParameters->ShaderParams.bRotateBrushTowardsDirection значение false
997   Записывает в MeshPaintMaskBatchedElementParameters->ShaderParams.PaintBrushRotationOffset значение TextureProperties->PaintBrushRotationOffset
998   Записывает в MeshPaintMaskBatchedElementParameters->ShaderParams.bUseFillBucket значение InParams.bUseFillBucket
999   Записывает в MeshPaintMaskBatchedElementParameters->ShaderParams.CloneTexture значение TextureData->PaintRenderTargetTexture
1000   Записывает в MeshPaintMaskBatchedElementParameters->ShaderParams.WorldToBrushMatrix значение WorldToBrushMatrix
1001   Записывает в MeshPaintMaskBatchedElementParameters->ShaderParams.BrushRadius значение InParams.InnerBrushRadius + InParams.BrushRadialFalloffRange
1002   Записывает в MeshPaintMaskBatchedElementParameters->ShaderParams.BrushRadialFalloffRange значение InParams.BrushRadialFalloffRange
1003   Записывает в MeshPaintMaskBatchedElementParameters->ShaderParams.BrushDepth значение InParams.InnerBrushDepth + InParams.BrushDepthFalloffRange
1004   Записывает в MeshPaintMaskBatchedElementParameters->ShaderParams.BrushDepthFalloffRange значение InParams.BrushDepthFalloffRange
1005   Записывает в MeshPaintMaskBatchedElementParameters->ShaderParams.BrushStrength значение InParams.BrushStrength
1006   Записывает в MeshPaintMaskBatchedElementParameters->ShaderParams.BrushColor значение InParams.BrushColor
1007   Записывает в MeshPaintMaskBatchedElementParameters->ShaderParams.RedChannelFlag значение InParams.bWriteRed
1008   Записывает в MeshPaintMaskBatchedElementParameters->ShaderParams.GreenChannelFlag значение InParams.bWriteGreen
1009   Записывает в MeshPaintMaskBatchedElementParameters->ShaderParams.BlueChannelFlag значение InParams.bWriteBlue
1010   Записывает в MeshPaintMaskBatchedElementParameters->ShaderParams.AlphaChannelFlag значение InParams.bWriteAlpha
1011   Записывает в MeshPaintMaskBatchedElementParameters->ShaderParams.GenerateMaskFlag значение true
1014   Записывает в BrushMaskBatchedElements значение BrushMaskCanvas->GetBatchedElements(FCanvas::ET_Triangle, MeshPaintMaskBatchedElementParameters, nullptr, SE_BLEND_Opaque)
1015   Вызывает BrushMaskBatchedElements->AddReserveVertices(InInfluencedTriangles.Num() * 3)
1016   Вызывает BrushMaskBatchedElements->AddReserveTriangles(InInfluencedTriangles.Num(), nullptr, SE_BLEND_Opaque)
1018   Записывает в BrushMaskHitProxyId значение BrushMaskCanvas->GetHitProxyId()
1022 Цикл — for (int32 CurIndex = 0; CurIndex < InInfluencedTriangles.Num(); ++CurIndex)
1024   Объявляет — FTexturePaintTriangleInfo& CurTriangle = InInfluencedTriangles[CurIndex];
1026   Объявляет — FVector2D UVMin(99999.9f, 99999.9f);
1027   Объявляет — FVector2D UVMax(-99999.9f, -99999.9f);
1030   Цикл — for (int32 TriVertexNum = 0; TriVertexNum < 3; ++TriVertexNum)
1033     Объявляет — float U = CurTriangle.TriUVs[TriVertexNum].X;
1034     Объявляет — float V = CurTriangle.TriUVs[TriVertexNum].Y;
1036     Если (U < UVMin.X)
1038       Записывает в UVMin.X значение U
1040     Если (U > UVMax.X)
1042       Записывает в UVMax.X значение U
1044     Если (V < UVMin.Y)
1046       Записывает в UVMin.Y значение V
1048     Если (V > UVMax.Y)
1050       Записывает в UVMax.Y значение V
1055   Объявляет — FVector2D UVOffset(0.0f, 0.0f);
1056   Если (UVMax.X > 1.0f)
1058     Записывает в UVOffset.X значение -FMath::FloorToFloat(UVMin.X)
1060   Иначе
1060     Если (UVMin.X < 0.0f)
1062       Записывает в UVOffset.X значение 1.0f + FMath::FloorToFloat(-UVMax.X)
1065   Если (UVMax.Y > 1.0f)
1067     Записывает в UVOffset.Y значение -FMath::FloorToFloat(UVMin.Y)
1069   Иначе
1069     Если (UVMin.Y < 0.0f)
1071       Записывает в UVOffset.Y значение 1.0f + FMath::FloorToFloat(-UVMax.Y)
1078   Цикл — for (int32 TriVertexNum = 0; TriVertexNum < 3; ++TriVertexNum)
1080     Обновляет CurTriangle.TriUVs[TriVertexNum].X операцией += с UVOffset.X
1081     Обновляет CurTriangle.TriUVs[TriVertexNum].Y операцией += с UVOffset.Y
1085     Записывает в CurTriangle.TrianglePoints[TriVertexNum].X значение CurTriangle.TriUVs[TriVertexNum].X * TextureData->PaintRenderTargetTexture->GetSurfaceWidth()
1086     Записывает в CurTriangle.TrianglePoints[TriVertexNum].Y значение CurTriangle.TriUVs[TriVertexNum].Y * TextureData->PaintRenderTargetTexture->GetSurfaceHeight()
1090   Объявляет — FVector4 Vert0(CurTriangle.TrianglePoints[0].X, CurTriangle.TrianglePoints[0].Y, 0, 1);
1091   Объявляет — FVector4 Vert1(CurTriangle.TrianglePoints[1].X, CurTriangle.TrianglePoints[1].Y, 0, 1);
1092   Объявляет — FVector4 Vert2(CurTriangle.TrianglePoints[2].X, CurTriangle.TrianglePoints[2].Y, 0, 1);
1095   Объявляет — FLinearColor Col0(CurTriangle.TriVertices[0].X, CurTriangle.TriVertices[0].Y, CurTriangle.TriVertices[0].Z);
1096   Объявляет — FLinearColor Col1(CurTriangle.TriVertices[1].X, CurTriangle.TriVertices[1].Y, CurTriangle.TriVertices[1].Z);
1097   Объявляет — FLinearColor Col2(CurTriangle.TriVertices[2].X, CurTriangle.TriVertices[2].Y, CurTriangle.TriVertices[2].Z);
1101   Объявляет — int32 V0 = BrushPaintBatchedElements->AddVertex(Vert0, CurTriangle.TriUVs[0], Col0, BrushPaintHitProxyId);
1102   Объявляет — int32 V1 = BrushPaintBatchedElements->AddVertex(Vert1, CurTriangle.TriUVs[1], Col1, BrushPaintHitProxyId);
1103   Объявляет — int32 V2 = BrushPaintBatchedElements->AddVertex(Vert2, CurTriangle.TriUVs[2], Col2, BrushPaintHitProxyId);
1105   Вызывает BrushPaintBatchedElements->AddTriangle(V0, V1, V2, MeshPaintBatchedElementParameters, SE_BLEND_Opaque)
1109   Если (bEnableSeamPainting)
1111     Объявляет — int32 V0 = BrushMaskBatchedElements->AddVertex(Vert0, CurTriangle.TriUVs[0], Col0, BrushMaskHitProxyId);
1112     Объявляет — int32 V1 = BrushMaskBatchedElements->AddVertex(Vert1, CurTriangle.TriUVs[1], Col1, BrushMaskHitProxyId);
1113     Объявляет — int32 V2 = BrushMaskBatchedElements->AddVertex(Vert2, CurTriangle.TriUVs[2], Col2, BrushMaskHitProxyId);
1115     Вызывает BrushMaskBatchedElements->AddTriangle(V0, V1, V2, MeshPaintMaskBatchedElementParameters, SE_BLEND_Opaque)
1121 Вызывает BrushPaintCanvas.Flush_GameThread(true)
1123 Записывает в TextureData->bIsPaintingTexture2DModified значение true
1124 Вызывает TextureData->PaintedComponents.AddUnique(MeshComponent)
1127 Вызывает ENQUEUE_RENDER_COMMAND(UpdateMeshPaintRTCommand1)( [BrushRenderTargetResource](FRHICommandListImmediate& RHICmdList) { TransitionAndCopyTexture(RHICmdList, BrushRenderTargetResource->GetRenderTargetTexture(), BrushRenderTargetResource->TextureRHI, {}); })
1133 Если (bEnableSeamPainting)
1135   Вызывает BrushMaskCanvas->Flush_GameThread(true)
1137   Вызывает ENQUEUE_RENDER_COMMAND(UpdateMeshPaintRTCommand2)( [BrushMaskRenderTargetResource](FRHICommandListImmediate& RHICmdList) { TransitionAndCopyTexture(RHICmdList, BrushMaskRenderTargetResource->GetRenderTargetTexture(), BrushMaskRenderTargetResource->TextureRHI, {}); })
1144 Если (!bEnableSeamPainting)
1147   Вызывает UTexturePaintToolset::CopyTextureToRenderTargetTexture(TextureData->BrushRenderTargetTexture, TextureData->PaintRenderTargetTexture, FeatureLevel)
1149 Иначе
1152   Объявляет — const float MinU = 0.0f;
1153   Объявляет — const float MinV = 0.0f;
1154   Объявляет — const float MaxU = 1.0f;
1155   Объявляет — const float MaxV = 1.0f;
1156   Объявляет — const float MinX = 0.0f;
1157   Объявляет — const float MinY = 0.0f;
1158   Объявляет — const float MaxX = TextureData->PaintRenderTargetTexture->GetSurfaceWidth();
1159   Объявляет — const float MaxY = TextureData->PaintRenderTargetTexture->GetSurfaceHeight();
1161   Если (TextureData->SeamMaskComponent != MeshComponent)
1166     Вызывает UTexturePaintToolset::GenerateSeamMask(MeshComponent, UVChannel, TextureData->SeamMaskRenderTargetTexture, TextureData->PaintingTexture2D, TextureData->PaintRenderTargetTexture)
1167     Записывает в TextureData->SeamMaskComponent значение MeshComponent
1170   Объявляет — FTextureRenderTargetResource* RenderTargetResource = TextureData->PaintRenderTargetTexture->GameThread_GetRenderTargetResource();
1171   Вызывает check(RenderTargetResource != nullptr)
1175   Объявляет — FCanvas Canvas3(RenderTargetResource, nullptr, FGameTime(), FeatureLevel);
1177   Объявляет — TRefCountPtr< FMeshPaintDilateBatchedElementParameters > MeshPaintDilateBatchedElementParameters(new FMeshPaintDilateBatchedElementParameters());
1179   Записывает в MeshPaintDilateBatchedElementParameters->ShaderParams.Texture0 значение TextureData->BrushRenderTargetTexture
1180   Записывает в MeshPaintDilateBatchedElementParameters->ShaderParams.Texture1 значение TextureData->SeamMaskRenderTargetTexture
1181   Записывает в MeshPaintDilateBatchedElementParameters->ShaderParams.Texture2 значение TextureData->BrushMaskRenderTargetTexture
1182   Записывает в MeshPaintDilateBatchedElementParameters->ShaderParams.WidthPixelOffset значение (float)(1.0f / TextureData->PaintRenderTargetTexture->GetSurfaceWidth())
1183   Записывает в MeshPaintDilateBatchedElementParameters->ShaderParams.HeightPixelOffset значение (float)(1.0f / TextureData->PaintRenderTargetTexture->GetSurfaceHeight())
1187   Объявляет — TArray< FCanvasUVTri > TriangleList;
1188   Объявляет — FCanvasUVTri SingleTri;
1189   Записывает в SingleTri.V0_Pos значение FVector2D(MinX, MinY)
1190   Записывает в SingleTri.V0_UV значение FVector2D(MinU, MinV)
1191   Записывает в SingleTri.V0_Color значение FLinearColor::White
1193   Записывает в SingleTri.V1_Pos значение FVector2D(MaxX, MinY)
1194   Записывает в SingleTri.V1_UV значение FVector2D(MaxU, MinV)
1195   Записывает в SingleTri.V1_Color значение FLinearColor::White
1197   Записывает в SingleTri.V2_Pos значение FVector2D(MaxX, MaxY)
1198   Записывает в SingleTri.V2_UV значение FVector2D(MaxU, MaxV)
1199   Записывает в SingleTri.V2_Color значение FLinearColor::White
1200   Вызывает TriangleList.Add(SingleTri)
1202   Записывает в SingleTri.V0_Pos значение FVector2D(MaxX, MaxY)
1203   Записывает в SingleTri.V0_UV значение FVector2D(MaxU, MaxV)
1204   Записывает в SingleTri.V0_Color значение FLinearColor::White
1206   Записывает в SingleTri.V1_Pos значение FVector2D(MinX, MaxY)
1207   Записывает в SingleTri.V1_UV значение FVector2D(MinU, MaxV)
1208   Записывает в SingleTri.V1_Color значение FLinearColor::White
1210   Записывает в SingleTri.V2_Pos значение FVector2D(MinX, MinY)
1211   Записывает в SingleTri.V2_UV значение FVector2D(MinU, MinV)
1212   Записывает в SingleTri.V2_Color значение FLinearColor::White
1213   Вызывает TriangleList.Add(SingleTri)
1215   Объявляет — FCanvasTriangleItem TriItemList(TriangleList, nullptr);
1216   Записывает в TriItemList.BatchedElementParameters значение MeshPaintDilateBatchedElementParameters
1217   Записывает в TriItemList.BlendMode значение SE_BLEND_Opaque
1218   Вызывает Canvas3.DrawItem(TriItemList)
1221   Вызывает Canvas3.Flush_GameThread(true)
1224   Вызывает ENQUEUE_RENDER_COMMAND(UpdateMeshPaintRTCommand3)( [RenderTargetResource](FRHICommandListImmediate& RHICmdList) { TransitionAndCopyTexture(RHICmdList, RenderTargetResource->GetRenderTargetTexture(), RenderTargetResource->TextureRHI, {}); })
1232 Если (TextureData->PaintRenderTargetTextureAdapter)
1234   Вызывает TextureData->PaintRenderTargetTextureAdapter->Flush(FBox2f(FVector2f(0, 0), FVector2f(1, 1)))
1238 Если (bRequiresRuntimeVirtualTextureUpdates)
1240   Объявляет — FBoxSphereBounds BrushBounds(FSphere(InParams.BrushPosition, InParams.InnerBrushRadius + InParams.BrushRadialFalloffRange));
1241   Цикл — for (TObjectIterator<URuntimeVirtualTextureComponent> It(RF_ClassDefaultObject, true, EInternalObjectFlags::Garbage); It; ++It)
1243     Вызывает It->Invalidate(BrushBounds, EVTInvalidatePriority::High)
```

<a id="sym-475608"></a>

## UMeshTexturePaintingTool::PaintTexture::__anon0444dfbd0102

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1129 · function

```
UMeshTexturePaintingTool::PaintTexture::__anon0444dfbd0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1129–1131

```
1128 Захват лямбды — [BrushRenderTargetResource]
1130 Вызывает TransitionAndCopyTexture(RHICmdList, BrushRenderTargetResource->GetRenderTargetTexture(), BrushRenderTargetResource->TextureRHI, {})
```

<a id="sym-475609"></a>

## UMeshTexturePaintingTool::PaintTexture::__anon0444dfbd0202

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1139 · function

```
UMeshTexturePaintingTool::PaintTexture::__anon0444dfbd0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1139–1141

```
1138 Захват лямбды — [BrushMaskRenderTargetResource]
1140 Вызывает TransitionAndCopyTexture(RHICmdList, BrushMaskRenderTargetResource->GetRenderTargetTexture(), BrushMaskRenderTargetResource->TextureRHI, {})
```

<a id="sym-475610"></a>

## UMeshTexturePaintingTool::PaintTexture::__anon0444dfbd0302

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1226 · function

```
UMeshTexturePaintingTool::PaintTexture::__anon0444dfbd0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1226–1228

```
1225 Захват лямбды — [RenderTargetResource]
1227 Вызывает TransitionAndCopyTexture(RHICmdList, RenderTargetResource->GetRenderTargetTexture(), RenderTargetResource->TextureRHI, {})
```

<a id="sym-475611"></a>

## UMeshTexturePaintingTool::FinishPaintingTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1249 · function

```
void UMeshTexturePaintingTool::FinishPaintingTexture()
```

AST · строки 1249–1298

```
1251 Если (FPaintTexture2DData* TextureData = GetPaintTargetData(PaintingTexture2D))
1254   Если (TextureData->bIsPaintingTexture2DModified == true)
1256     Объявляет — const int32 TexWidth = TextureData->PaintRenderTargetTexture->SizeX;
1257     Объявляет — const int32 TexHeight = TextureData->PaintRenderTargetTexture->SizeY;
1258     Объявляет — TArray< FColor > TexturePixels;
1259     Вызывает TexturePixels.AddUninitialized(TexWidth * TexHeight)
1263     Вызывает FlushRenderingCommands()
1267     Объявляет — FTextureRenderTargetResource* RenderTargetResource = TextureData->PaintRenderTargetTexture->GameThread_GetRenderTargetResource();
1268     Вызывает check(RenderTargetResource != nullptr)
1270     Объявляет — FReadSurfaceDataFlags Flags;
1271     Вызывает Flags.SetLinearToGamma(PaintingTexture2D->SRGB)
1272     Вызывает RenderTargetResource->ReadPixels(TexturePixels, Flags)
1275     Вызывает TextureData->PaintingTexture2D->SetFlags(RF_Transactional)
1276     Вызывает TextureData->PaintingTexture2D->PreEditChange(nullptr)
1279     Объявляет — FImageView ImageView(TexturePixels.GetData(), TexWidth, TexHeight, EGammaSpace::sRGB);
1280     Вызывает TextureData->PaintingTexture2D->Source.Init(ImageView)
1282     Записывает в TextureData->PaintingTexture2D->bHasBeenPaintedInEditor значение true
1285     Вызывает TextureData->PaintingTexture2D->PostEditChange()
1287     Записывает в TextureData->bIsPaintingTexture2DModified значение false
1289     Перебор — for (UMeshComponent* PaintedComponent : TextureData->PaintedComponents)
1291       Вызывает OnPaintingFinishedDelegate.ExecuteIfBound(PaintedComponent)
1293     Вызывает TextureData->PaintedComponents.Reset()
1297 Записывает в PaintingTexture2D значение nullptr
```

<a id="sym-475612"></a>

## UMeshTexturePaintingTool::ClearAllTextureOverrides

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1300 · function

```
void UMeshTexturePaintingTool::ClearAllTextureOverrides(FMaterialUpdateContext & MaterialUpdateContext)
```

AST · строки 1300–1320

```
1302 Если (UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>())
1305   Цикл — for (decltype(PaintTargetData)::TIterator It(PaintTargetData); It; ++It)
1307     Объявляет — FPaintTexture2DData* TextureData = &It.Value();
1309     Перебор — for (UMeshComponent* MeshComponent : TextureData->TextureOverrideComponents)
1311       Если (TSharedPtr<IMeshPaintComponentAdapter> PaintAdapter = MeshPaintingSubsystem->GetAdapterForComponent(MeshComponent))
1313         Вызывает PaintAdapter->ApplyOrRemoveTextureOverride(TextureData->PaintingTexture2D, nullptr, MaterialUpdateContext)
1317     Вызывает TextureData->TextureOverrideComponents.Empty()
```

<a id="sym-475613"></a>

## UMeshTexturePaintingTool::SetAllTextureOverrides

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1322 · function

```
void UMeshTexturePaintingTool::SetAllTextureOverrides(FMaterialUpdateContext & MaterialUpdateContext)
```

AST · строки 1322–1408

```
1324 Объявляет — UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>();
1325 Объявляет — TArray<UMeshComponent*> SelectedMeshComponents = MeshPaintingSubsystem->GetSelectedMeshComponents();
1327 Перебор — for (FPaintableTexture const& PaintableTexture : PaintableTextures)
1330   Объявляет — TArray<UMeshComponent*, TInlineAllocator<8>> PaintableMeshComponents;
1331   Перебор — for (UMeshComponent* MeshComponent : SelectedMeshComponents)
1333     Если (CanPaintTextureToComponent(PaintableTexture.Texture, MeshComponent))
1335       Объявляет — TSharedPtr<IMeshPaintComponentAdapter> MeshAdapter = MeshPaintingSubsystem->GetAdapterForComponent(MeshComponent);
1336       Если (IsMeshAdapterSupported(MeshAdapter))
1338         Вызывает PaintableMeshComponents.Add(MeshComponent)
1343   Если (PaintableMeshComponents.Num() == 0)
1345     Переходит к следующей итерации — continue;
1348   Объявляет — UTexture2D* Texture2D = Cast<UTexture2D>(PaintableTexture.Texture);
1349   Если (Texture2D == nullptr)
1351     Переходит к следующей итерации — continue;
1354   Вызывает Texture2D->BlockOnAnyAsyncBuild()
1357   Объявляет — FPaintTexture2DData* TextureData = AddPaintTargetData(Texture2D);
1359   Объявляет — const int32 TextureWidth = Texture2D->Source.GetSizeX();
1360   Объявляет — const int32 TextureHeight = Texture2D->Source.GetSizeY();
1362   Если (TextureData->PaintRenderTargetTexture == nullptr || TextureData->PaintRenderTargetTexture->GetSurfaceWidth() != TextureWidth || TextureData->PaintRenderTargetTexture->GetSurfaceHeight() != TextureHeight)
1366     Записывает в TextureData->PaintRenderTargetTexture значение NewObject<UTextureRenderTarget2D>(GetTransientPackage(), NAME_None, RF_Transient)
1367     Записывает в TextureData->PaintRenderTargetTexture->bNeedsTwoCopies значение true
1368     Объявляет — const bool bForceLinearGamma = true;
1369     Вызывает TextureData->PaintRenderTargetTexture->InitCustomFormat(TextureWidth, TextureHeight, PF_A16B16G16R16, bForceLinearGamma)
1370     Вызывает TextureData->PaintRenderTargetTexture->UpdateResourceImmediate()
1372     Записывает в TextureData->PaintRenderTargetTextureAdapter значение nullptr
1373     Если (TextureData->PaintingTexture2D->IsCurrentlyVirtualTextured())
1376       Объявляет — FVirtualTextureBuildSettings VirtualTextureBuildSettings;
1377       Вызывает TextureData->PaintingTexture2D->GetVirtualTextureBuildSettings(VirtualTextureBuildSettings)
1379       Записывает в TextureData->PaintRenderTargetTextureAdapter значение NewObject<UVirtualTextureAdapter>(GetTransientPackage(), NAME_None, RF_Transient)
1380       Записывает в TextureData->PaintRenderTargetTextureAdapter->Texture значение TextureData->PaintRenderTargetTexture
1381       Записывает в TextureData->PaintRenderTargetTextureAdapter->OverrideWithTextureFormat значение Texture2D
1382       Записывает в TextureData->PaintRenderTargetTextureAdapter->bUseDefaultTileSizes значение false
1383       Записывает в TextureData->PaintRenderTargetTextureAdapter->TileSize значение VirtualTextureBuildSettings.TileSize
1384       Записывает в TextureData->PaintRenderTargetTextureAdapter->TileBorderSize значение VirtualTextureBuildSettings.TileBorderSize
1385       Вызывает TextureData->PaintRenderTargetTextureAdapter->UpdateResource()
1389   Записывает в TextureData->PaintRenderTargetTexture->AddressX значение Texture2D->AddressX
1390   Записывает в TextureData->PaintRenderTargetTexture->AddressY значение Texture2D->AddressY
1393   Вызывает UTexturePaintToolset::SetupInitialRenderTargetData(TextureData->PaintingTexture2D, TextureData->PaintRenderTargetTexture)
1396   Если (TextureData->PaintRenderTargetTextureAdapter)
1398     Вызывает TextureData->PaintRenderTargetTextureAdapter->Flush(FBox2f(FVector2f(0, 0), FVector2f(1, 1)))
1402   Перебор — for (UMeshComponent* MeshComponent : PaintableMeshComponents)
1404     Объявляет — TSharedPtr<IMeshPaintComponentAdapter> MeshAdapter = MeshPaintingSubsystem->GetAdapterForComponent(MeshComponent);
1405     Вызывает AddTextureOverrideToComponent(*TextureData, MeshComponent, MeshAdapter.Get(), MaterialUpdateContext)
```

<a id="sym-475614"></a>

## UMeshTexturePaintingTool::FloodCurrentPaintTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1410 · function

```
void UMeshTexturePaintingTool::FloodCurrentPaintTexture()
```

Выполняет присваивание bRequestPaintBucketFill из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1410–1413

```
1412 Записывает в bRequestPaintBucketFill значение true
```

<a id="sym-475615"></a>

## UMeshTextureColorPaintingTool::UMeshTextureColorPaintingTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1416 · function

```
UMeshTextureColorPaintingTool::UMeshTextureColorPaintingTool()
```

AST · строки 1416–1419

```
1418 Записывает в PropertyClass значение UMeshTextureColorPaintingToolProperties::StaticClass()
```

<a id="sym-475616"></a>

## UMeshTextureColorPaintingTool::Setup

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1421 · function

```
void UMeshTextureColorPaintingTool::Setup()
```

AST · строки 1421–1443

```
1423 Вызывает Super::Setup()
1424 Записывает в ColorProperties значение Cast<UMeshTextureColorPaintingToolProperties>(BrushProperties)
1426 Если (UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>())
1437   Записывает в MeshPaintDummyTexture значение MeshPaintingSubsystem->CreateMeshPaintTexture(this, 1)
1440 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTextureColorPaintTool", "Paint colors to the Mesh Paint Texture object stored on mesh components."), EToolMessageLevel::UserNotification)
```

<a id="sym-475617"></a>

## UMeshTextureColorPaintingTool::IsMeshAdapterSupported

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1445 · function

```
bool UMeshTextureColorPaintingTool::IsMeshAdapterSupported(TSharedPtr<IMeshPaintComponentAdapter> MeshAdapter) const
```

AST · строки 1445–1448

```
1447 Возвращает MeshAdapter.IsValid() ? MeshAdapter->SupportsTextureColorPaint() : false
```

<a id="sym-475618"></a>

## UMeshTextureColorPaintingTool::GetSelectedPaintTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1450 · function

```
UTexture2D * UMeshTextureColorPaintingTool::GetSelectedPaintTexture(UMeshComponent const * InMeshComponent) const
```

AST · строки 1450–1453

```
1452 Возвращает Cast<UTexture2D>(InMeshComponent->GetMeshPaintTexture())
```

<a id="sym-475619"></a>

## UMeshTextureColorPaintingTool::GetSelectedUVChannel

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1455 · function

```
int32 UMeshTextureColorPaintingTool::GetSelectedUVChannel(UMeshComponent const * InMeshComponent) const
```

AST · строки 1455–1458

```
1457 Возвращает InMeshComponent != nullptr ? InMeshComponent->GetMeshPaintTextureCoordinateIndex() : 0
```

<a id="sym-475620"></a>

## UMeshTextureColorPaintingTool::GetModifiedTexturesToSave

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1460 · function

```
void UMeshTextureColorPaintingTool::GetModifiedTexturesToSave(TArray<UObject * > & OutTexturesToSave) const
```

AST · строки 1460–1469

```
1462 Перебор — for (FPaintableTexture const& PaintableTexture : PaintableTextures)
1464   Если (PaintableTexture.Texture->GetOutermost()->IsDirty())
1466     Вызывает OutTexturesToSave.Add(PaintableTexture.Texture)
```

<a id="sym-475621"></a>

## UMeshTextureColorPaintingTool::CacheTexturePaintData

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1471 · function

```
void UMeshTextureColorPaintingTool::CacheTexturePaintData()
```

AST · строки 1471–1488

```
1473 Объявляет — UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>();
1474 Если (MeshPaintingSubsystem)
1476   Вызывает PaintableTextures.Empty()
1478   Объявляет — TArray<UMeshComponent*> PaintableComponents = MeshPaintingSubsystem->GetPaintableMeshComponents();
1479   Перебор — for (UMeshComponent const* Component : PaintableComponents)
1481     Объявляет — int32 DummyDefaultIndex;
1482     Объявляет — TSharedPtr<IMeshPaintComponentAdapter> Adapter = MeshPaintingSubsystem->GetAdapterForComponent(Component);
1483     Вызывает UTexturePaintToolset::RetrieveTexturesForComponent(Component, Adapter.Get(), DummyDefaultIndex, PaintableTextures)
1486   Вызывает PaintableTextures.RemoveAll([](FPaintableTexture const& PaintableTexture) { return !PaintableTexture.bIsMeshTexture; })
```

<a id="sym-475622"></a>

## UMeshTextureColorPaintingTool::CacheTexturePaintData::__anon0444dfbd0402

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1486 · function

```
UMeshTextureColorPaintingTool::CacheTexturePaintData::__anon0444dfbd0402(FPaintableTexture const& PaintableTexture)
```

Лямбда AST · строки 1486–1486

```
1486 Захват лямбды — []
1486 Возвращает !PaintableTexture.bIsMeshTexture
```

<a id="sym-475623"></a>

## UMeshTextureColorPaintingTool::CanPaintTextureToComponent

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1490 · function

```
bool UMeshTextureColorPaintingTool::CanPaintTextureToComponent(UTexture * InTexture,UMeshComponent const * InMeshComponent) const
```

AST · строки 1490–1493

```
1492 Возвращает InMeshComponent->GetMeshPaintTexture() == InTexture
```

<a id="sym-475624"></a>

## UMeshTextureAssetPaintingTool::UMeshTextureAssetPaintingTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1496 · function

```
UMeshTextureAssetPaintingTool::UMeshTextureAssetPaintingTool()
```

AST · строки 1496–1499

```
1498 Записывает в PropertyClass значение UMeshTextureAssetPaintingToolProperties::StaticClass()
```

<a id="sym-475625"></a>

## UMeshTextureAssetPaintingTool::Setup

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1501 · function

```
void UMeshTextureAssetPaintingTool::Setup()
```

AST · строки 1501–1509

```
1503 Вызывает Super::Setup()
1504 Записывает в AssetProperties значение Cast<UMeshTextureAssetPaintingToolProperties>(BrushProperties)
1506 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTexturePaintTool", "The Texture Weight Painting mode enables you to paint on textures and access available properties while doing so ."), EToolMessageLevel::UserNotification)
```

<a id="sym-475626"></a>

## UMeshTextureAssetPaintingTool::IsMeshAdapterSupported

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1511 · function

```
bool UMeshTextureAssetPaintingTool::IsMeshAdapterSupported(TSharedPtr<IMeshPaintComponentAdapter> MeshAdapter) const
```

AST · строки 1511–1514

```
1513 Возвращает MeshAdapter.IsValid() ? MeshAdapter->SupportsTexturePaint() : false
```

<a id="sym-475627"></a>

## UMeshTextureAssetPaintingTool::GetSelectedPaintTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1516 · function

```
UTexture2D * UMeshTextureAssetPaintingTool::GetSelectedPaintTexture(UMeshComponent const * InMeshComponent) const
```

AST · строки 1516–1519

```
1518 Возвращает AssetProperties->PaintTexture
```

<a id="sym-475628"></a>

## UMeshTextureAssetPaintingTool::GetSelectedUVChannel

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1521 · function

```
int32 UMeshTextureAssetPaintingTool::GetSelectedUVChannel(UMeshComponent const * InMeshComponent) const
```

AST · строки 1521–1524

```
1523 Возвращает AssetProperties->UVChannel
```

<a id="sym-475629"></a>

## UMeshTextureAssetPaintingTool::GetModifiedTexturesToSave

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1526 · function

```
void UMeshTextureAssetPaintingTool::GetModifiedTexturesToSave(TArray<UObject * > & OutTexturesToSave) const
```

AST · строки 1526–1532

```
1528 Если (AssetProperties->PaintTexture != nullptr && AssetProperties->PaintTexture->GetOutermost()->IsDirty())
1530   Вызывает OutTexturesToSave.Add(AssetProperties->PaintTexture)
```

<a id="sym-475630"></a>

## UMeshTextureAssetPaintingTool::ShouldFilterTextureAsset

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1534 · function

```
bool UMeshTextureAssetPaintingTool::ShouldFilterTextureAsset(const FAssetData & AssetData) const
```

AST · строки 1534–1538

```
1536 Объявляет — FSoftObjectPath Path = AssetData.GetSoftObjectPath();
1537 Возвращает !(PaintableTextures.ContainsByPredicate([&Path](const FPaintableTexture& Texture) { return FSoftObjectPath(Texture.Texture) == Path; }))
```

<a id="sym-475631"></a>

## UMeshTextureAssetPaintingTool::ShouldFilterTextureAsset::__anon0444dfbd0502

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1537 · function

```
UMeshTextureAssetPaintingTool::ShouldFilterTextureAsset::__anon0444dfbd0502(const FPaintableTexture& Texture)
```

Лямбда AST · строки 1537–1537

```
1537 Захват лямбды — [&Path]
1537 Возвращает FSoftObjectPath(Texture.Texture) == Path
```

<a id="sym-475632"></a>

## UMeshTextureAssetPaintingTool::OnPropertyModified

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1540 · function

```
void UMeshTextureAssetPaintingTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 1540–1600

```
1542 Вызывает Super::OnPropertyModified(PropertySet, Property)
1545 Объявляет — bool bUpdateTextureOverrides = false;
1547 Объявляет — bool bUpdateCachedTexturePaintData = false;
1549 Если (Property && Property->GetFName() == GET_MEMBER_NAME_CHECKED(UMeshTextureAssetPaintingToolProperties, ChannelSet))
1552   Записывает в bUpdateCachedTexturePaintData значение true
1555 Если (Property && Property->GetFName() == GET_MEMBER_NAME_CHECKED(UMeshTextureAssetPaintingToolProperties, ChannelName))
1557   Объявляет — UTexture2D* ChannelPaintTexture = nullptr;
1558   Если (AssetProperties->ChannelSet)
1560     Если (FMeshPaintChannelDesc const* Channel = AssetProperties->ChannelSet->GetChannelDesc(AssetProperties->ChannelName))
1562       Записывает в ChannelPaintTexture значение Channel->PaintTexture
1566   Обновляет bUpdateTextureOverrides операцией |= с AssetProperties->PaintTexture != ChannelPaintTexture || AssetProperties->UVChannel != 0
1567   Обновляет bUpdateCachedTexturePaintData операцией |= с PaintableTextures.Num() != 1 || PaintableTextures[0].Texture != ChannelPaintTexture
1569   Записывает в AssetProperties->PaintTexture значение ChannelPaintTexture
1570   Записывает в AssetProperties->UVChannel значение 0
1573 Если (Property && Property->GetFName() == GET_MEMBER_NAME_CHECKED(UMeshTextureAssetPaintingToolProperties, PaintTexture))
1576   Перебор — for (FPaintableTexture& PaintableTexture : PaintableTextures)
1578     Если (PaintableTexture.Texture == AssetProperties->PaintTexture)
1580       Записывает в AssetProperties->UVChannel значение PaintableTexture.UVChannelIndex
1581       Выходит из ближайшего цикла или switch — break;
1586   Записывает в bUpdateTextureOverrides значение true
1589 Если (bUpdateTextureOverrides || bUpdateCachedTexturePaintData)
1591   Объявляет — FMaterialUpdateContext MaterialUpdateContext(FMaterialUpdateContext::EOptions::Default|FMaterialUpdateContext::EOptions::SkipRecacheStaticPermutations);
1593   Вызывает ClearAllTextureOverrides(MaterialUpdateContext)
1594   Если (bUpdateCachedTexturePaintData)
1596     Вызывает CacheTexturePaintData()
1598   Вызывает SetAllTextureOverrides(MaterialUpdateContext)
```

<a id="sym-475633"></a>

## UMeshTextureAssetPaintingTool::CacheTexturePaintData

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1602 · function

```
void UMeshTextureAssetPaintingTool::CacheTexturePaintData()
```

AST · строки 1602–1701

```
1604 Если (AssetProperties->ChannelSet != nullptr)
1606   Вызывает PaintableTextures.Reset()
1607   Записывает в AssetProperties->PaintTexture значение nullptr
1608   Записывает в AssetProperties->UVChannel значение INDEX_NONE
1610   Если (FMeshPaintChannelDesc const* Channel = AssetProperties->ChannelSet->GetChannelDesc(AssetProperties->ChannelName))
1612     Если (Channel->PaintTexture)
1614       Вызывает PaintableTextures.Add(Channel->PaintTexture)
1615       Записывает в AssetProperties->PaintTexture значение Channel->PaintTexture
1616       Записывает в AssetProperties->UVChannel значение 0
1620   Завершает вызов без значения
1623 Объявляет — UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>();
1624 Если (MeshPaintingSubsystem)
1626   Вызывает PaintableTextures.Reset()
1628   Объявляет — UTexture* DefaultTexture = nullptr;
1629   Объявляет — int32 DefaultUVChannelIndex = INDEX_NONE;
1631   Объявляет — TArray<UMeshComponent*> PaintableComponents = MeshPaintingSubsystem->GetPaintableMeshComponents();
1634   Если (PaintableComponents.Num() > 0)
1636     Объявляет — TSharedPtr<IMeshPaintComponentAdapter> Adapter = MeshPaintingSubsystem->GetAdapterForComponent(PaintableComponents[0]);
1637     Объявляет — int32 DefaultTextureIndex = INDEX_NONE;
1638     Вызывает UTexturePaintToolset::RetrieveTexturesForComponent(PaintableComponents[0], Adapter.Get(), DefaultTextureIndex, PaintableTextures)
1639     Если (DefaultTexture == nullptr && PaintableTextures.IsValidIndex(DefaultTextureIndex))
1641       Записывает в DefaultTexture значение PaintableTextures[DefaultTextureIndex].Texture
1642       Записывает в DefaultUVChannelIndex значение PaintableTextures[DefaultTextureIndex].UVChannelIndex
1647   Цикл — for (int32 Index = 1; Index < PaintableComponents.Num(); ++Index)
1649     Объявляет — UMeshComponent* PaintableComponent = PaintableComponents[Index];
1650     Объявляет — TSharedPtr<IMeshPaintComponentAdapter> Adapter = MeshPaintingSubsystem->GetAdapterForComponent(PaintableComponent);
1651     Объявляет — TArray<FPaintableTexture> PerComponentPaintableTextures;
1652     Объявляет — int32 DefaultTextureIndex = INDEX_NONE;
1653     Вызывает UTexturePaintToolset::RetrieveTexturesForComponent(PaintableComponent, Adapter.Get(), DefaultTextureIndex, PerComponentPaintableTextures)
1654     Если (DefaultTexture == nullptr && PerComponentPaintableTextures.IsValidIndex(DefaultTextureIndex))
1656       Записывает в DefaultTexture значение PerComponentPaintableTextures[DefaultTextureIndex].Texture
1657       Записывает в DefaultUVChannelIndex значение PerComponentPaintableTextures[DefaultTextureIndex].UVChannelIndex
1660     Объявляет — TArray<FPaintableTexture> CommonPaintableTextures;
1661     Перебор — for (FPaintableTexture const& PaintableTexture : PerComponentPaintableTextures)
1663       Если (PaintableTextures.Contains(PaintableTexture))
1665         Вызывает CommonPaintableTextures.Add(PaintableTexture)
1668     Записывает в PaintableTextures значение MoveTemp(CommonPaintableTextures)
1671   Вызывает PaintableTextures.RemoveAll([](FPaintableTexture const& PaintableTexture) { return PaintableTexture.bIsMeshTexture; })
1674   Объявляет — int32 SelectedIndex = INDEX_NONE;
1676   Если (AssetProperties->PaintTexture != nullptr)
1679     Записывает в SelectedIndex значение PaintableTextures.Find(FPaintableTexture(AssetProperties->PaintTexture, AssetProperties->UVChannel))
1680     Если (SelectedIndex == INDEX_NONE)
1682       Записывает в SelectedIndex значение PaintableTextures.IndexOfByPredicate([&](const FPaintableTexture& Texture) { return Texture.Texture == AssetProperties->PaintTexture; })
1685   Если (SelectedIndex == INDEX_NONE && DefaultTexture != nullptr)
1687     Записывает в SelectedIndex значение PaintableTextures.Find(FPaintableTexture(DefaultTexture, DefaultUVChannelIndex))
1688     Если (SelectedIndex == INDEX_NONE)
1690       Записывает в SelectedIndex значение PaintableTextures.IndexOfByPredicate([&](const FPaintableTexture& Texture) { return Texture.Texture == DefaultTexture; })
1693   Если (SelectedIndex == INDEX_NONE && PaintableTextures.Num() > 0)
1695     Записывает в SelectedIndex значение 0
1698   Записывает в AssetProperties->PaintTexture значение SelectedIndex == INDEX_NONE ? nullptr : Cast<UTexture2D>(PaintableTextures[SelectedIndex].Texture)
1699   Записывает в AssetProperties->UVChannel значение SelectedIndex == INDEX_NONE ? INDEX_NONE : PaintableTextures[SelectedIndex].UVChannelIndex
```

<a id="sym-475634"></a>

## UMeshTextureAssetPaintingTool::CacheTexturePaintData::__anon0444dfbd0602

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1671 · function

```
UMeshTextureAssetPaintingTool::CacheTexturePaintData::__anon0444dfbd0602(FPaintableTexture const& PaintableTexture)
```

Лямбда AST · строки 1671–1671

```
1671 Захват лямбды — []
1671 Возвращает PaintableTexture.bIsMeshTexture
```

<a id="sym-475635"></a>

## UMeshTextureAssetPaintingTool::CacheTexturePaintData::__anon0444dfbd0702

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1682 · function

```
UMeshTextureAssetPaintingTool::CacheTexturePaintData::__anon0444dfbd0702(const FPaintableTexture& Texture)
```

Лямбда AST · строки 1682–1682

```
1682 Захват лямбды — [&]
1682 Возвращает Texture.Texture == AssetProperties->PaintTexture
```

<a id="sym-475636"></a>

## UMeshTextureAssetPaintingTool::CacheTexturePaintData::__anon0444dfbd0802

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1690 · function

```
UMeshTextureAssetPaintingTool::CacheTexturePaintData::__anon0444dfbd0802(const FPaintableTexture& Texture)
```

Лямбда AST · строки 1690–1690

```
1690 Захват лямбды — [&]
1690 Возвращает Texture.Texture == DefaultTexture
```

<a id="sym-475637"></a>

## UMeshTextureAssetPaintingTool::CanPaintTextureToComponent

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1703 · function

```
bool UMeshTextureAssetPaintingTool::CanPaintTextureToComponent(UTexture * InTexture,UMeshComponent const * InMeshComponent) const
```

Результат определяет оператор == для левого операнда InTexture и правого операнда AssetProperties->PaintTexture.

AST · строки 1703–1706

```
1705 Возвращает InTexture == AssetProperties->PaintTexture
```

<a id="sym-475638"></a>

## UMeshTextureAssetPaintingTool::GetSelectedPaintTextureWithOverride

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1708 · function

```
UTexture * UMeshTextureAssetPaintingTool::GetSelectedPaintTextureWithOverride() const
```

AST · строки 1708–1720

```
1710 Объявляет — UTexture* SelectedTexture = AssetProperties->PaintTexture;
1711 Если (AssetProperties->PaintTexture != nullptr)
1713   Объявляет — FPaintTexture2DData const* TextureData = PaintTargetData.Find(AssetProperties->PaintTexture);
1714   Если (TextureData != nullptr && TextureData->PaintRenderTargetTexture)
1716     Записывает в SelectedTexture значение TextureData->PaintRenderTargetTexture
1719 Возвращает SelectedTexture
```

<a id="sym-475639"></a>

## UMeshTextureAssetPaintingTool::CycleTextures

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1722 · function

```
void UMeshTextureAssetPaintingTool::CycleTextures(int32 Direction)
```

AST · строки 1722–1748

```
1724 Если (AssetProperties->ChannelSet != nullptr)
1726   Завершает вызов без значения
1728 Если (!PaintableTextures.Num())
1730   Завершает вызов без значения
1732 Объявляет — TObjectPtr<UTexture2D>& SelectedTexture = AssetProperties->PaintTexture;
1733 Объявляет — const int32 TextureIndex = (SelectedTexture != nullptr) ? PaintableTextures.IndexOfByKey(SelectedTexture) : 0;
1734 Если (TextureIndex != INDEX_NONE)
1736   Объявляет — int32 NewTextureIndex = TextureIndex + Direction;
1737   Если (NewTextureIndex < 0)
1739     Обновляет NewTextureIndex операцией += с PaintableTextures.Num()
1741   Обновляет NewTextureIndex операцией %= с PaintableTextures.Num()
1743   Если (PaintableTextures.IsValidIndex(NewTextureIndex))
1745     Записывает в SelectedTexture значение (UTexture2D*)PaintableTextures[NewTextureIndex].Texture
```

<a id="sym-475640"></a>

## UMeshTextureAssetPaintingTool::ApplyWorldChannelUVs

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1750 · function

```
void UMeshTextureAssetPaintingTool::ApplyWorldChannelUVs(TArrayView<FTexturePaintTriangleInfo> TriangleInfo) const
```

AST · строки 1750–1771

```
1752 Если (AssetProperties->ChannelSet)
1754   Если (FMeshPaintChannelDesc const* Channel = AssetProperties->ChannelSet->GetChannelDesc(AssetProperties->ChannelName))
1757     Объявляет — const float WorldToUVScaleX = FMath::IsNearlyZero(Channel->UVToWorldScale.X) ? 1.f : 1.f / Channel->UVToWorldScale.X;
1758     Объявляет — const float WorldToUVScaleY = FMath::IsNearlyZero(Channel->UVToWorldScale.Y) ? 1.f : 1.f / Channel->UVToWorldScale.Y;
1760     Перебор — for (FTexturePaintTriangleInfo& Info : TriangleInfo)
1762       Записывает в Info.TriUVs[0].X значение FMath::Clamp(Info.TriVertices[0].X * WorldToUVScaleX + Channel->WorldToUVBias.X, Channel->ClampUVMin.X, Channel->ClampUVMax.X)
1763       Записывает в Info.TriUVs[0].Y значение FMath::Clamp(Info.TriVertices[0].Y * WorldToUVScaleY + Channel->WorldToUVBias.Y, Channel->ClampUVMin.Y, Channel->ClampUVMax.Y)
1764       Записывает в Info.TriUVs[1].X значение FMath::Clamp(Info.TriVertices[1].X * WorldToUVScaleX + Channel->WorldToUVBias.X, Channel->ClampUVMin.X, Channel->ClampUVMax.X)
1765       Записывает в Info.TriUVs[1].Y значение FMath::Clamp(Info.TriVertices[1].Y * WorldToUVScaleY + Channel->WorldToUVBias.Y, Channel->ClampUVMin.Y, Channel->ClampUVMax.Y)
1766       Записывает в Info.TriUVs[2].X значение FMath::Clamp(Info.TriVertices[2].X * WorldToUVScaleX + Channel->WorldToUVBias.X, Channel->ClampUVMin.X, Channel->ClampUVMax.X)
1767       Записывает в Info.TriUVs[2].Y значение FMath::Clamp(Info.TriVertices[2].Y * WorldToUVScaleY + Channel->WorldToUVBias.Y, Channel->ClampUVMin.Y, Channel->ClampUVMax.Y)
```

<a id="sym-475641"></a>

## UMeshTextureAssetPaintingToolProperties::GetChannelNames

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1773 · function

```
TArray<FName> UMeshTextureAssetPaintingToolProperties::GetChannelNames() const
```

AST · строки 1773–1784

```
1775 Объявляет — TArray<FName> ChannelNames;
1776 Если (ChannelSet != nullptr)
1778   Перебор — for (FMeshPaintChannelDesc const& Channel : ChannelSet->Channels)
1780     Вызывает ChannelNames.AddUnique(Channel.ChannelName)
1783 Возвращает ChannelNames
```

<a id="sym-475642"></a>

## UMeshTextureAssetPaintingToolProperties::CanEditChange

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1786 · function

```
bool UMeshTextureAssetPaintingToolProperties::CanEditChange(const FProperty * InProperty) const
```

AST · строки 1786–1799

```
1788 Объявляет — bool bCanEdit = Super::CanEditChange(InProperty);
1789 Если (InProperty != nullptr && (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UMeshTexturePaintingToolProperties, bWriteRed) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UMeshTexturePaintingToolProperties, bWriteGreen) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UMeshTexturePaintingToolProperties, bWriteBlue) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UMeshTexturePaintingToolProperties, bWriteAlpha) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UMeshTexturePaintingToolProperties, bEnableSeamPainting)))
1796   Обновляет bCanEdit операцией &= с ChannelSet == nullptr
1798 Возвращает bCanEdit
```

<a id="sym-475643"></a>

## UMeshTextureAssetPaintingToolProperties::GetWriteMask

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshTexturePaintingTool.cpp, строка 1801 · function

```
void UMeshTextureAssetPaintingToolProperties::GetWriteMask(bool & bOutWriteRed,bool & bOutWriteGreen,bool & bOutWriteBlue,bool & bOutWriteAlpha) const
```

AST · строки 1801–1820

```
1803 Если (ChannelSet == nullptr)
1805   Вызывает Super::GetWriteMask(bOutWriteRed, bOutWriteGreen, bOutWriteBlue, bOutWriteAlpha)
1806   Завершает вызов без значения
1809 Если (FMeshPaintChannelDesc const* Channel = ChannelSet->GetChannelDesc(ChannelName))
1811   Записывает в bOutWriteRed значение Channel->bWriteRed
1812   Записывает в bOutWriteGreen значение Channel->bWriteGreen
1813   Записывает в bOutWriteBlue значение Channel->bWriteBlue
1814   Записывает в bOutWriteAlpha значение Channel->bWriteAlpha
1815   Завершает вызов без значения
1819 Записывает в bOutWriteRed значение bOutWriteGreen = bOutWriteBlue = bOutWriteAlpha = false
```

<a id="sym-475644"></a>

## UMeshVertexColorPaintingToolBuilder::CanBuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 21 · function

```
bool UMeshVertexColorPaintingToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 21–24

```
23 Возвращает GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->GetSelectionSupportsVertexPaint()
```

<a id="sym-475645"></a>

## UMeshVertexColorPaintingToolBuilder::BuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 26 · function

```
UInteractiveTool * UMeshVertexColorPaintingToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 26–30

```
28 Объявляет — UMeshVertexColorPaintingTool* NewTool = NewObject<UMeshVertexColorPaintingTool>(SceneState.ToolManager);
29 Возвращает NewTool
```

<a id="sym-475646"></a>

## UMeshVertexWeightPaintingToolBuilder::CanBuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 32 · function

```
bool UMeshVertexWeightPaintingToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 32–35

```
34 Возвращает GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->GetSelectionSupportsVertexPaint()
```

<a id="sym-475647"></a>

## UMeshVertexWeightPaintingToolBuilder::BuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 37 · function

```
UInteractiveTool * UMeshVertexWeightPaintingToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 37–41

```
39 Объявляет — UMeshVertexWeightPaintingTool* NewTool = NewObject<UMeshVertexWeightPaintingTool>(SceneState.ToolManager);
40 Возвращает NewTool
```

<a id="sym-475648"></a>

## UMeshVertexPaintingToolProperties::UMeshVertexPaintingToolProperties

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 48 · function

```
UMeshVertexPaintingToolProperties::UMeshVertexPaintingToolProperties()
```

AST · строки 48–52

```
49 Инициализирует — :UMeshPaintingToolProperties(), VertexPreviewSize(6.0f)
51 Пустое тело функции.
```

<a id="sym-475649"></a>

## UMeshVertexPaintingTool::UMeshVertexPaintingTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 54 · function

```
UMeshVertexPaintingTool::UMeshVertexPaintingTool()
```

AST · строки 54–57

```
56 Записывает в PropertyClass значение UMeshVertexPaintingToolProperties::StaticClass()
```

<a id="sym-475650"></a>

## UMeshVertexPaintingTool::IsMeshAdapterSupported

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 59 · function

```
bool UMeshVertexPaintingTool::IsMeshAdapterSupported(TSharedPtr<IMeshPaintComponentAdapter> MeshAdapter) const
```

AST · строки 59–62

```
61 Возвращает MeshAdapter.IsValid() ? MeshAdapter->SupportsVertexPaint() : false
```

<a id="sym-475651"></a>

## UMeshVertexPaintingTool::Setup

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 64 · function

```
void UMeshVertexPaintingTool::Setup()
```

AST · строки 64–84

```
66 Вызывает Super::Setup()
68 Записывает в bResultValid значение false
69 Записывает в bStampPending значение false
71 Вызывает FMeshPaintToolSettingHelpers::RestorePropertiesForClassHeirachy(this, BrushProperties)
72 Записывает в VertexProperties значение Cast<UMeshVertexPaintingToolProperties>(BrushProperties)
78 Вызывает RecalculateBrushRadius()
80 Записывает в BrushStampIndicator->LineColor значение FLinearColor::Green
82 Записывает в SelectionMechanic значение NewObject<UMeshPaintSelectionMechanic>(this)
83 Вызывает SelectionMechanic->Setup(this)
```

<a id="sym-475652"></a>

## UMeshVertexPaintingTool::Shutdown

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 87 · function

```
void UMeshVertexPaintingTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 87–104

```
91 Вызывает ApplyForcedLODIndex(-1)
93 Вызывает FinishPainting()
95 Объявляет — UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>();
96 Если (MeshPaintingSubsystem)
98   Вызывает MeshPaintingSubsystem->Refresh()
101 Вызывает FMeshPaintToolSettingHelpers::SavePropertiesForClassHeirachy(this, BrushProperties)
103 Вызывает Super::Shutdown(ShutdownType)
```

<a id="sym-475653"></a>

## UMeshVertexPaintingTool::Render

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 106 · function

```
void UMeshVertexPaintingTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 106–165

```
108 Вызывает Super::Render(RenderAPI)
109 Объявляет — FToolDataVisualizer Draw;
110 Вызывает Draw.BeginFrame(RenderAPI)
111 Объявляет — UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>();
112 Если (MeshPaintingSubsystem && LastBestHitResult.Component != nullptr && MeshPaintingSubsystem->GetPaintableMeshComponents().Num() > 0)
114   Записывает в BrushStampIndicator->bDrawIndicatorLines значение true
115   Объявляет — static float WidgetLineThickness = 1.0f;
116   Объявляет — static FLinearColor VertexPointColor = FLinearColor::White;
117   Объявляет — static FLinearColor HoverVertexPointColor = FLinearColor(0.3f, 1.0f, 0.3f);
118   Объявляет — const float NormalLineSize(BrushProperties->BrushRadius * 0.35f);
119   Объявляет — static const FLinearColor NormalLineColor(0.3f, 1.0f, 0.3f);
120   Объявляет — const FLinearColor BrushCueColor = (bArePainting ? FLinearColor(1.0f, 1.0f, 0.3f) : FLinearColor(0.3f, 1.0f, 0.3f));
121   Объявляет — const FLinearColor InnerBrushCueColor = (bArePainting ? FLinearColor(0.5f, 0.5f, 0.1f) : FLinearColor(0.1f, 0.5f, 0.1f));
122   Объявляет — const float PointDrawSize = VertexProperties->VertexPreviewSize;
124   Объявляет — const FVector NormalLineEnd(LastBestHitResult.Location + LastBestHitResult.Normal * NormalLineSize);
125   Вызывает Draw.DrawLine(FVector(LastBestHitResult.Location), NormalLineEnd, NormalLineColor, WidgetLineThickness)
127   Перебор — for (UMeshComponent* CurrentComponent : MeshPaintingSubsystem->GetPaintableMeshComponents())
129     Объявляет — TSharedPtr<IMeshPaintComponentAdapter> MeshAdapter = MeshPaintingSubsystem->GetAdapterForComponent(Cast<UMeshComponent>(CurrentComponent));
131     Если (MeshAdapter && MeshAdapter->SupportsVertexPaint())
133       Объявляет — const FMatrix ComponentToWorldMatrix = MeshAdapter->GetComponentToWorldMatrix();
134       Объявляет — FViewCameraState CameraState;
135       Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
136       Объявляет — const FVector ComponentSpaceCameraPosition(ComponentToWorldMatrix.InverseTransformPosition(CameraState.Position));
137       Объявляет — const FVector ComponentSpaceBrushPosition(ComponentToWorldMatrix.InverseTransformPosition(LastBestHitResult.Location));
140       Объявляет — const float ComponentSpaceBrushRadius = ComponentToWorldMatrix.InverseTransformVector(FVector(BrushProperties->BrushRadius, 0.0f, 0.0f)).Size();
141       Объявляет — const float ComponentSpaceSquaredBrushRadius = ComponentSpaceBrushRadius * ComponentSpaceBrushRadius;
143       Объявляет — const TArray<FVector>& InRangeVertices = MeshAdapter->SphereIntersectVertices(ComponentSpaceSquaredBrushRadius, ComponentSpaceBrushPosition, ComponentSpaceCameraPosition, VertexProperties->bOnlyFrontFacingTriangles);
145       Перебор — for (const FVector& Vertex : InRangeVertices)
147         Объявляет — const FVector WorldPositionVertex = ComponentToWorldMatrix.TransformPosition(Vertex);
148         Если ((LastBestHitResult.Location - WorldPositionVertex).Size() <= BrushProperties->BrushRadius)
150           Объявляет — const float VisualBiasDistance = 0.15f;
151           Объявляет — const FVector VertexVisualPosition = WorldPositionVertex + LastBestHitResult.Normal * VisualBiasDistance;
152           Вызывает Draw.DrawPoint(VertexVisualPosition, HoverVertexPointColor, PointDrawSize, SDPG_World)
158 Иначе
160   Записывает в BrushStampIndicator->bDrawIndicatorLines значение false
162 Вызывает Draw.EndFrame()
163 Вызывает UpdateResult()
```

<a id="sym-475654"></a>

## UMeshVertexPaintingTool::OnTick

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 167 · function

```
void UMeshVertexPaintingTool::OnTick(float DeltaTime)
```

AST · строки 167–188

```
169 Если (UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>())
171   Если (MeshPaintingSubsystem->bNeedsRecache)
173     Вызывает CacheSelectionData()
177 Если (bStampPending)
179   Вызывает Paint(PendingStampRay.Origin, PendingStampRay.Direction)
180   Записывает в bStampPending значение false
183   Если (bInDrag && VertexProperties && VertexProperties->bEnableFlow)
185     Записывает в bStampPending значение true
```

<a id="sym-475655"></a>

## UMeshVertexPaintingTool::OnPropertyModified

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 190 · function

```
void UMeshVertexPaintingTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 190–194

```
192 Вызывает Super::OnPropertyModified(PropertySet, Property)
193 Записывает в bResultValid значение false
```

<a id="sym-475656"></a>

## UMeshVertexPaintingTool::EstimateMaximumTargetDimension

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 197 · function

```
double UMeshVertexPaintingTool::EstimateMaximumTargetDimension()
```

AST · строки 197–215

```
199 Если (UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>())
201   Объявляет — FBoxSphereBounds::Builder ExtentsBuilder;
202   Перебор — for (UMeshComponent* SelectedComponent : MeshPaintingSubsystem->GetSelectedMeshComponents())
204     Обновляет ExtentsBuilder операцией += с SelectedComponent->Bounds
207   Если (ExtentsBuilder.IsValid())
209     Возвращает FBoxSphereBounds(ExtentsBuilder).BoxExtent.GetAbsMax()
213 Возвращает Super::EstimateMaximumTargetDimension()
```

<a id="sym-475657"></a>

## UMeshVertexPaintingTool::CalculateTargetEdgeLength

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 217 · function

```
double UMeshVertexPaintingTool::CalculateTargetEdgeLength(int TargetTriCount)
```

AST · строки 217–222

```
219 Объявляет — double TargetTriArea = InitialMeshArea / (double)TargetTriCount;
220 Объявляет — double EdgeLen = (TargetTriArea);
221 Возвращает (double)FMath::RoundToInt(EdgeLen*100.0) / 100.0
```

<a id="sym-475658"></a>

## UMeshVertexPaintingTool::Paint

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 224 · function

```
bool UMeshVertexPaintingTool::Paint(const FVector & InRayOrigin,const FVector & InRayDirection)
```

AST · строки 224–232

```
227 Объявляет — const EMeshPaintModeAction PaintAction = GetShiftToggle() ? EMeshPaintModeAction::Erase : EMeshPaintModeAction::Paint;
228 Объявляет — const float PaintStrength = 1.0f;
230 Объявляет — TPair<FVector, FVector> Ray(InRayOrigin, InRayDirection);
231 Возвращает PaintInternal(MakeArrayView(&Ray, 1), PaintAction, PaintStrength)
```

<a id="sym-475659"></a>

## UMeshVertexPaintingTool::Paint

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 234 · function

```
bool UMeshVertexPaintingTool::Paint(const TArrayView<TPair<FVector,FVector>> & Rays)
```

AST · строки 234–242

```
237 Объявляет — const EMeshPaintModeAction PaintAction = GetShiftToggle() ? EMeshPaintModeAction::Erase : EMeshPaintModeAction::Paint;
239 Объявляет — const float PaintStrength = 1.0f;
241 Возвращает PaintInternal(Rays, PaintAction, PaintStrength)
```

<a id="sym-475660"></a>

## UMeshVertexPaintingTool::PaintInternal

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 245 · function

```
bool UMeshVertexPaintingTool::PaintInternal(const TArrayView<TPair<FVector,FVector>> & Rays,EMeshPaintModeAction PaintAction,float PaintStrength)
```

AST · строки 245–407

```
247 Объявляет — TArray<FPaintRayResults> PaintRayResults;
248 Вызывает PaintRayResults.AddDefaulted(Rays.Num())
249 Вызывает LastBestHitResult.Reset()
250 Объявляет — TMap<UMeshComponent*, TArray<int32>> HoveredComponents;
251 Объявляет — UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>();
252 Объявляет — const float BrushRadius = BrushProperties->BrushRadius;
253 Объявляет — const bool bIsPainting = PaintAction == EMeshPaintModeAction::Paint;
254 Объявляет — const float InStrengthScale = PaintStrength;
256 Объявляет — bool bPaintApplied = false;
258 Цикл — for (int32 i = 0; i < Rays.Num(); ++i)
260   Объявляет — const FVector& RayOrigin = Rays[i].Key;
261   Объявляет — const FVector& RayDirection = Rays[i].Value;
262   Объявляет — FRay Ray = FRay(RayOrigin, RayDirection);
263   Объявляет — FHitResult& BestTraceResult = PaintRayResults[i].BestTraceResult;
264   Объявляет — const FVector TraceStart(RayOrigin);
265   Объявляет — const FVector TraceEnd(RayOrigin + RayDirection * HALF_WORLD_MAX);
267   Перебор — for (UMeshComponent* MeshComponent : MeshPaintingSubsystem->GetPaintableMeshComponents())
269     Объявляет — TSharedPtr<IMeshPaintComponentAdapter> MeshAdapter = MeshPaintingSubsystem->GetAdapterForComponent(MeshComponent);
272     Объявляет — FHitResult TraceHitResult(1.0f);
274     Если (MeshAdapter->LineTraceComponent(TraceHitResult, TraceStart, TraceEnd, FCollisionQueryParams(SCENE_QUERY_STAT(Paint), true)))
277       Если ((BestTraceResult.GetComponent() == nullptr) || (TraceHitResult.Time < BestTraceResult.Time))
279         Записывает в BestTraceResult значение TraceHitResult
284   Объявляет — bool bUsed = false;
286   Если (BestTraceResult.GetComponent() != nullptr)
288     Объявляет — FBox BrushBounds = FBox::BuildAABB(BestTraceResult.Location, FVector(BrushRadius * 1.25f, BrushRadius * 1.25f, BrushRadius * 1.25f));
291     Перебор — for (auto TestComponent : MeshPaintingSubsystem->GetPaintableMeshComponents())
293       Объявляет — const FBox ComponentBounds = TestComponent->Bounds.GetBox();
294       Объявляет — TSharedPtr<IMeshPaintComponentAdapter> MeshAdapter = MeshPaintingSubsystem->GetAdapterForComponent(TestComponent);
295       Если (MeshAdapter && ComponentBounds.Intersect(BrushBounds))
298         Вызывает HoveredComponents.FindOrAdd(TestComponent).Add(i)
299         Записывает в bUsed значение true
303   Если (bUsed)
305     Объявляет — FVector BrushXAxis, BrushYAxis;
306     Вызывает BestTraceResult.Normal.FindBestAxisVectors(BrushXAxis, BrushYAxis)
308     Объявляет — const float VisualBiasDistance = 0.15f;
309     Объявляет — const FVector BrushVisualPosition = BestTraceResult.Location + BestTraceResult.Normal * VisualBiasDistance;
311     Объявляет — const FLinearColor PaintColor = VertexProperties->PaintColor;
312     Объявляет — const FLinearColor EraseColor = VertexProperties->EraseColor;
315     Объявляет — const float BrushStrength = BrushProperties->BrushStrength * BrushProperties->BrushStrength * InStrengthScale;
317     Объявляет — const float BrushDepth = BrushRadius;
318     Записывает в LastBestHitResult значение BestTraceResult
320     Объявляет — FMeshPaintParameters& Params = PaintRayResults[i].Params;
321     Записывает в Params.PaintAction значение PaintAction
322     Записывает в Params.BrushPosition значение BestTraceResult.Location
323     Записывает в Params.BrushNormal значение BestTraceResult.Normal
324     Записывает в Params.BrushColor значение bIsPainting ? PaintColor : EraseColor
325     Записывает в Params.SquaredBrushRadius значение BrushRadius * BrushRadius
326     Записывает в Params.BrushRadialFalloffRange значение BrushProperties->BrushFalloffAmount * BrushRadius
327     Записывает в Params.InnerBrushRadius значение BrushRadius - Params.BrushRadialFalloffRange
328     Записывает в Params.BrushDepth значение BrushDepth
329     Записывает в Params.BrushDepthFalloffRange значение BrushProperties->BrushFalloffAmount * BrushDepth
330     Записывает в Params.BrushDepthFalloffRange значение BrushProperties->BrushFalloffAmount * BrushDepth
331     Записывает в Params.InnerBrushDepth значение BrushDepth - Params.BrushDepthFalloffRange
332     Записывает в Params.BrushStrength значение BrushStrength
333     Записывает в Params.BrushToWorldMatrix значение FMatrix(BrushXAxis, BrushYAxis, Params.BrushNormal, Params.BrushPosition)
334     Записывает в Params.InverseBrushToWorldMatrix значение Params.BrushToWorldMatrix.Inverse()
336     Вызывает SetAdditionalPaintParameters(Params)
341 Если (HoveredComponents.Num() > 0)
343   Если (bArePainting == false)
346     Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("MeshPaintMode_VertexPaint_TransactionPaintStroke", "Vertex Paint"))
347     Записывает в bArePainting значение true
351   Перебор — for (auto& Entry : HoveredComponents)
353     Объявляет — UMeshComponent* HoveredComponent = Entry.Key;
354     Объявляет — TArray<int32>& PaintRayResultIds = Entry.Value;
356     Объявляет — IMeshPaintComponentAdapter* MeshAdapter = MeshPaintingSubsystem->GetAdapterForComponent(HoveredComponent).Get();
357     Если (!ensure(MeshAdapter))
359       Переходит к следующей итерации — continue;
362     Если (MeshAdapter->SupportsVertexPaint())
364       Объявляет — FPerVertexPaintActionArgs Args;
365       Записывает в Args.Adapter значение MeshAdapter
366       Объявляет — FViewCameraState CameraState;
367       Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
368       Записывает в Args.CameraPosition значение CameraState.Position
369       Записывает в Args.BrushProperties значение VertexProperties
370       Записывает в Args.Action значение PaintAction
372       Объявляет — bool bMeshPreEditCalled = false;
374       Объявляет — TSet<int32> InfluencedVertices;
375       Перебор — for (int32 PaintRayResultId : PaintRayResultIds)
377         Вызывает InfluencedVertices.Reset()
378         Записывает в Args.HitResult значение PaintRayResults[PaintRayResultId].BestTraceResult
379         Обновляет bPaintApplied операцией |= с MeshPaintingSubsystem->GetPerVertexPaintInfluencedVertices(Args, InfluencedVertices)
381         Если (InfluencedVertices.Num() == 0)
383           Переходит к следующей итерации — continue;
386         Если (!bMeshPreEditCalled)
388           Записывает в bMeshPreEditCalled значение true
389           Вызывает MeshAdapter->PreEdit()
392         Перебор — for (const int32 VertexIndex : InfluencedVertices)
394           Вызывает ApplyVertexData(Args, VertexIndex, PaintRayResults[PaintRayResultId].Params)
398       Если (bMeshPreEditCalled)
400         Вызывает MeshAdapter->PostEdit()
406 Возвращает bPaintApplied
```

<a id="sym-475661"></a>

## UMeshVertexPaintingTool::ApplyVertexData

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 409 · function

```
void UMeshVertexPaintingTool::ApplyVertexData(FPerVertexPaintActionArgs & InArgs,int32 VertexIndex,FMeshPaintParameters Parameters)
```

AST · строки 409–419

```
412 Объявляет — FColor PaintColor;
413 Объявляет — FVector Position;
414 Вызывает InArgs.Adapter->GetVertexPosition(VertexIndex, Position)
415 Записывает в Position значение InArgs.Adapter->GetComponentToWorldMatrix().TransformPosition(Position)
416 Вызывает InArgs.Adapter->GetVertexColor(VertexIndex, PaintColor, true)
417 Вызывает GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->PaintVertex(Position, Parameters, PaintColor)
418 Вызывает InArgs.Adapter->SetVertexColor(VertexIndex, PaintColor, true)
```

<a id="sym-475662"></a>

## UMeshVertexPaintingTool::UpdateResult

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 422 · function

```
void UMeshVertexPaintingTool::UpdateResult()
```

AST · строки 422–427

```
424 Вызывает GetToolManager()->PostInvalidation()
426 Записывает в bResultValid значение true
```

<a id="sym-475663"></a>

## UMeshVertexPaintingTool::CanBeginClickDragSequence

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 429 · function

```
FInputRayHit UMeshVertexPaintingTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

AST · строки 429–446

```
431 Объявляет — FHitResult OutHit;
432 Записывает в bCachedClickRay значение false
433 Если (!HitTest(PressPos.WorldRay, OutHit))
435   Объявляет — UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>();
436   Объявляет — const bool bFallbackClick = MeshPaintingSubsystem->GetSelectedMeshComponents().Num() > 0;
437   Если (SelectionMechanic->IsHitByClick(PressPos, bFallbackClick).bHit)
439     Записывает в bCachedClickRay значение true
440     Записывает в PendingClickRay значение PressPos.WorldRay
441     Записывает в PendingClickScreenPosition значение PressPos.ScreenPosition
442     Возвращает FInputRayHit(0.0)
445 Возвращает Super::CanBeginClickDragSequence(PressPos)
```

<a id="sym-475664"></a>

## UMeshVertexPaintingTool::OnUpdateModifierState

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 448 · function

```
void UMeshVertexPaintingTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 448–452

```
450 Вызывает Super::OnUpdateModifierState(ModifierID, bIsOn)
451 Вызывает SelectionMechanic->SetAddToSelectionSet(bShiftToggle)
```

<a id="sym-475665"></a>

## UMeshVertexPaintingTool::OnBeginDrag

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 455 · function

```
void UMeshVertexPaintingTool::OnBeginDrag(const FRay & Ray)
```

AST · строки 455–475

```
457 Вызывает Super::OnBeginDrag(Ray)
458 Объявляет — FHitResult OutHit;
459 Если (HitTest(Ray, OutHit))
461   Записывает в bInDrag значение true
464   Записывает в PendingStampRay значение Ray
465   Записывает в bStampPending значение true
467 Иначе
467   Если (bCachedClickRay)
469     Объявляет — FInputDeviceRay InputDeviceRay = FInputDeviceRay(PendingClickRay, PendingClickScreenPosition);
470     Вызывает SelectionMechanic->SetAddToSelectionSet(bShiftToggle)
471     Вызывает SelectionMechanic->OnClicked(InputDeviceRay)
472     Записывает в bCachedClickRay значение false
473     Вызывает RecalculateBrushRadius()
```

<a id="sym-475666"></a>

## UMeshVertexPaintingTool::OnUpdateDrag

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 477 · function

```
void UMeshVertexPaintingTool::OnUpdateDrag(const FRay & Ray)
```

AST · строки 477–485

```
479 Вызывает Super::OnUpdateDrag(Ray)
480 Если (bInDrag)
482   Записывает в PendingStampRay значение Ray
483   Записывает в bStampPending значение true
```

<a id="sym-475667"></a>

## UMeshVertexPaintingTool::OnEndDrag

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 489 · function

```
void UMeshVertexPaintingTool::OnEndDrag(const FRay & Ray)
```

AST · строки 489–494

```
491 Вызывает FinishPainting()
492 Записывает в bStampPending значение false
493 Записывает в bInDrag значение false
```

<a id="sym-475668"></a>

## UMeshVertexPaintingTool::HitTest

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 496 · function

```
bool UMeshVertexPaintingTool::HitTest(const FRay & Ray,FHitResult & OutHit)
```

AST · строки 496–507

```
498 Объявляет — bool bUsed = false;
499 Объявляет — UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>();
500 Если (MeshPaintingSubsystem)
502   Вызывает MeshPaintingSubsystem->FindHitResult(Ray, OutHit)
503   Записывает в LastBestHitResult значение OutHit
504   Записывает в bUsed значение OutHit.bBlockingHit
506 Возвращает bUsed
```

<a id="sym-475669"></a>

## UMeshVertexPaintingTool::FinishPainting

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 509 · function

```
void UMeshVertexPaintingTool::FinishPainting()
```

AST · строки 509–517

```
511 Если (bArePainting)
513   Записывает в bArePainting значение false
514   Вызывает GetToolManager()->EndUndoTransaction()
515   Вызывает OnPaintingFinishedDelegate.ExecuteIfBound()
```

<a id="sym-475670"></a>

## UMeshVertexColorPaintingTool::UMeshVertexColorPaintingTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 520 · function

```
UMeshVertexColorPaintingTool::UMeshVertexColorPaintingTool()
```

AST · строки 520–523

```
522 Записывает в PropertyClass значение UMeshVertexColorPaintingToolProperties::StaticClass()
```

<a id="sym-475671"></a>

## UMeshVertexColorPaintingTool::Setup

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 525 · function

```
void UMeshVertexColorPaintingTool::Setup()
```

AST · строки 525–533

```
527 Вызывает Super::Setup()
528 Записывает в ColorProperties значение Cast<UMeshVertexColorPaintingToolProperties>(BrushProperties)
530 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartColorPaintTool", "Paint vertex colors on selected meshes.  Use the Color View Mode to preview your applied changes."), EToolMessageLevel::UserNotification)
```

<a id="sym-475672"></a>

## UMeshVertexPaintingTool::CacheSelectionData

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 535 · function

```
void UMeshVertexPaintingTool::CacheSelectionData()
```

AST · строки 535–551

```
537 Если (UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>())
539   Вызывает MeshPaintingSubsystem->ClearPaintableMeshComponents()
541   Записывает в VertexProperties->LODIndex значение FMath::Min<int32>(VertexProperties->LODIndex, GetMaxLODIndexToPaint())
542   Записывает в CachedLODIndex значение VertexProperties->LODIndex
543   Записывает в bCachedForceLOD значение VertexProperties->bPaintOnSpecificLOD
545   Объявляет — const int32 PaintLODIndex = VertexProperties->bPaintOnSpecificLOD ? VertexProperties->LODIndex : 0;
547   Объявляет — const int32 UVChannel = 0;
549   Вызывает MeshPaintingSubsystem->CacheSelectionData(PaintLODIndex, UVChannel)
```

<a id="sym-475673"></a>

## UMeshVertexColorPaintingTool::SetAdditionalPaintParameters

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 553 · function

```
void UMeshVertexColorPaintingTool::SetAdditionalPaintParameters(FMeshPaintParameters & InPaintParameters)
```

AST · строки 553–560

```
555 Записывает в InPaintParameters.bWriteRed значение ColorProperties->bWriteRed
556 Записывает в InPaintParameters.bWriteGreen значение ColorProperties->bWriteGreen
557 Записывает в InPaintParameters.bWriteBlue значение ColorProperties->bWriteBlue
558 Записывает в InPaintParameters.bWriteAlpha значение ColorProperties->bWriteAlpha
559 Вызывает InPaintParameters.ApplyVertexDataDelegate.AddUObject(GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>(), &UMeshPaintingSubsystem::ApplyVertexColorPaint)
```

<a id="sym-475674"></a>

## UMeshVertexPaintingTool::GetMaxLODIndexToPaint

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 562 · function

```
int32 UMeshVertexPaintingTool::GetMaxLODIndexToPaint() const
```

AST · строки 562–585

```
565 Объявляет — int32 LODMin = TNumericLimits<int32>::Max();
566 Если (UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>())
568   Объявляет — TArray<UMeshComponent*> SelectedComponents = MeshPaintingSubsystem->GetSelectedMeshComponents();
570   Перебор — for (UMeshComponent* MeshComponent : SelectedComponents)
572     Объявляет — int32 NumMeshLODs = 0;
573     Если (MeshPaintingSubsystem->TryGetNumberOfLODs(MeshComponent, NumMeshLODs))
575       Вызывает ensure(NumMeshLODs > 0)
576       Записывает в LODMin значение FMath::Min(LODMin, NumMeshLODs - 1)
579   Если (LODMin == TNumericLimits<int32>::Max())
581     Записывает в LODMin значение 1
584 Возвращает LODMin
```

<a id="sym-475675"></a>

## UMeshVertexPaintingTool::LODPaintStateChanged

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 588 · function

```
void UMeshVertexPaintingTool::LODPaintStateChanged(const bool bLODPaintingEnabled)
```

AST · строки 588–619

```
590 Объявляет — bool AbortChange = false;
593 Записывает в VertexProperties->bPaintOnSpecificLOD значение bLODPaintingEnabled
595 Если (!bLODPaintingEnabled)
598   Записывает в VertexProperties->LODIndex значение 0
601 Вызывает ApplyForcedLODIndex(bLODPaintingEnabled ? CachedLODIndex : -1)
603 Если (UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>())
605   Объявляет — TArray<UMeshComponent*> PaintableComponents = MeshPaintingSubsystem->GetPaintableMeshComponents();
607   Объявляет — TUniquePtr< FComponentReregisterContext > ComponentReregisterContext;
609   Перебор — for (UMeshComponent* SelectedComponent : PaintableComponents)
611     Если (SelectedComponent)
613       Вызывает ComponentReregisterContext.Reset(new FComponentReregisterContext(SelectedComponent))
617   Вызывает MeshPaintingSubsystem->Refresh()
```

<a id="sym-475676"></a>

## UMeshVertexPaintingTool::ApplyForcedLODIndex

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 621 · function

```
void UMeshVertexPaintingTool::ApplyForcedLODIndex(int32 ForcedLODIndex)
```

AST · строки 621–635

```
623 Если (UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>())
625   Объявляет — TArray<UMeshComponent*> PaintableComponents = MeshPaintingSubsystem->GetPaintableMeshComponents();
627   Перебор — for (UMeshComponent* SelectedComponent : PaintableComponents)
629     Если (SelectedComponent)
631       Вызывает MeshPaintingSubsystem->ForceRenderMeshLOD(SelectedComponent, ForcedLODIndex)
```

<a id="sym-475677"></a>

## UMeshVertexPaintingTool::PaintLODChanged

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 638 · function

```
void UMeshVertexPaintingTool::PaintLODChanged()
```

AST · строки 638–663

```
641 Если (CachedLODIndex != VertexProperties->LODIndex)
643   Записывает в CachedLODIndex значение VertexProperties->LODIndex
644   Вызывает ApplyForcedLODIndex(bCachedForceLOD ? CachedLODIndex : -1)
646   Объявляет — TUniquePtr< FComponentReregisterContext > ComponentReregisterContext;
648   Если (UMeshPaintingSubsystem* MeshPaintingSubsystem = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>())
650     Объявляет — TArray<UMeshComponent*> PaintableComponents = MeshPaintingSubsystem->GetPaintableMeshComponents();
652     Перебор — for (UMeshComponent* SelectedComponent : PaintableComponents)
654       Если (SelectedComponent)
656         Вызывает ComponentReregisterContext.Reset(new FComponentReregisterContext(SelectedComponent))
660     Вызывает MeshPaintingSubsystem->Refresh()
```

<a id="sym-475678"></a>

## UMeshVertexPaintingTool::CycleMeshLODs

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 665 · function

```
void UMeshVertexPaintingTool::CycleMeshLODs(int32 Direction)
```

AST · строки 665–675

```
667 Если (bCachedForceLOD)
669   Объявляет — const int32 MaxLODIndex = GetMaxLODIndexToPaint() + 1;
670   Объявляет — const int32 NewLODIndex = VertexProperties->LODIndex + Direction;
671   Объявляет — const int32 AdjustedLODIndex = NewLODIndex < 0 ? MaxLODIndex + NewLODIndex : NewLODIndex % MaxLODIndex;
672   Записывает в VertexProperties->LODIndex значение AdjustedLODIndex
673   Вызывает PaintLODChanged()
```

<a id="sym-475679"></a>

## UMeshVertexWeightPaintingToolProperties::UMeshVertexWeightPaintingToolProperties

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 677 · function

```
UMeshVertexWeightPaintingToolProperties::UMeshVertexWeightPaintingToolProperties()
```

AST · строки 677–684

```
678 Инициализирует — :UMeshVertexPaintingToolProperties(), TextureWeightType(EMeshPaintWeightTypes::AlphaLerp), PaintTextureWeightIndex(EMeshPaintTextureIndex::TextureOne), EraseTextureWeightIndex(EMeshPaintTextureIndex::TextureTwo)
682 Пустое тело функции.
```

<a id="sym-475680"></a>

## UMeshVertexWeightPaintingTool::UMeshVertexWeightPaintingTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 686 · function

```
UMeshVertexWeightPaintingTool::UMeshVertexWeightPaintingTool()
```

AST · строки 686–689

```
688 Записывает в PropertyClass значение UMeshVertexWeightPaintingToolProperties::StaticClass()
```

<a id="sym-475681"></a>

## UMeshVertexWeightPaintingTool::Setup

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 691 · function

```
void UMeshVertexWeightPaintingTool::Setup()
```

AST · строки 691–699

```
693 Вызывает Super::Setup()
694 Записывает в WeightProperties значение Cast<UMeshVertexWeightPaintingToolProperties>(BrushProperties)
696 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartPaintWeightsTool", "Paint Vertex Weights on selected meshes."), EToolMessageLevel::UserNotification)
```

<a id="sym-475682"></a>

## UMeshVertexWeightPaintingTool::SetAdditionalPaintParameters

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/MeshVertexPaintingTool.cpp, строка 701 · function

```
void UMeshVertexWeightPaintingTool::SetAdditionalPaintParameters(FMeshPaintParameters & InPaintParameters)
```

AST · строки 701–713

```
703 Записывает в InPaintParameters.TotalWeightCount значение (int32)WeightProperties->TextureWeightType
707 Объявляет — const int32 PaintWeightIndex = InPaintParameters.PaintAction == EMeshPaintModeAction::Paint ? (int32)WeightProperties->PaintTextureWeightIndex : (int32)WeightProperties->EraseTextureWeightIndex;
710 Записывает в InPaintParameters.PaintWeightIndex значение FMath::Clamp(PaintWeightIndex, 0, InPaintParameters.TotalWeightCount - 1)
712 Вызывает InPaintParameters.ApplyVertexDataDelegate.AddUObject(GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>(), &UMeshPaintingSubsystem::ApplyVertexWeightPaint)
```

<a id="sym-475683"></a>

## UTexturePaintToolset::CopyTextureToRenderTargetTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/TexturePaintToolset.cpp, строка 26 · function

```
void UTexturePaintToolset::CopyTextureToRenderTargetTexture(UTexture * SourceTexture,UTextureRenderTarget2D * RenderTargetTexture,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 26–108

```
28 Вызывает check(SourceTexture != nullptr)
29 Вызывает check(RenderTargetTexture != nullptr)
34 Объявляет — FTextureRenderTargetResource* RenderTargetResource = RenderTargetTexture->GameThread_GetRenderTargetResource();
35 Вызывает check(RenderTargetResource != nullptr)
38 Объявляет — FCanvas Canvas(RenderTargetResource, nullptr, FGameTime(), FeatureLevel);
40 Объявляет — const uint32 Width = RenderTargetTexture->GetSurfaceWidth();
41 Объявляет — const uint32 Height = RenderTargetTexture->GetSurfaceHeight();
52 Объявляет — FTexture* TextureResource = nullptr;
53 Объявляет — UTexture2D* Texture2D = Cast<UTexture2D>(SourceTexture);
54 Если (Texture2D != nullptr)
56   Записывает в TextureResource значение Texture2D->GetResource()
58 Иначе
60   Объявляет — UTextureRenderTarget2D* TextureRenderTarget2D = Cast<UTextureRenderTarget2D>(SourceTexture);
61   Записывает в TextureResource значение TextureRenderTarget2D->GameThread_GetRenderTargetResource()
63 Вызывает check(TextureResource != nullptr)
67 Объявляет — const float MinU = 0.0f;
68 Объявляет — const float MinV = 0.0f;
69 Объявляет — const float MaxU = 1.0f;
70 Объявляет — const float MaxV = 1.0f;
71 Объявляет — const float MinX = 0.0f;
72 Объявляет — const float MinY = 0.0f;
73 Объявляет — const float MaxX = Width;
74 Объявляет — const float MaxY = Height;
76 Объявляет — FCanvasUVTri Tri1;
77 Объявляет — FCanvasUVTri Tri2;
78 Записывает в Tri1.V0_Pos значение FVector2D(MinX, MinY)
79 Записывает в Tri1.V0_UV значение FVector2D(MinU, MinV)
80 Записывает в Tri1.V1_Pos значение FVector2D(MaxX, MinY)
81 Записывает в Tri1.V1_UV значение FVector2D(MaxU, MinV)
82 Записывает в Tri1.V2_Pos значение FVector2D(MaxX, MaxY)
83 Записывает в Tri1.V2_UV значение FVector2D(MaxU, MaxV)
85 Записывает в Tri2.V0_Pos значение FVector2D(MaxX, MaxY)
86 Записывает в Tri2.V0_UV значение FVector2D(MaxU, MaxV)
87 Записывает в Tri2.V1_Pos значение FVector2D(MinX, MaxY)
88 Записывает в Tri2.V1_UV значение FVector2D(MinU, MaxV)
89 Записывает в Tri2.V2_Pos значение FVector2D(MinX, MinY)
90 Записывает в Tri2.V2_UV значение FVector2D(MinU, MinV)
91 Записывает в Tri1.V0_Color значение Tri1.V1_Color = Tri1.V2_Color = Tri2.V0_Color = Tri2.V1_Color = Tri2.V2_Color = FLinearColor::White
92 Объявляет — TArray< FCanvasUVTri > List;
93 Вызывает List.Add(Tri1)
94 Вызывает List.Add(Tri2)
95 Объявляет — FCanvasTriangleItem TriItem(List, TextureResource);
96 Записывает в TriItem.BlendMode значение SE_BLEND_Opaque
97 Вызывает Canvas.DrawItem(TriItem)
101 Вызывает Canvas.Flush_GameThread(true)
103 Вызывает ENQUEUE_RENDER_COMMAND(UpdateMeshPaintRTCommand)( [RenderTargetResource](FRHICommandListImmediate& RHICmdList) { TransitionAndCopyTexture(RHICmdList, RenderTargetResource->GetRenderTargetTexture(), RenderTargetResource->TextureRHI, {}); })
```

<a id="sym-475684"></a>

## UTexturePaintToolset::CopyTextureToRenderTargetTexture::__anondad4e5fe0102

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/TexturePaintToolset.cpp, строка 105 · function

```
UTexturePaintToolset::CopyTextureToRenderTargetTexture::__anondad4e5fe0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — [RenderTargetResource]
106 Вызывает TransitionAndCopyTexture(RHICmdList, RenderTargetResource->GetRenderTargetTexture(), RenderTargetResource->TextureRHI, {})
```

<a id="sym-475685"></a>

## UTexturePaintToolset::GenerateSeamMask

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/TexturePaintToolset.cpp, строка 110 · function

```
bool UTexturePaintToolset::GenerateSeamMask(UMeshComponent * MeshComponent,int32 UVSet,UTextureRenderTarget2D * SeamRenderTexture,UTexture2D * Texture,UTextureRenderTarget2D * RenderTargetTexture)
```

AST · строки 110–292

```
112 Объявляет — UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(MeshComponent);
113 Если (StaticMeshComponent == nullptr)
115   Возвращает false
118 Объявляет — const int32 PaintingMeshLODIndex = 0;
120 Вызывает check(StaticMeshComponent != nullptr)
121 Вызывает check(StaticMeshComponent->GetStaticMesh() != nullptr)
122 Вызывает check(SeamRenderTexture != nullptr)
123 Вызывает check(StaticMeshComponent->GetStaticMesh()->GetRenderData()->LODResources[PaintingMeshLODIndex].VertexBuffers.StaticMeshVertexBuffer.GetNumTexCoords() > (uint32)UVSet)
125 Объявляет — bool RetVal = false;
127 Объявляет — FStaticMeshLODResources& LODModel = StaticMeshComponent->GetStaticMesh()->GetRenderData()->LODResources[PaintingMeshLODIndex];
129 Объявляет — const uint32 Width = SeamRenderTexture->GetSurfaceWidth();
130 Объявляет — const uint32 Height = SeamRenderTexture->GetSurfaceHeight();
135 Объявляет — FTextureRenderTargetResource* RenderTargetResource = SeamRenderTexture->GameThread_GetRenderTargetResource();
136 Вызывает check(RenderTargetResource != nullptr)
138 Объявляет — const bool bIsMeshPaintTexture = MeshComponent->GetMeshPaintTexture() == Texture;
140 Объявляет — const int32 NumElements = StaticMeshComponent->GetNumMaterials();
141 Объявляет — UTexture2D* TargetTexture2D = Texture;
145 Объявляет — TArray<bool> ElementUsesTargetTexture;
146 Объявляет — bool bAnyElementUsesTargetTexture = false;
147 Вызывает ElementUsesTargetTexture.AddZeroed(NumElements)
148 Цикл — for (int32 ElementIndex = 0; ElementIndex < NumElements; ElementIndex++)
150   Записывает в ElementUsesTargetTexture[ElementIndex] значение false
152   Объявляет — UMaterialInterface* ElementMat = StaticMeshComponent->GetMaterial(ElementIndex);
153   Если (ElementMat != nullptr)
155     Если (bIsMeshPaintTexture)
157       Обновляет ElementUsesTargetTexture[ElementIndex] операцией |= с ElementMat->HasMeshPaintTexture()
159     Иначе
161       Обновляет ElementUsesTargetTexture[ElementIndex] операцией |= с DoesMaterialUseTexture(ElementMat, TargetTexture2D)
163       Если (ElementUsesTargetTexture[ElementIndex] == false && RenderTargetTexture != nullptr)
167         Обновляет ElementUsesTargetTexture[ElementIndex] операцией |= с DoesMaterialUseTexture(ElementMat, RenderTargetTexture)
175   Обновляет bAnyElementUsesTargetTexture операцией |= с ElementUsesTargetTexture[ElementIndex]
180 Объявляет — FCanvas Canvas(RenderTargetResource, nullptr, FGameTime(), GEditor->GetEditorWorldContext().World()->GetFeatureLevel());
181 Вызывает Canvas.Clear(FLinearColor::White)
183 Объявляет — FIndexArrayView Indices = LODModel.IndexBuffer.GetArrayView();
185 Объявляет — TArray<FCanvasUVTri> TriList;
186 Цикл — for (int32 ElementIndex = 0; ElementIndex < NumElements; ++ElementIndex)
188   Объявляет — FStaticMeshSection& Element = LODModel.Sections[ElementIndex];
190   Если (ElementUsesTargetTexture[Element.MaterialIndex] || !bAnyElementUsesTargetTexture)
192     Цикл — for (uint32 TriIndex = Element.FirstIndex / 3u; TriIndex < Element.FirstIndex / 3u + Element.NumTriangles; ++TriIndex)
195       Объявляет — FVector2D TriUVs[3];
196       Объявляет — FVector2D UVMin(99999.9f, 99999.9f);
197       Объявляет — FVector2D UVMax(-99999.9f, -99999.9f);
198       Цикл — for (int32 TriVertexNum = 0; TriVertexNum < 3; ++TriVertexNum)
200         Объявляет — const int32 VertexIndex = Indices[TriIndex * 3 + TriVertexNum];
201         Записывает в TriUVs[TriVertexNum] значение FVector2D(LODModel.VertexBuffers.StaticMeshVertexBuffer.GetVertexUV(VertexIndex, UVSet))
204         Объявляет — float U = TriUVs[TriVertexNum].X;
205         Объявляет — float V = TriUVs[TriVertexNum].Y;
207         Если (U < UVMin.X)
209           Записывает в UVMin.X значение U
211         Если (U > UVMax.X)
213           Записывает в UVMax.X значение U
215         Если (V < UVMin.Y)
217           Записывает в UVMin.Y значение V
219         Если (V > UVMax.Y)
221           Записывает в UVMax.Y значение V
226       Объявляет — FVector2D UVOffset(0.0f, 0.0f);
227       Если (UVMax.X > 1.0f)
229         Записывает в UVOffset.X значение -FMath::FloorToInt(UVMin.X)
231       Иначе
231         Если (UVMin.X < 0.0f)
233           Записывает в UVOffset.X значение 1.0f + FMath::FloorToInt(-UVMax.X)
236       Если (UVMax.Y > 1.0f)
238         Записывает в UVOffset.Y значение -FMath::FloorToInt(UVMin.Y)
240       Иначе
240         Если (UVMin.Y < 0.0f)
242           Записывает в UVOffset.Y значение 1.0f + FMath::FloorToInt(-UVMax.Y)
249       Объявляет — FVector2D TrianglePoints[3];
250       Цикл — for (int32 TriVertexNum = 0; TriVertexNum < 3; ++TriVertexNum)
252         Обновляет TriUVs[TriVertexNum].X операцией += с UVOffset.X
253         Обновляет TriUVs[TriVertexNum].Y операцией += с UVOffset.Y
255         Записывает в TrianglePoints[TriVertexNum].X значение TriUVs[TriVertexNum].X * Width
256         Записывает в TrianglePoints[TriVertexNum].Y значение TriUVs[TriVertexNum].Y * Height
259       Объявляет — FCanvasUVTri& Tri = TriList.Emplace_GetRef();
260       Записывает в Tri.V0_Pos значение TrianglePoints[0]
261       Записывает в Tri.V0_UV значение TriUVs[0]
262       Записывает в Tri.V0_Color значение FLinearColor::Black
263       Записывает в Tri.V1_Pos значение TrianglePoints[1]
264       Записывает в Tri.V1_UV значение TriUVs[1]
265       Записывает в Tri.V1_Color значение FLinearColor::Black
266       Записывает в Tri.V2_Pos значение TrianglePoints[2]
267       Записывает в Tri.V2_UV значение TriUVs[2]
268       Записывает в Tri.V2_Color значение FLinearColor::Black
273 Если (TriList.Num())
276   Объявляет — FCanvasTriangleItem TriItem(TriList, RenderTargetResource);
277   Записывает в TriItem.BlendMode значение SE_BLEND_Opaque
279   Вызывает Canvas.DrawItem(TriItem)
281   Вызывает Canvas.Flush_GameThread(true)
285 Вызывает ENQUEUE_RENDER_COMMAND(UpdateMeshPaintRTCommand5)( [RenderTargetResource](FRHICommandListImmediate& RHICmdList) { TransitionAndCopyTexture(RHICmdList, RenderTargetResource->GetRenderTargetTexture(), RenderTargetResource->TextureRHI, {}); })
291 Возвращает RetVal
```

<a id="sym-475686"></a>

## UTexturePaintToolset::GenerateSeamMask::__anondad4e5fe0202

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/TexturePaintToolset.cpp, строка 287 · function

```
UTexturePaintToolset::GenerateSeamMask::__anondad4e5fe0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — [RenderTargetResource]
288 Вызывает TransitionAndCopyTexture(RHICmdList, RenderTargetResource->GetRenderTargetTexture(), RenderTargetResource->TextureRHI, {})
```

<a id="sym-475687"></a>

## UTexturePaintToolset::GetMaxSupportedBytesPerPixelForPainting

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/TexturePaintToolset.cpp, строка 294 · function

```
int32 UTexturePaintToolset::GetMaxSupportedBytesPerPixelForPainting()
```

AST · строки 294–297

```
296 Возвращает GPixelFormats[GetTempUncompressedTexturePixelFormat()].BlockBytes
```

<a id="sym-475688"></a>

## UTexturePaintToolset::GetTempUncompressedTexturePixelFormat

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/TexturePaintToolset.cpp, строка 299 · function

```
EPixelFormat UTexturePaintToolset::GetTempUncompressedTexturePixelFormat()
```

AST · строки 299–302

```
301 Возвращает EPixelFormat::PF_B8G8R8A8
```

<a id="sym-475689"></a>

## UTexturePaintToolset::CreateScratchUncompressedTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/TexturePaintToolset.cpp, строка 304 · function

```
UTexture2D * UTexturePaintToolset::CreateScratchUncompressedTexture(UTexture2D * SourceTexture)
```

AST · строки 304–328

```
306 Вызывает check(SourceTexture->Source.IsValid())
309 Объявляет — FImage SourceImage;
310 Вызывает SourceTexture->Source.GetMipImage(SourceImage, 0)
311 Вызывает SourceImage.ChangeFormat(ERawImageFormat::BGRA8, SourceImage.GetGammaSpace())
314 Объявляет — UTexture2D* NewTexture2D = NewObject<UTexture2D>(GetTransientPackage(), NAME_None, RF_Transient | RF_Transactional);
317 Вызывает NewTexture2D->Source.Init(SourceImage)
320 Записывает в NewTexture2D->SRGB значение SourceTexture->SRGB
321 Записывает в NewTexture2D->CompressionNone значение true
322 Записывает в NewTexture2D->MipGenSettings значение TMGS_NoMipmaps
323 Записывает в NewTexture2D->CompressionSettings значение TC_Default
326 Вызывает NewTexture2D->UpdateResource()
327 Возвращает NewTexture2D
```

<a id="sym-475690"></a>

## UTexturePaintToolset::SetupInitialRenderTargetData

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/TexturePaintToolset.cpp, строка 331 · function

```
void UTexturePaintToolset::SetupInitialRenderTargetData(UTexture2D * InTextureSource,UTextureRenderTarget2D * InRenderTarget)
```

AST · строки 331–364

```
333 Вызывает check(InTextureSource != nullptr)
334 Вызывает check(InRenderTarget != nullptr)
336 Если (InTextureSource->Source.IsValid())
343   Объявляет — UTexture2D* TempSourceArtTexture = CreateScratchUncompressedTexture(InTextureSource);
344   Вызывает check(TempSourceArtTexture != nullptr)
346   Ветка препроцессора — #if WITH_EDITOR
348     Вызывает TempSourceArtTexture->BlockOnAnyAsyncBuild()
352   Вызывает CopyTextureToRenderTargetTexture(TempSourceArtTexture, InRenderTarget, GEditor->GetEditorWorldContext().World()->GetFeatureLevel())
357 Иначе
361   Вызывает check(InTextureSource->IsFullyStreamedIn())
362   Вызывает CopyTextureToRenderTargetTexture(InTextureSource, InRenderTarget, GEditor->GetEditorWorldContext().World()->GetFeatureLevel())
```

<a id="sym-475691"></a>

## UTexturePaintToolset::FindMaterialIndicesUsingTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/TexturePaintToolset.cpp, строка 366 · function

```
void UTexturePaintToolset::FindMaterialIndicesUsingTexture(const UTexture * Texture,const UMeshComponent * MeshComponent,TArray<int32> & OutIndices)
```

AST · строки 366–393

```
368 Вызывает checkf(Texture && MeshComponent, TEXT("Invalid Texture of MeshComponent"))
370 Объявляет — const bool bIsMeshPaintTexture = MeshComponent->GetMeshPaintTexture() == Texture;
372 Объявляет — const int32 NumMaterials = MeshComponent->GetNumMaterials();
373 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumMaterials; ++MaterialIndex)
375   Объявляет — const UMaterialInterface* MaterialInterface = MeshComponent->GetMaterial(MaterialIndex);
376   Если (MaterialInterface)
378     Объявляет — bool bUsesTexture = false;
379     Если (bIsMeshPaintTexture)
381       Записывает в bUsesTexture значение MaterialInterface->HasMeshPaintTexture()
383     Иначе
385       Записывает в bUsesTexture значение DoesMaterialUseTexture(MaterialInterface, Texture)
387     Если (bUsesTexture)
389       Вызывает OutIndices.AddUnique(MaterialIndex)
```

<a id="sym-475692"></a>

## UTexturePaintToolset::RetrieveMeshSectionsForTextures

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/TexturePaintToolset.cpp, строка 395 · function

```
void UTexturePaintToolset::RetrieveMeshSectionsForTextures(const UMeshComponent * MeshComponent,int32 LODIndex,TArray<const UTexture * > Textures,TArray<FTexturePaintMeshSectionInfo> & OutSectionInfo)
```

AST · строки 395–408

```
398 Объявляет — TArray<int32> MaterialIndices;
399 Перебор — for (const UTexture* Texture : Textures)
401   Вызывает UTexturePaintToolset::FindMaterialIndicesUsingTexture(Texture, MeshComponent, MaterialIndices)
404 Если (MaterialIndices.Num())
406   Вызывает UTexturePaintToolset::RetrieveMeshSectionsForMaterialIndices(MeshComponent, LODIndex, MaterialIndices, OutSectionInfo)
```

<a id="sym-475693"></a>

## UTexturePaintToolset::RetrieveMeshSectionsForMaterialIndices

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/TexturePaintToolset.cpp, строка 410 · function

```
void UTexturePaintToolset::RetrieveMeshSectionsForMaterialIndices(const UMeshComponent * MeshComponent,int32 LODIndex,const TArray<int32> & MaterialIndices,TArray<FTexturePaintMeshSectionInfo> & OutSectionInfo)
```

AST · строки 410–453

```
412 Если (const UStaticMeshComponent* StaticMeshComponent = Cast<const UStaticMeshComponent>(MeshComponent))
414   Объявляет — const UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
416   Если (StaticMesh)
419     Вызывает check(StaticMeshComponent->GetStaticMesh()->GetNumLODs() > (int32)LODIndex)
420     Объявляет — const FStaticMeshLODResources& LODModel = StaticMeshComponent->GetStaticMesh()->GetRenderData()->LODResources[LODIndex];
421     Объявляет — const int32 NumSections = LODModel.Sections.Num();
423     Объявляет — FTexturePaintMeshSectionInfo Info;
424     Перебор — for ( const FStaticMeshSection& Section : LODModel.Sections)
426       Объявляет — const bool bSectionUsesTexture = MaterialIndices.Contains(Section.MaterialIndex);
427       Если (bSectionUsesTexture)
429         Записывает в Info.FirstIndex значение (Section.FirstIndex / 3)
430         Записывает в Info.LastIndex значение Info.FirstIndex + Section.NumTriangles
431         Вызывает OutSectionInfo.Add(Info)
436 Иначе
436   Если (const USkeletalMeshComponent* SkeletalMeshComponent = Cast<const USkeletalMeshComponent>(MeshComponent))
438     Объявляет — const USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
439     Если (SkeletalMesh)
441       Объявляет — const FSkeletalMeshRenderData* Resource = SkeletalMesh->GetResourceForRendering();
442       Вызывает checkf(Resource->LODRenderData.IsValidIndex(LODIndex), TEXT("Invalid index %i for LOD models in Skeletal Mesh"), LODIndex)
443       Объявляет — const FSkeletalMeshLODRenderData& LODData = Resource->LODRenderData[LODIndex];
444       Объявляет — FTexturePaintMeshSectionInfo Info;
445       Перебор — for (const FSkelMeshRenderSection& Section : LODData.RenderSections)
447         Записывает в Info.FirstIndex значение Section.BaseIndex
448         Записывает в Info.LastIndex значение (Section.BaseIndex / 3) + Section.NumTriangles
449         Вызывает OutSectionInfo.Add(Info)
```

<a id="sym-475694"></a>

## UTexturePaintToolset::RetrieveTexturesForComponent

Plugins/MeshPainting/Source/MeshPaintingToolset/Private/TexturePaintToolset.cpp, строка 455 · function

```
void UTexturePaintToolset::RetrieveTexturesForComponent(const UMeshComponent * Component,IMeshPaintComponentAdapter * Adapter,int32 & OutDefaultIndex,TArray<FPaintableTexture> & OutTextures)
```

AST · строки 455–477

```
457 Записывает в OutDefaultIndex значение INDEX_NONE
459 Если (Component && Adapter)
462   Объявляет — TArray<UMaterialInterface*> UsedMaterials;
463   Вызывает Component->GetUsedMaterials(UsedMaterials)
465   Цикл — for (int32 MaterialIndex = 0; MaterialIndex < UsedMaterials.Num(); ++MaterialIndex)
467     Объявляет — int32 OutDefaultIndexForMaterial = INDEX_NONE;
468     Вызывает Adapter->QueryPaintableTextures(MaterialIndex, OutDefaultIndexForMaterial, OutTextures)
471     Если (OutDefaultIndex == INDEX_NONE && OutDefaultIndexForMaterial != INDEX_NONE)
473       Записывает в OutDefaultIndex значение OutDefaultIndexForMaterial
```

<a id="sym-475695"></a>

## FBaseMeshPaintComponentAdapter::Initialize

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/BaseMeshPaintComponentAdapter.h, строка 20 · prototype

```
UE_API bool FBaseMeshPaintComponentAdapter::Initialize()
```

[Разбор связанной реализации](symbols-0476.md#sym-475376)

Комментарий исходника

```
Start IMeshPaintGeometryAdapter Overrides
```

<a id="sym-475696"></a>

## FBaseMeshPaintComponentAdapter::GetMeshVertices

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/BaseMeshPaintComponentAdapter.h, строка 21 · prototype

```
UE_API const TArray<FVector> & FBaseMeshPaintComponentAdapter::GetMeshVertices() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475378)

<a id="sym-475697"></a>

## FBaseMeshPaintComponentAdapter::GetMeshIndices

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/BaseMeshPaintComponentAdapter.h, строка 22 · prototype

```
UE_API const TArray<uint32> & FBaseMeshPaintComponentAdapter::GetMeshIndices() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475379)

<a id="sym-475698"></a>

## FBaseMeshPaintComponentAdapter::GetVertexPosition

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/BaseMeshPaintComponentAdapter.h, строка 23 · prototype

```
UE_API void FBaseMeshPaintComponentAdapter::GetVertexPosition(int32 VertexIndex,FVector & OutVertex) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475380)

<a id="sym-475699"></a>

## FBaseMeshPaintComponentAdapter::SphereIntersectTriangles

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/BaseMeshPaintComponentAdapter.h, строка 24 · prototype

```
UE_API TArray<uint32> FBaseMeshPaintComponentAdapter::SphereIntersectTriangles(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475381)

<a id="sym-475700"></a>

## FBaseMeshPaintComponentAdapter::GetInfluencedVertexIndices

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/BaseMeshPaintComponentAdapter.h, строка 25 · prototype

```
UE_API void FBaseMeshPaintComponentAdapter::GetInfluencedVertexIndices(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing,TSet<int32> & InfluencedVertices) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475383)

<a id="sym-475701"></a>

## FBaseMeshPaintComponentAdapter::GetInfluencedVertexData

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/BaseMeshPaintComponentAdapter.h, строка 26 · prototype

```
UE_API void FBaseMeshPaintComponentAdapter::GetInfluencedVertexData(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing,TArray<TPair<int32,FVector>> & OutData) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475384)

<a id="sym-475702"></a>

## FBaseMeshPaintComponentAdapter::SphereIntersectVertices

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/BaseMeshPaintComponentAdapter.h, строка 27 · prototype

```
UE_API TArray<FVector> FBaseMeshPaintComponentAdapter::SphereIntersectVertices(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475385)

<a id="sym-475703"></a>

## FBaseMeshPaintComponentAdapter::RayIntersectAdapter

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/BaseMeshPaintComponentAdapter.h, строка 28 · prototype

```
UE_API bool FBaseMeshPaintComponentAdapter::RayIntersectAdapter(UE::Geometry::FIndex3i & HitTriangle,FVector & HitPosition,const FVector Start,const FVector End) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475386)

<a id="sym-475704"></a>

## FBaseMeshPaintComponentAdapter::GetReferencerName

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/BaseMeshPaintComponentAdapter.h, строка 31 · function

```
FString FBaseMeshPaintComponentAdapter::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FBaseMeshPaintComponentAdapter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает TEXT("FBaseMeshPaintComponentAdapter")
```

<a id="sym-475705"></a>

## FBaseMeshPaintComponentAdapter::InitializeVertexData

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/BaseMeshPaintComponentAdapter.h, строка 36 · prototype

```
bool FBaseMeshPaintComponentAdapter::InitializeVertexData()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475706"></a>

## FBaseMeshPaintComponentAdapter::BuildOctree

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/BaseMeshPaintComponentAdapter.h, строка 38 · prototype

```
UE_API bool FBaseMeshPaintComponentAdapter::BuildOctree()
```

[Разбор связанной реализации](symbols-0476.md#sym-475377)

<a id="sym-475707"></a>

## IMeshPaintComponentAdapter::Construct

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 32 · prototype

```
bool IMeshPaintComponentAdapter::Construct(UMeshComponent * InComponent,int32 MeshLODIndex)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475708"></a>

## IMeshPaintComponentAdapter::~IMeshPaintComponentAdapter

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 35 · prototype

```
IMeshPaintComponentAdapter::~IMeshPaintComponentAdapter()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-475709"></a>

## IMeshPaintComponentAdapter::Initialize

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 38 · prototype

```
bool IMeshPaintComponentAdapter::Initialize()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475710"></a>

## IMeshPaintComponentAdapter::OnAdded

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 41 · prototype

```
void IMeshPaintComponentAdapter::OnAdded()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475711"></a>

## IMeshPaintComponentAdapter::OnRemoved

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 44 · prototype

```
void IMeshPaintComponentAdapter::OnRemoved()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475712"></a>

## IMeshPaintComponentAdapter::IsValid

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 47 · prototype

```
bool IMeshPaintComponentAdapter::IsValid() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475713"></a>

## IMeshPaintComponentAdapter::SupportsTexturePaint

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 50 · prototype

```
bool IMeshPaintComponentAdapter::SupportsTexturePaint() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475714"></a>

## IMeshPaintComponentAdapter::SupportsTextureColorPaint

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 53 · prototype

```
bool IMeshPaintComponentAdapter::SupportsTextureColorPaint() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475715"></a>

## IMeshPaintComponentAdapter::SupportsVertexPaint

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 56 · prototype

```
bool IMeshPaintComponentAdapter::SupportsVertexPaint() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475716"></a>

## IMeshPaintComponentAdapter::GetNumUVChannels

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 59 · prototype

```
int32 IMeshPaintComponentAdapter::GetNumUVChannels() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475717"></a>

## IMeshPaintComponentAdapter::LineTraceComponent

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 62 · prototype

```
bool IMeshPaintComponentAdapter::LineTraceComponent(struct FHitResult & OutHit,const FVector Start,const FVector End,const struct FCollisionQueryParams & Params) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475718"></a>

## IMeshPaintComponentAdapter::QueryPaintableTextures

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 65 · prototype

```
void IMeshPaintComponentAdapter::QueryPaintableTextures(int32 MaterialIndex,int32 & OutDefaultIndex,TArray<struct FPaintableTexture> & InOutTextureList)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475719"></a>

## IMeshPaintComponentAdapter::ApplyOrRemoveTextureOverride

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 68 · prototype

```
void IMeshPaintComponentAdapter::ApplyOrRemoveTextureOverride(UTexture * SourceTexture,UTexture * OverrideTexture,FMaterialUpdateContext & MaterialUpdateContext) const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475720"></a>

## IMeshPaintComponentAdapter::ApplyOrRemoveTextureOverride

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 71 · prototype

```
void IMeshPaintComponentAdapter::ApplyOrRemoveTextureOverride(UTexture * SourceTexture,UTexture * OverrideTexture) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475390)

<a id="sym-475721"></a>

## IMeshPaintComponentAdapter::GetMeshVertices

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 74 · prototype

```
const TArray<FVector> & IMeshPaintComponentAdapter::GetMeshVertices() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475722"></a>

## IMeshPaintComponentAdapter::GetMeshIndices

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 77 · prototype

```
const TArray<uint32> & IMeshPaintComponentAdapter::GetMeshIndices() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475723"></a>

## IMeshPaintComponentAdapter::GetVertexPosition

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 80 · prototype

```
void IMeshPaintComponentAdapter::GetVertexPosition(int32 VertexIndex,FVector & OutVertex) const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475724"></a>

## IMeshPaintComponentAdapter::SetVertexColor

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 83 · prototype

```
void IMeshPaintComponentAdapter::SetVertexColor(int32 VertexIndex,FColor Color,bool bInstance=true)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475725"></a>

## IMeshPaintComponentAdapter::GetTextureCoordinate

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 86 · prototype

```
void IMeshPaintComponentAdapter::GetTextureCoordinate(int32 VertexIndex,int32 ChannelIndex,FVector2D & OutTextureCoordinate) const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475726"></a>

## IMeshPaintComponentAdapter::GetVertexColor

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 89 · prototype

```
void IMeshPaintComponentAdapter::GetVertexColor(int32 VertexIndex,FColor & OutColor,bool bInstance=true) const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475727"></a>

## IMeshPaintComponentAdapter::GetComponentToWorldMatrix

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 92 · prototype

```
FMatrix IMeshPaintComponentAdapter::GetComponentToWorldMatrix() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475728"></a>

## IMeshPaintComponentAdapter::PreEdit

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 95 · prototype

```
void IMeshPaintComponentAdapter::PreEdit()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475729"></a>

## IMeshPaintComponentAdapter::PostEdit

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 98 · prototype

```
void IMeshPaintComponentAdapter::PostEdit()
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475730"></a>

## IMeshPaintComponentAdapter::DefaultQueryPaintableTextures

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 101 · prototype

```
UE_API void IMeshPaintComponentAdapter::DefaultQueryPaintableTextures(int32 MaterialIndex,const UMeshComponent * MeshComponent,int32 & OutDefaultIndex,TArray<struct FPaintableTexture> & InOutTextureList)
```

[Разбор связанной реализации](symbols-0476.md#sym-475389)

Комментарий исходника

```
Default functionality for querying textures from a mesh component which are suitable for texture painting
```

<a id="sym-475731"></a>

## IMeshPaintComponentAdapter::SphereIntersectTriangles

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 104 · prototype

```
TArray<uint32> IMeshPaintComponentAdapter::SphereIntersectTriangles(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing) const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475732"></a>

## IMeshPaintComponentAdapter::GetInfluencedVertexIndices

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 107 · prototype

```
void IMeshPaintComponentAdapter::GetInfluencedVertexIndices(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing,TSet<int32> & InfluencedVertices) const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475733"></a>

## IMeshPaintComponentAdapter::GetInfluencedVertexData

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 110 · prototype

```
void IMeshPaintComponentAdapter::GetInfluencedVertexData(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing,TArray<TPair<int32,FVector>> & OutData) const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475734"></a>

## IMeshPaintComponentAdapter::SphereIntersectVertices

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 113 · prototype

```
TArray<FVector> IMeshPaintComponentAdapter::SphereIntersectVertices(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing) const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475735"></a>

## IMeshPaintComponentAdapter::RayIntersectAdapter

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 116 · prototype

```
bool IMeshPaintComponentAdapter::RayIntersectAdapter(UE::Geometry::FIndex3i & HitTriangle,FVector & HitPosition,const FVector Start,const FVector End) const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475736"></a>

## UE::MeshPaintingToolset::FDefaultTextureOverride::ApplyOrRemoveTextureOverride

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 129 · prototype

```
UE_API void UE::MeshPaintingToolset::FDefaultTextureOverride::ApplyOrRemoveTextureOverride(UMeshComponent * InMeshComponent,UTexture * SourceTexture,UTexture * OverrideTexture,FMaterialUpdateContext & MaterialUpdateContext) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475404)

<a id="sym-475737"></a>

## UE::MeshPaintingToolset::FDefaultTextureOverride::ApplyOrRemoveTextureOverride

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 131 · prototype

```
UE_API void UE::MeshPaintingToolset::FDefaultTextureOverride::ApplyOrRemoveTextureOverride(UMeshComponent * InMeshComponent,UTexture * SourceTexture,UTexture * OverrideTexture) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475405)

<a id="sym-475738"></a>

## UE::MeshPaintingToolset::FDefaultTextureOverride::~FDefaultTextureOverride

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 133 · prototype

```
UE_API UE::MeshPaintingToolset::FDefaultTextureOverride::~FDefaultTextureOverride()
```

[Разбор связанной реализации](symbols-0476.md#sym-475406)

<a id="sym-475739"></a>

## UE::MeshPaintingToolset::FDefaultTextureOverride::FDefaultTextureOverride

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 135 · prototype

```
UE::MeshPaintingToolset::FDefaultTextureOverride::FDefaultTextureOverride()
```

Явное объявление · строки 135–135

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-475740"></a>

## UE::MeshPaintingToolset::FDefaultTextureOverride::FDefaultTextureOverride

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 137 · prototype

```
UE_API UE::MeshPaintingToolset::FDefaultTextureOverride::FDefaultTextureOverride(const FDefaultTextureOverride & InOther)
```

[Разбор связанной реализации](symbols-0476.md#sym-475400)

<a id="sym-475741"></a>

## UE::MeshPaintingToolset::FDefaultTextureOverride::FDefaultTextureOverride

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 138 · prototype

```
UE_API UE::MeshPaintingToolset::FDefaultTextureOverride::FDefaultTextureOverride(FDefaultTextureOverride && InOther)
```

[Разбор связанной реализации](symbols-0476.md#sym-475401)

<a id="sym-475742"></a>

## UE::MeshPaintingToolset::FDefaultTextureOverride::operator =

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 140 · prototype

```
UE_API FDefaultTextureOverride & UE::MeshPaintingToolset::FDefaultTextureOverride::operator =(const FDefaultTextureOverride & InOther)
```

[Разбор связанной реализации](symbols-0476.md#sym-475402)

<a id="sym-475743"></a>

## UE::MeshPaintingToolset::FDefaultTextureOverride::operator =

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/IMeshPaintComponentAdapter.h, строка 141 · prototype

```
UE_API FDefaultTextureOverride & UE::MeshPaintingToolset::FDefaultTextureOverride::operator =(FDefaultTextureOverride && InOther)
```

[Разбор связанной реализации](symbols-0476.md#sym-475403)

<a id="sym-475744"></a>

## FMeshPaintComponentAdapterFactory::CreateAdapterForMesh

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintAdapterFactory.h, строка 19 · prototype

```
UE_API TSharedPtr<class IMeshPaintComponentAdapter> FMeshPaintComponentAdapterFactory::CreateAdapterForMesh(UMeshComponent * InComponent,int32 InPaintingMeshLODIndex)
```

[Разбор связанной реализации](symbols-0476.md#sym-475407)

<a id="sym-475745"></a>

## FMeshPaintComponentAdapterFactory::InitializeAdapterGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintAdapterFactory.h, строка 20 · prototype

```
UE_API void FMeshPaintComponentAdapterFactory::InitializeAdapterGlobals()
```

[Разбор связанной реализации](symbols-0476.md#sym-475408)

<a id="sym-475746"></a>

## FMeshPaintComponentAdapterFactory::AddReferencedObjectsGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintAdapterFactory.h, строка 21 · prototype

```
UE_API void FMeshPaintComponentAdapterFactory::AddReferencedObjectsGlobals(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0476.md#sym-475409)

<a id="sym-475747"></a>

## FMeshPaintComponentAdapterFactory::CleanupGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintAdapterFactory.h, строка 22 · prototype

```
UE_API void FMeshPaintComponentAdapterFactory::CleanupGlobals()
```

[Разбор связанной реализации](symbols-0476.md#sym-475410)

<a id="sym-475748"></a>

## IMeshPaintComponentAdapterFactory::Construct

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintComponentAdapterFactory.h, строка 17 · prototype

```
TSharedPtr<IMeshPaintComponentAdapter> IMeshPaintComponentAdapterFactory::Construct(UMeshComponent * InComponent,int32 InMeshLODIndex) const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475749"></a>

## IMeshPaintComponentAdapterFactory::InitializeAdapterGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintComponentAdapterFactory.h, строка 18 · prototype

```
void IMeshPaintComponentAdapterFactory::InitializeAdapterGlobals()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475750"></a>

## IMeshPaintComponentAdapterFactory::AddReferencedObjectsGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintComponentAdapterFactory.h, строка 19 · prototype

```
void IMeshPaintComponentAdapterFactory::AddReferencedObjectsGlobals(FReferenceCollector & Collector)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475751"></a>

## IMeshPaintComponentAdapterFactory::CleanupGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintComponentAdapterFactory.h, строка 20 · prototype

```
void IMeshPaintComponentAdapterFactory::CleanupGlobals()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-475752"></a>

## IMeshPaintComponentAdapterFactory::~IMeshPaintComponentAdapterFactory

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintComponentAdapterFactory.h, строка 21 · prototype

```
IMeshPaintComponentAdapterFactory::~IMeshPaintComponentAdapterFactory()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-475753"></a>

## FMeshPaintGeometryCollectionComponentAdapter::InitializeAdapterGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 23 · prototype

```
UE_API void FMeshPaintGeometryCollectionComponentAdapter::InitializeAdapterGlobals()
```

[Разбор связанной реализации](symbols-0476.md#sym-475422)

<a id="sym-475754"></a>

## FMeshPaintGeometryCollectionComponentAdapter::AddReferencedObjectsGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 24 · prototype

```
UE_API void FMeshPaintGeometryCollectionComponentAdapter::AddReferencedObjectsGlobals(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0476.md#sym-475423)

<a id="sym-475755"></a>

## FMeshPaintGeometryCollectionComponentAdapter::CleanupGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 25 · prototype

```
UE_API void FMeshPaintGeometryCollectionComponentAdapter::CleanupGlobals()
```

[Разбор связанной реализации](symbols-0476.md#sym-475425)

<a id="sym-475756"></a>

## FMeshPaintGeometryCollectionComponentAdapter::Construct

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 27 · prototype

```
UE_API bool FMeshPaintGeometryCollectionComponentAdapter::Construct(UMeshComponent * InComponent,int32 InMeshLODIndex)
```

[Разбор связанной реализации](symbols-0476.md#sym-475414)

Комментарий исходника

```
Start IMeshPaintGeometryAdapter Overrides
```

<a id="sym-475757"></a>

## FMeshPaintGeometryCollectionComponentAdapter::~FMeshPaintGeometryCollectionComponentAdapter

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 28 · prototype

```
UE_API FMeshPaintGeometryCollectionComponentAdapter::~FMeshPaintGeometryCollectionComponentAdapter()
```

[Разбор связанной реализации](symbols-0476.md#sym-475415)

<a id="sym-475758"></a>

## FMeshPaintGeometryCollectionComponentAdapter::Initialize

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 29 · prototype

```
UE_API bool FMeshPaintGeometryCollectionComponentAdapter::Initialize()
```

[Разбор связанной реализации](symbols-0476.md#sym-475418)

<a id="sym-475759"></a>

## FMeshPaintGeometryCollectionComponentAdapter::OnAdded

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 30 · prototype

```
UE_API void FMeshPaintGeometryCollectionComponentAdapter::OnAdded()
```

[Разбор связанной реализации](symbols-0476.md#sym-475426)

<a id="sym-475760"></a>

## FMeshPaintGeometryCollectionComponentAdapter::OnRemoved

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 31 · prototype

```
UE_API void FMeshPaintGeometryCollectionComponentAdapter::OnRemoved()
```

[Разбор связанной реализации](symbols-0476.md#sym-475427)

<a id="sym-475761"></a>

## FMeshPaintGeometryCollectionComponentAdapter::IsValid

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 32 · prototype

```
UE_API bool FMeshPaintGeometryCollectionComponentAdapter::IsValid() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475420)

<a id="sym-475762"></a>

## FMeshPaintGeometryCollectionComponentAdapter::SupportsTexturePaint

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 33 · function

```
bool FMeshPaintGeometryCollectionComponentAdapter::SupportsTexturePaint() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает IsValid()
```

<a id="sym-475763"></a>

## FMeshPaintGeometryCollectionComponentAdapter::SupportsTextureColorPaint

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 34 · function

```
bool FMeshPaintGeometryCollectionComponentAdapter::SupportsTextureColorPaint() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-475764"></a>

## FMeshPaintGeometryCollectionComponentAdapter::SupportsVertexPaint

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 35 · function

```
bool FMeshPaintGeometryCollectionComponentAdapter::SupportsVertexPaint() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает IsValid()
```

<a id="sym-475765"></a>

## FMeshPaintGeometryCollectionComponentAdapter::GetNumUVChannels

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 36 · prototype

```
UE_API int32 FMeshPaintGeometryCollectionComponentAdapter::GetNumUVChannels() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475428)

<a id="sym-475766"></a>

## FMeshPaintGeometryCollectionComponentAdapter::LineTraceComponent

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 37 · prototype

```
UE_API bool FMeshPaintGeometryCollectionComponentAdapter::LineTraceComponent(struct FHitResult & OutHit,const FVector Start,const FVector End,const struct FCollisionQueryParams & Params) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475429)

<a id="sym-475767"></a>

## FMeshPaintGeometryCollectionComponentAdapter::QueryPaintableTextures

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 38 · prototype

```
UE_API void FMeshPaintGeometryCollectionComponentAdapter::QueryPaintableTextures(int32 MaterialIndex,int32 & OutDefaultIndex,TArray<struct FPaintableTexture> & InOutTextureList)
```

[Разбор связанной реализации](symbols-0476.md#sym-475430)

<a id="sym-475768"></a>

## FMeshPaintGeometryCollectionComponentAdapter::ApplyOrRemoveTextureOverride

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 39 · prototype

```
UE_API void FMeshPaintGeometryCollectionComponentAdapter::ApplyOrRemoveTextureOverride(UTexture * SourceTexture,UTexture * OverrideTexture,FMaterialUpdateContext & MaterialUpdateContext) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475431)

<a id="sym-475769"></a>

## FMeshPaintGeometryCollectionComponentAdapter::AddReferencedObjects

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 40 · prototype

```
UE_API void FMeshPaintGeometryCollectionComponentAdapter::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0476.md#sym-475424)

<a id="sym-475770"></a>

## FMeshPaintGeometryCollectionComponentAdapter::PreEdit

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 41 · prototype

```
UE_API void FMeshPaintGeometryCollectionComponentAdapter::PreEdit()
```

[Разбор связанной реализации](symbols-0476.md#sym-475433)

<a id="sym-475771"></a>

## FMeshPaintGeometryCollectionComponentAdapter::PostEdit

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 42 · prototype

```
UE_API void FMeshPaintGeometryCollectionComponentAdapter::PostEdit()
```

[Разбор связанной реализации](symbols-0476.md#sym-475434)

<a id="sym-475772"></a>

## FMeshPaintGeometryCollectionComponentAdapter::GetTextureCoordinate

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 43 · prototype

```
UE_API void FMeshPaintGeometryCollectionComponentAdapter::GetTextureCoordinate(int32 VertexIndex,int32 ChannelIndex,FVector2D & OutTextureCoordinate) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475432)

<a id="sym-475773"></a>

## FMeshPaintGeometryCollectionComponentAdapter::GetVertexColor

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 44 · prototype

```
UE_API void FMeshPaintGeometryCollectionComponentAdapter::GetVertexColor(int32 VertexIndex,FColor & OutColor,bool bInstance=true) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475435)

<a id="sym-475774"></a>

## FMeshPaintGeometryCollectionComponentAdapter::SetVertexColor

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 45 · prototype

```
UE_API void FMeshPaintGeometryCollectionComponentAdapter::SetVertexColor(int32 VertexIndex,FColor Color,bool bInstance=true)
```

[Разбор связанной реализации](symbols-0476.md#sym-475436)

<a id="sym-475775"></a>

## FMeshPaintGeometryCollectionComponentAdapter::GetComponentToWorldMatrix

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 46 · prototype

```
UE_API FMatrix FMeshPaintGeometryCollectionComponentAdapter::GetComponentToWorldMatrix() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475437)

<a id="sym-475776"></a>

## FMeshPaintGeometryCollectionComponentAdapter::InitializeVertexData

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 50 · prototype

```
UE_API bool FMeshPaintGeometryCollectionComponentAdapter::InitializeVertexData()
```

[Разбор связанной реализации](symbols-0476.md#sym-475421)

Комментарий исходника

```
Start FBaseMeshPaintGeometryAdapter Overrides
```

<a id="sym-475777"></a>

## FMeshPaintGeometryCollectionComponentAdapter::GetGeometryCollectionObject

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 67 · prototype

```
UE_API UGeometryCollection * FMeshPaintGeometryCollectionComponentAdapter::GetGeometryCollectionObject() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475416)

Комментарий исходника

```
Get the underlying UGeometryCollection from the component, as a non-const object
Caller must have already validated that the component weak pointer is still valid (as this is called per-vertex)
```

<a id="sym-475778"></a>

## FMeshPaintGeometryCollectionComponentAdapter::OnGeometryCollectionChanged

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 69 · prototype

```
UE_API void FMeshPaintGeometryCollectionComponentAdapter::OnGeometryCollectionChanged()
```

[Разбор связанной реализации](symbols-0476.md#sym-475417)

<a id="sym-475779"></a>

## FMeshPaintGeometryCollectionComponentAdapter::HasValidGeometryCollection

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 73 · prototype

```
UE_API bool FMeshPaintGeometryCollectionComponentAdapter::HasValidGeometryCollection() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475419)

Комментарий исходника

```
Like IsValid() but does not verify that the cached data matches
```

<a id="sym-475780"></a>

## FMeshPaintGeometryCollectionComponentAdapterFactory::Construct

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 84 · prototype

```
UE_API TSharedPtr<IMeshPaintComponentAdapter> FMeshPaintGeometryCollectionComponentAdapterFactory::Construct(UMeshComponent * InComponent,int32 InMeshLODIndex) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475438)

<a id="sym-475781"></a>

## FMeshPaintGeometryCollectionComponentAdapterFactory::InitializeAdapterGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 85 · function

```
void FMeshPaintGeometryCollectionComponentAdapterFactory::InitializeAdapterGlobals()
```

Передаёт управление FMeshPaintGeometryCollectionComponentAdapter::InitializeAdapterGlobals без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 85–85

```
85 Вызывает FMeshPaintGeometryCollectionComponentAdapter::InitializeAdapterGlobals()
```

<a id="sym-475782"></a>

## FMeshPaintGeometryCollectionComponentAdapterFactory::AddReferencedObjectsGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 86 · function

```
void FMeshPaintGeometryCollectionComponentAdapterFactory::AddReferencedObjectsGlobals(FReferenceCollector & Collector)
```

Передаёт управление FMeshPaintGeometryCollectionComponentAdapter::AddReferencedObjectsGlobals с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 86–86

```
86 Вызывает FMeshPaintGeometryCollectionComponentAdapter::AddReferencedObjectsGlobals(Collector)
```

<a id="sym-475783"></a>

## FMeshPaintGeometryCollectionComponentAdapterFactory::CleanupGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintGeometryCollectionAdapter.h, строка 87 · function

```
void FMeshPaintGeometryCollectionComponentAdapterFactory::CleanupGlobals()
```

Передаёт управление FMeshPaintGeometryCollectionComponentAdapter::CleanupGlobals без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–87

```
87 Вызывает FMeshPaintGeometryCollectionComponentAdapter::CleanupGlobals()
```

<a id="sym-475784"></a>

## FPerComponentVertexColorData::FPerComponentVertexColorData

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 50 · function

```
FPerComponentVertexColorData::FPerComponentVertexColorData(const UStaticMesh * InStaticMesh,int32 InComponentIndex)
```

AST · строки 50–54

```
51 Инициализирует — : OriginalMesh(InStaticMesh) , ComponentIndex(InComponentIndex)
53 Пустое тело функции.
```

<a id="sym-475785"></a>

## FInstanceTexturePaintSettings::FInstanceTexturePaintSettings

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 72 · function

```
FInstanceTexturePaintSettings::FInstanceTexturePaintSettings()
```

AST · строки 72–75

```
73 Инициализирует — : SelectedTexture(nullptr) , SelectedUVChannel(0)
75 Пустое тело функции.
```

<a id="sym-475786"></a>

## FInstanceTexturePaintSettings::FInstanceTexturePaintSettings

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 76 · function

```
FInstanceTexturePaintSettings::FInstanceTexturePaintSettings(UTexture2D * InSelectedTexture,int32 InSelectedUVSet)
```

AST · строки 76–79

```
77 Инициализирует — : SelectedTexture(InSelectedTexture) , SelectedUVChannel(InSelectedUVSet)
79 Пустое тело функции.
```

<a id="sym-475787"></a>

## FInstanceTexturePaintSettings::operator =

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 81 · function

```
void FInstanceTexturePaintSettings::operator =(const FInstanceTexturePaintSettings & SrcSettings)
```

AST · строки 81–85

```
83 Записывает в SelectedTexture значение SrcSettings.SelectedTexture
84 Записывает в SelectedUVChannel значение SrcSettings.SelectedUVChannel
```

<a id="sym-475788"></a>

## FMeshPaintToolSettingHelpers::SavePropertiesForClassHeirachy

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 93 · prototype

```
void FMeshPaintToolSettingHelpers::SavePropertiesForClassHeirachy(UInteractiveTool * InTool,UInteractiveToolPropertySet * InProperties)
```

[Разбор связанной реализации](symbols-0476.md#sym-475505)

Комментарий исходника

```
Store properties in a property set for later restore in a session. This saves settings per base class so that different class hierachies can share their base class data.
```

<a id="sym-475789"></a>

## FMeshPaintToolSettingHelpers::RestorePropertiesForClassHeirachy

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 95 · prototype

```
void FMeshPaintToolSettingHelpers::RestorePropertiesForClassHeirachy(UInteractiveTool * InTool,UInteractiveToolPropertySet * InProperties)
```

[Разбор связанной реализации](symbols-0476.md#sym-475506)

Комментарий исходника

```
Restore properties in a property that were saved in this session. This restores settings per base class so that different class hierachies can share their base class data.
```

<a id="sym-475790"></a>

## FMeshPaintToolSettingHelpers::GetCacheIdentifier

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 98 · prototype

```
TCHAR const * FMeshPaintToolSettingHelpers::GetCacheIdentifier()
```

[Разбор связанной реализации](symbols-0476.md#sym-475504)

Комментарий исходника

```
Get unique string used to identify property set in cache.
```

<a id="sym-475791"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 138 · prototype

```
DECLARE_DELEGATE_TwoParams(FPerVertexPaintAction,FPerVertexPaintActionArgs &,int32)
```

Явное объявление · строки 138–138

```
Объявляет одноадресный делегат. Аргументы объявления — (FPerVertexPaintAction,FPerVertexPaintActionArgs &,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-475792"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 139 · prototype

```
DECLARE_DELEGATE_ThreeParams(FPerTrianglePaintAction,IMeshPaintComponentAdapter *,int32,const int32[3])
```

Явное объявление · строки 139–139

```
Объявляет одноадресный делегат. Аргументы объявления — (FPerTrianglePaintAction,IMeshPaintComponentAdapter *,int32,const int32[3]). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-475793"></a>

## UMeshPaintingSubsystem::UMeshPaintingSubsystem

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 147 · prototype

```
UE_API UMeshPaintingSubsystem::UMeshPaintingSubsystem()
```

[Разбор связанной реализации](symbols-0476.md#sym-475440)

<a id="sym-475794"></a>

## UMeshPaintingSubsystem::HasPaintableMesh

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 149 · prototype

```
UE_API bool UMeshPaintingSubsystem::HasPaintableMesh(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-0476.md#sym-475441)

<a id="sym-475795"></a>

## UMeshPaintingSubsystem::RemoveInstanceVertexColors

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 151 · prototype

```
UE_API void UMeshPaintingSubsystem::RemoveInstanceVertexColors(UObject * Obj)
```

[Разбор связанной реализации](symbols-0476.md#sym-475442)

Комментарий исходника

```
Removes vertex colors associated with the object
```

<a id="sym-475796"></a>

## UMeshPaintingSubsystem::RemoveComponentInstanceVertexColors

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 154 · prototype

```
UE_API void UMeshPaintingSubsystem::RemoveComponentInstanceVertexColors(UStaticMeshComponent * StaticMeshComponent)
```

[Разбор связанной реализации](symbols-0476.md#sym-475443)

Комментарий исходника

```
Removes vertex colors associated with the mesh component
```

<a id="sym-475797"></a>

## UMeshPaintingSubsystem::CreateMeshPaintTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 157 · prototype

```
UE_API UTexture * UMeshPaintingSubsystem::CreateMeshPaintTexture(UObject * Outer,uint32 TextureSize)
```

[Разбор связанной реализации](symbols-0476.md#sym-475444)

Комментарий исходника

```
Creates and returns a mesh paint texture that isn't attached to a mesh component
```

<a id="sym-475798"></a>

## UMeshPaintingSubsystem::CreateComponentMeshPaintTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 159 · prototype

```
UE_API void UMeshPaintingSubsystem::CreateComponentMeshPaintTexture(UStaticMeshComponent * StaticMeshComponent)
```

[Разбор связанной реализации](symbols-0476.md#sym-475445)

Комментарий исходника

```
Creates mesh paint texture associated with the mesh component
```

<a id="sym-475799"></a>

## UMeshPaintingSubsystem::CreateComponentMeshPaintTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 160 · prototype

```
UE_API void UMeshPaintingSubsystem::CreateComponentMeshPaintTexture(UStaticMeshComponent * StaticMeshComponent,FImageView const & InImage)
```

[Разбор связанной реализации](symbols-0476.md#sym-475446)

<a id="sym-475800"></a>

## UMeshPaintingSubsystem::RemoveComponentMeshPaintTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 163 · prototype

```
UE_API void UMeshPaintingSubsystem::RemoveComponentMeshPaintTexture(UStaticMeshComponent * StaticMeshComponent)
```

[Разбор связанной реализации](symbols-0476.md#sym-475447)

Комментарий исходника

```
Removes mesh paint texture associated with the mesh component
```

<a id="sym-475801"></a>

## UMeshPaintingSubsystem::PropagateColorsToRawMesh

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 166 · prototype

```
UE_API bool UMeshPaintingSubsystem::PropagateColorsToRawMesh(UStaticMesh * StaticMesh,int32 LODIndex,FStaticMeshComponentLODInfo & ComponentLODInfo)
```

[Разбор связанной реализации](symbols-0476.md#sym-475448)

Комментарий исходника

```
Propagates per-instance vertex colors to the underlying Mesh for the given LOD Index
```

<a id="sym-475802"></a>

## UMeshPaintingSubsystem::GetVertexColorBufferSize

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 169 · prototype

```
UE_API uint32 UMeshPaintingSubsystem::GetVertexColorBufferSize(UMeshComponent * MeshComponent,int32 LODIndex,bool bInstance)
```

[Разбор связанной реализации](symbols-0476.md#sym-475456)

Комментарий исходника

```
Retrieves the Vertex Color buffer size for the given LOD level in the Mesh
```

<a id="sym-475803"></a>

## UMeshPaintingSubsystem::GetMeshPaintTextureResourceSize

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 172 · prototype

```
UE_API uint32 UMeshPaintingSubsystem::GetMeshPaintTextureResourceSize(UMeshComponent * MeshComponent)
```

[Разбор связанной реализации](symbols-0476.md#sym-475457)

Комментарий исходника

```
Retrieves the resource size for the mesh paint texture on the component
```

<a id="sym-475804"></a>

## UMeshPaintingSubsystem::GetVerticesForLOD

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 175 · prototype

```
UE_API TArray<FVector> UMeshPaintingSubsystem::GetVerticesForLOD(const UStaticMesh * StaticMesh,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0476.md#sym-475458)

Комментарий исходника

```
Retrieves the vertex positions from the given LOD level in the Mesh
```

<a id="sym-475805"></a>

## UMeshPaintingSubsystem::GetColorDataForLOD

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 178 · prototype

```
UE_API TArray<FColor> UMeshPaintingSubsystem::GetColorDataForLOD(const UStaticMesh * StaticMesh,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0476.md#sym-475459)

Комментарий исходника

```
Retrieves the vertex colors from the given LOD level in the Mesh
```

<a id="sym-475806"></a>

## UMeshPaintingSubsystem::GetInstanceColorDataForLOD

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 181 · prototype

```
UE_API TArray<FColor> UMeshPaintingSubsystem::GetInstanceColorDataForLOD(const UStaticMeshComponent * MeshComponent,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0476.md#sym-475460)

Комментарий исходника

```
Retrieves the per-instance vertex colors from the given LOD level in the StaticMeshComponent
```

<a id="sym-475807"></a>

## UMeshPaintingSubsystem::SetInstanceColorDataForLOD

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 184 · prototype

```
UE_API void UMeshPaintingSubsystem::SetInstanceColorDataForLOD(UStaticMeshComponent * MeshComponent,int32 LODIndex,const TArray<FColor> & Colors)
```

[Разбор связанной реализации](symbols-0476.md#sym-475461)

Комментарий исходника

```
Sets the specific (LOD Index) per-instance vertex colors for the given StaticMeshComponent to the supplied Color array
```

<a id="sym-475808"></a>

## UMeshPaintingSubsystem::SetInstanceColorDataForLOD

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 187 · prototype

```
UE_API void UMeshPaintingSubsystem::SetInstanceColorDataForLOD(UStaticMeshComponent * MeshComponent,int32 LODIndex,const FColor FillColor,const FColor MaskColor)
```

[Разбор связанной реализации](symbols-0476.md#sym-475462)

Комментарий исходника

```
Sets the specific (LOD Index) per-instance vertex colors for the given StaticMeshComponent to a single Color value
```

<a id="sym-475809"></a>

## UMeshPaintingSubsystem::FillStaticMeshVertexColors

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 190 · prototype

```
UE_API void UMeshPaintingSubsystem::FillStaticMeshVertexColors(UStaticMeshComponent * MeshComponent,int32 LODIndex,const FColor FillColor,const FColor MaskColor)
```

[Разбор связанной реализации](symbols-0476.md#sym-475463)

Комментарий исходника

```
Fills all vertex colors for all LODs found in the given mesh component with Fill Color
```

<a id="sym-475810"></a>

## UMeshPaintingSubsystem::FillSkeletalMeshVertexColors

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 191 · prototype

```
UE_API void UMeshPaintingSubsystem::FillSkeletalMeshVertexColors(USkeletalMeshComponent * MeshComponent,int32 LODIndex,const FColor FillColor,const FColor MaskColor)
```

[Разбор связанной реализации](symbols-0476.md#sym-475464)

<a id="sym-475811"></a>

## UMeshPaintingSubsystem::SetColorDataForLOD

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 194 · prototype

```
UE_API void UMeshPaintingSubsystem::SetColorDataForLOD(USkeletalMesh * SkeletalMesh,int32 LODIndex,const FColor FillColor,const FColor MaskColor)
```

[Разбор связанной реализации](symbols-0476.md#sym-475465)

Комментарий исходника

```
Sets all vertex colors for a specific LOD level in the SkeletalMesh to FillColor
```

<a id="sym-475812"></a>

## UMeshPaintingSubsystem::ApplyFillWithMask

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 196 · prototype

```
UE_API void UMeshPaintingSubsystem::ApplyFillWithMask(FColor & InOutColor,const FColor & MaskColor,const FColor & FillColor)
```

[Разбор связанной реализации](symbols-0476.md#sym-475466)

<a id="sym-475813"></a>

## UMeshPaintingSubsystem::ForceRenderMeshLOD

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 199 · prototype

```
UE_API void UMeshPaintingSubsystem::ForceRenderMeshLOD(UMeshComponent * Component,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0476.md#sym-475467)

Комментарий исходника

```
Forces the component to render LOD level at LODIndex instead of the view-based LOD level ( X = 0 means do not force the LOD, X > 0 means force the lod to X - 1 )
```

<a id="sym-475814"></a>

## UMeshPaintingSubsystem::ClearMeshTextureOverrides

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 202 · prototype

```
UE_API void UMeshPaintingSubsystem::ClearMeshTextureOverrides(const IMeshPaintComponentAdapter & GeometryInfo,UMeshComponent * InMeshComponent)
```

Реализация для этой записи пока не установлена.

<a id="sym-475815"></a>

## UMeshPaintingSubsystem::ApplyVertexColorsToAllLODs

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 205 · prototype

```
UE_API void UMeshPaintingSubsystem::ApplyVertexColorsToAllLODs(IMeshPaintComponentAdapter & GeometryInfo,UMeshComponent * InMeshComponent)
```

[Разбор связанной реализации](symbols-0476.md#sym-475468)

Комментарий исходника

```
Applies vertex color painting found on LOD 0 to all lower LODs.
```

<a id="sym-475816"></a>

## UMeshPaintingSubsystem::ApplyVertexColorsToAllLODs

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 208 · prototype

```
UE_API void UMeshPaintingSubsystem::ApplyVertexColorsToAllLODs(IMeshPaintComponentAdapter & GeometryInfo,UStaticMeshComponent * StaticMeshComponent)
```

[Разбор связанной реализации](symbols-0476.md#sym-475469)

Комментарий исходника

```
Applies the vertex colors found in LOD level 0 to all contained LOD levels in the StaticMeshComponent
```

<a id="sym-475817"></a>

## UMeshPaintingSubsystem::ApplyVertexColorsToAllLODs

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 211 · prototype

```
UE_API void UMeshPaintingSubsystem::ApplyVertexColorsToAllLODs(IMeshPaintComponentAdapter & GeometryInfo,USkeletalMeshComponent * SkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-0476.md#sym-475482)

Комментарий исходника

```
Applies the vertex colors found in LOD level 0 to all contained LOD levels in the SkeletalMeshComponent
```

<a id="sym-475818"></a>

## UMeshPaintingSubsystem::GetNumberOfLODs

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 214 · prototype

```
UE_API int32 UMeshPaintingSubsystem::GetNumberOfLODs(const UMeshComponent * MeshComponent)
```

[Разбор связанной реализации](symbols-0476.md#sym-475471)

Комментарий исходника

```
Returns the number of Mesh LODs for the given MeshComponent
```

<a id="sym-475819"></a>

## UMeshPaintingSubsystem::TryGetNumberOfLODs

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 217 · prototype

```
UE_API bool UMeshPaintingSubsystem::TryGetNumberOfLODs(const UMeshComponent * MeshComponent,int32 & OutNumLODs)
```

[Разбор связанной реализации](symbols-0476.md#sym-475470)

Комментарий исходника

```
OutNumLODs is set to number of Mesh LODs for the given MeshComponent and returns true, or returns false of given mesh component has no valid LODs
```

<a id="sym-475820"></a>

## UMeshPaintingSubsystem::GetNumberOfUVs

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 220 · prototype

```
UE_API int32 UMeshPaintingSubsystem::GetNumberOfUVs(const UMeshComponent * MeshComponent,int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475472)

Комментарий исходника

```
Returns the number of Texture Coordinates for the given MeshComponent
```

<a id="sym-475821"></a>

## UMeshPaintingSubsystem::DoesMeshComponentContainPerLODColors

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 223 · prototype

```
UE_API bool UMeshPaintingSubsystem::DoesMeshComponentContainPerLODColors(const UMeshComponent * MeshComponent)
```

[Разбор связанной реализации](symbols-0476.md#sym-475473)

Комментарий исходника

```
Checks whether or not the mesh components contains per lod colors (for all LODs)
```

<a id="sym-475822"></a>

## UMeshPaintingSubsystem::GetInstanceColorDataInfo

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 226 · prototype

```
UE_API void UMeshPaintingSubsystem::GetInstanceColorDataInfo(const UStaticMeshComponent * StaticMeshComponent,int32 LODIndex,int32 & OutTotalInstanceVertexColorBytes)
```

[Разбор связанной реализации](symbols-0476.md#sym-475474)

Комментарий исходника

```
Retrieves the number of bytes used to store the per-instance LOD vertex color data from the mesh component
```

<a id="sym-475823"></a>

## UMeshPaintingSubsystem::ApplyPerVertexPaintAction

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 229 · prototype

```
UE_API bool UMeshPaintingSubsystem::ApplyPerVertexPaintAction(FPerVertexPaintActionArgs & InArgs,FPerVertexPaintAction Action)
```

[Разбор связанной реализации](symbols-0476.md#sym-475477)

Комментарий исходника

```
Given arguments for an action, and an action - retrieves influences vertices and applies Action to them
```

<a id="sym-475824"></a>

## UMeshPaintingSubsystem::GetPerVertexPaintInfluencedVertices

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 231 · prototype

```
UE_API bool UMeshPaintingSubsystem::GetPerVertexPaintInfluencedVertices(FPerVertexPaintActionArgs & InArgs,TSet<int32> & InfluencedVertices)
```

[Разбор связанной реализации](symbols-0476.md#sym-475476)

<a id="sym-475825"></a>

## UMeshPaintingSubsystem::ApplyPerTrianglePaintAction

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 234 · prototype

```
UE_API bool UMeshPaintingSubsystem::ApplyPerTrianglePaintAction(IMeshPaintComponentAdapter * Adapter,const FVector & CameraPosition,const FVector & HitPosition,const UBrushBaseProperties * Settings,FPerTrianglePaintAction Action,bool bOnlyFrontFacingTriangles)
```

[Разбор связанной реализации](symbols-0476.md#sym-475478)

Комментарий исходника

```
Given the adapter, settings and view-information retrieves influences triangles and applies Action to them
```

<a id="sym-475826"></a>

## UMeshPaintingSubsystem::PaintVertex

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 237 · prototype

```
UE_API bool UMeshPaintingSubsystem::PaintVertex(const FVector & InVertexPosition,const FMeshPaintParameters & InParams,FColor & InOutVertexColor)
```

[Разбор связанной реализации](symbols-0476.md#sym-475449)

Комментарий исходника

```
Applies vertex painting to InOutvertexColor according to the given parameters
```

<a id="sym-475827"></a>

## UMeshPaintingSubsystem::ApplyVertexColorPaint

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 240 · prototype

```
UE_API void UMeshPaintingSubsystem::ApplyVertexColorPaint(const FMeshPaintParameters & InParams,const FLinearColor & OldColor,FLinearColor & NewColor,const float PaintAmount)
```

[Разбор связанной реализации](symbols-0476.md#sym-475450)

Комментарий исходника

```
Applies Vertex Color Painting according to the given parameters
```

<a id="sym-475828"></a>

## UMeshPaintingSubsystem::ApplyVertexWeightPaint

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 243 · prototype

```
UE_API void UMeshPaintingSubsystem::ApplyVertexWeightPaint(const FMeshPaintParameters & InParams,const FLinearColor & OldColor,FLinearColor & NewColor,const float PaintAmount)
```

[Разбор связанной реализации](symbols-0476.md#sym-475451)

Комментарий исходника

```
Applies Vertex Blend Weight Painting according to the given parameters
```

<a id="sym-475829"></a>

## UMeshPaintingSubsystem::GenerateColorForTextureWeight

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 246 · prototype

```
UE_API FLinearColor UMeshPaintingSubsystem::GenerateColorForTextureWeight(const int32 NumWeights,const int32 WeightIndex)
```

[Разбор связанной реализации](symbols-0476.md#sym-475452)

Комментарий исходника

```
Generate texture weight color for given number of weights and the to-paint index
```

<a id="sym-475830"></a>

## UMeshPaintingSubsystem::ComputePaintMultiplier

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 249 · prototype

```
UE_API float UMeshPaintingSubsystem::ComputePaintMultiplier(float SquaredDistanceToVertex2D,float BrushStrength,float BrushInnerRadius,float BrushRadialFalloff,float BrushInnerDepth,float BrushDepthFallof,float VertexDepthToBrush)
```

[Разбор связанной реализации](symbols-0476.md#sym-475453)

Комментарий исходника

```
Computes the Paint power multiplier value
```

<a id="sym-475831"></a>

## UMeshPaintingSubsystem::IsPointInfluencedByBrush

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 252 · prototype

```
UE_API bool UMeshPaintingSubsystem::IsPointInfluencedByBrush(const FVector & InPosition,const FMeshPaintParameters & InParams,float & OutSquaredDistanceToVertex2D,float & OutVertexDepthToBrush)
```

[Разбор связанной реализации](symbols-0476.md#sym-475454)

Комментарий исходника

```
Checks whether or not a point is influenced by the painting brush according to the given parameters
```

<a id="sym-475832"></a>

## UMeshPaintingSubsystem::IsPointInfluencedByBrush

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 254 · prototype

```
UE_API bool UMeshPaintingSubsystem::IsPointInfluencedByBrush(const FVector2D & BrushSpacePosition,const float BrushRadiusSquared,float & OutInRangeValue)
```

[Разбор связанной реализации](symbols-0476.md#sym-475455)

<a id="sym-475833"></a>

## UMeshPaintingSubsystem::ApplyBrushToVertex

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 257 · prototype

```
void UMeshPaintingSubsystem::ApplyBrushToVertex(const FVector & VertexPosition,const FMatrix & InverseBrushMatrix,const float BrushRadius,const float BrushFalloffAmount,const float BrushStrength,const T & PaintValue,T & InOutValue)
```

[Разбор связанной реализации](symbols-0476.md#sym-475859)

<a id="sym-475834"></a>

## UMeshPaintingSubsystem::PickVertexColorFromTextureData

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 260 · prototype

```
UE_API FColor UMeshPaintingSubsystem::PickVertexColorFromTextureData(const uint8 * MipData,const FVector2D & UVCoordinate,const UTexture2D * Texture,const FColor ColorMask)
```

[Разбор связанной реализации](symbols-0476.md#sym-475475)

Комментарий исходника

```
Helper function to retrieve vertex color from a UTexture given a UVCoordinate
```

<a id="sym-475835"></a>

## UMeshPaintingSubsystem::GetAdapterForComponent

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 263 · prototype

```
UE_API TSharedPtr<IMeshPaintComponentAdapter> UMeshPaintingSubsystem::GetAdapterForComponent(const UMeshComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475484)

Комментарий исходника

```
Map of geometry adapters for each selected mesh component
```

<a id="sym-475836"></a>

## UMeshPaintingSubsystem::AddToComponentToAdapterMap

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 264 · prototype

```
UE_API void UMeshPaintingSubsystem::AddToComponentToAdapterMap(const UMeshComponent * InComponent,const TSharedPtr<IMeshPaintComponentAdapter> InAdapter)
```

[Разбор связанной реализации](symbols-0476.md#sym-475485)

<a id="sym-475837"></a>

## UMeshPaintingSubsystem::GetSelectedMeshComponents

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 266 · prototype

```
UE_API TArray<UMeshComponent * > UMeshPaintingSubsystem::GetSelectedMeshComponents() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475486)

<a id="sym-475838"></a>

## UMeshPaintingSubsystem::AddSelectedMeshComponents

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 267 · prototype

```
UE_API void UMeshPaintingSubsystem::AddSelectedMeshComponents(const TArray<UMeshComponent * > & InComponents)
```

[Разбор связанной реализации](symbols-0476.md#sym-475488)

<a id="sym-475839"></a>

## UMeshPaintingSubsystem::FindHitResult

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 268 · prototype

```
UE_API bool UMeshPaintingSubsystem::FindHitResult(const FRay Ray,FHitResult & BestTraceResult)
```

[Разбор связанной реализации](symbols-0476.md#sym-475495)

<a id="sym-475840"></a>

## UMeshPaintingSubsystem::ClearSelectedMeshComponents

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 269 · prototype

```
UE_API void UMeshPaintingSubsystem::ClearSelectedMeshComponents()
```

[Разбор связанной реализации](symbols-0476.md#sym-475487)

<a id="sym-475841"></a>

## UMeshPaintingSubsystem::GetPaintableMeshComponents

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 270 · prototype

```
UE_API TArray<UMeshComponent * > UMeshPaintingSubsystem::GetPaintableMeshComponents() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475489)

<a id="sym-475842"></a>

## UMeshPaintingSubsystem::AddPaintableMeshComponent

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 271 · prototype

```
UE_API void UMeshPaintingSubsystem::AddPaintableMeshComponent(UMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-0476.md#sym-475490)

<a id="sym-475843"></a>

## UMeshPaintingSubsystem::ClearPaintableMeshComponents

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 272 · prototype

```
UE_API void UMeshPaintingSubsystem::ClearPaintableMeshComponents()
```

[Разбор связанной реализации](symbols-0476.md#sym-475491)

<a id="sym-475844"></a>

## UMeshPaintingSubsystem::GetCopiedColorsByComponent

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 273 · prototype

```
UE_API TArray<FPerComponentVertexColorData> UMeshPaintingSubsystem::GetCopiedColorsByComponent() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475498)

<a id="sym-475845"></a>

## UMeshPaintingSubsystem::SetCopiedColorsByComponent

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 274 · prototype

```
UE_API void UMeshPaintingSubsystem::SetCopiedColorsByComponent(TArray<FPerComponentVertexColorData> & InCopiedColors)
```

[Разбор связанной реализации](symbols-0476.md#sym-475499)

<a id="sym-475846"></a>

## UMeshPaintingSubsystem::CacheSelectionData

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 275 · prototype

```
UE_API void UMeshPaintingSubsystem::CacheSelectionData(const int32 PaintLODIndex,const int32 UVChannel)
```

[Разбор связанной реализации](symbols-0476.md#sym-475502)

<a id="sym-475847"></a>

## UMeshPaintingSubsystem::GetMinMaxUVChannelsToPaint

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 276 · prototype

```
UE_API FIntPoint UMeshPaintingSubsystem::GetMinMaxUVChannelsToPaint() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475503)

<a id="sym-475848"></a>

## UMeshPaintingSubsystem::ResetState

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 277 · prototype

```
UE_API void UMeshPaintingSubsystem::ResetState()
```

[Разбор связанной реализации](symbols-0476.md#sym-475492)

<a id="sym-475849"></a>

## UMeshPaintingSubsystem::Refresh

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 278 · prototype

```
UE_API void UMeshPaintingSubsystem::Refresh()
```

[Разбор связанной реализации](symbols-0476.md#sym-475493)

<a id="sym-475850"></a>

## UMeshPaintingSubsystem::SelectionContainsPerLODColors

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 279 · function

```
bool UMeshPaintingSubsystem::SelectionContainsPerLODColors() const
```

AST · строки 279–279

```
279 Возвращает bSelectionContainsPerLODColors
```

<a id="sym-475851"></a>

## UMeshPaintingSubsystem::ClearSelectionLODColors

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 280 · function

```
void UMeshPaintingSubsystem::ClearSelectionLODColors()
```

Выполняет присваивание bSelectionContainsPerLODColors из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 280–280

```
280 Записывает в bSelectionContainsPerLODColors значение false
```

<a id="sym-475852"></a>

## UMeshPaintingSubsystem::UpdatePaintSupportState

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 281 · prototype

```
UE_API void UMeshPaintingSubsystem::UpdatePaintSupportState()
```

[Разбор связанной реализации](symbols-0476.md#sym-475496)

<a id="sym-475853"></a>

## UMeshPaintingSubsystem::GetSelectionSupportsVertexPaint

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 282 · function

```
bool UMeshPaintingSubsystem::GetSelectionSupportsVertexPaint() const
```

AST · строки 282–282

```
282 Возвращает bSelectionSupportsVertexPaint
```

<a id="sym-475854"></a>

## UMeshPaintingSubsystem::GetSelectionSupportsTextureColorPaint

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 283 · function

```
bool UMeshPaintingSubsystem::GetSelectionSupportsTextureColorPaint() const
```

AST · строки 283–283

```
283 Возвращает bSelectionSupportsTextureColorPaint
```

<a id="sym-475855"></a>

## UMeshPaintingSubsystem::GetSelectionSupportsTextureAssetPaint

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 284 · function

```
bool UMeshPaintingSubsystem::GetSelectionSupportsTextureAssetPaint() const
```

AST · строки 284–284

```
284 Возвращает bSelectionSupportsTextureAssetPaint
```

<a id="sym-475856"></a>

## UMeshPaintingSubsystem::GetCopiedTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 286 · prototype

```
UE_API FImage const & UMeshPaintingSubsystem::GetCopiedTexture() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475500)

<a id="sym-475857"></a>

## UMeshPaintingSubsystem::SetCopiedTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 287 · prototype

```
UE_API void UMeshPaintingSubsystem::SetCopiedTexture(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0476.md#sym-475501)

<a id="sym-475858"></a>

## UMeshPaintingSubsystem::CleanUp

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 296 · prototype

```
UE_API void UMeshPaintingSubsystem::CleanUp()
```

[Разбор связанной реализации](symbols-0476.md#sym-475494)

<a id="sym-475859"></a>

## UMeshPaintingSubsystem::ApplyBrushToVertex

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintHelpers.h, строка 321 · function

```
void UMeshPaintingSubsystem::ApplyBrushToVertex(const FVector & VertexPosition,const FMatrix & InverseBrushMatrix,const float BrushRadius,const float BrushFalloffAmount,const float BrushStrength,const T & PaintValue,T & InOutValue)
```

AST · строки 321–335

```
323 Объявляет — const FVector BrushSpacePosition = InverseBrushMatrix.TransformPosition(VertexPosition);
324 Объявляет — const FVector2D BrushSpacePosition2D(BrushSpacePosition.X, BrushSpacePosition.Y);
326 Объявляет — float InfluencedValue = 0.0f;
327 Если (IsPointInfluencedByBrush(BrushSpacePosition2D, BrushRadius * BrushRadius, InfluencedValue))
329   Объявляет — float InnerBrushRadius = BrushFalloffAmount * BrushRadius;
330   Объявляет — float PaintStrength = GEngine->GetEngineSubsystem<UMeshPaintingSubsystem>()->ComputePaintMultiplier(BrushSpacePosition2D.SizeSquared(), BrushStrength, InnerBrushRadius, BrushRadius - InnerBrushRadius, 1.0f, 1.0f, 1.0f);
332   Объявляет — const T OldValue = InOutValue;
333   Записывает в InOutValue значение FMath::LerpStable(OldValue, PaintValue, PaintStrength)
```

<a id="sym-475860"></a>

## IMeshPaintSelectionInterface::IsMeshAdapterSupported

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintInteractions.h, строка 29 · prototype

```
bool IMeshPaintSelectionInterface::IsMeshAdapterSupported(TSharedPtr<IMeshPaintComponentAdapter> MeshAdapter) const
```

Явное объявление · строки 29–29

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-475861"></a>

## IMeshPaintSelectionInterface::AllowsMultiselect

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintInteractions.h, строка 30 · prototype

```
bool IMeshPaintSelectionInterface::AllowsMultiselect() const
```

Явное объявление · строки 30–30

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-475862"></a>

## UMeshPaintSelectionMechanic::IsHitByClick

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintInteractions.h, строка 40 · prototype

```
UE_API FInputRayHit UMeshPaintSelectionMechanic::IsHitByClick(const FInputDeviceRay & ClickPos,bool bIsFallbackClick=false)
```

[Разбор связанной реализации](symbols-0476.md#sym-475507)

<a id="sym-475863"></a>

## UMeshPaintSelectionMechanic::OnClicked

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintInteractions.h, строка 41 · prototype

```
UE_API void UMeshPaintSelectionMechanic::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0476.md#sym-475508)

<a id="sym-475864"></a>

## UMeshPaintSelectionMechanic::SetAddToSelectionSet

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintInteractions.h, строка 42 · function

```
void UMeshPaintSelectionMechanic::SetAddToSelectionSet(const bool bInNewSelectionType)
```

Выполняет присваивание bAddToSelectionSet из bInNewSelectionType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в bAddToSelectionSet значение bInNewSelectionType
```

<a id="sym-475865"></a>

## UMeshPaintSelectionMechanic::FindClickedComponentsAndCacheAdapters

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintInteractions.h, строка 47 · prototype

```
UE_API bool UMeshPaintSelectionMechanic::FindClickedComponentsAndCacheAdapters(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0476.md#sym-475509)

<a id="sym-475866"></a>

## FMeshPaintSkeletalMeshComponentAdapter::InitializeAdapterGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 25 · prototype

```
UE_API void FMeshPaintSkeletalMeshComponentAdapter::InitializeAdapterGlobals()
```

[Разбор связанной реализации](symbols-0476.md#sym-475519)

<a id="sym-475867"></a>

## FMeshPaintSkeletalMeshComponentAdapter::AddReferencedObjectsGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 26 · prototype

```
UE_API void FMeshPaintSkeletalMeshComponentAdapter::AddReferencedObjectsGlobals(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0476.md#sym-475520)

<a id="sym-475868"></a>

## FMeshPaintSkeletalMeshComponentAdapter::CleanupGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 27 · prototype

```
UE_API void FMeshPaintSkeletalMeshComponentAdapter::CleanupGlobals()
```

[Разбор связанной реализации](symbols-0476.md#sym-475522)

<a id="sym-475869"></a>

## FMeshPaintSkeletalMeshComponentAdapter::Construct

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 29 · prototype

```
UE_API bool FMeshPaintSkeletalMeshComponentAdapter::Construct(UMeshComponent * InComponent,int32 InMeshLODIndex)
```

[Разбор связанной реализации](symbols-0476.md#sym-475513)

Комментарий исходника

```
Start IMeshPaintGeometryAdapter Overrides
```

<a id="sym-475870"></a>

## FMeshPaintSkeletalMeshComponentAdapter::~FMeshPaintSkeletalMeshComponentAdapter

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 30 · prototype

```
UE_API FMeshPaintSkeletalMeshComponentAdapter::~FMeshPaintSkeletalMeshComponentAdapter()
```

[Разбор связанной реализации](symbols-0476.md#sym-475514)

<a id="sym-475871"></a>

## FMeshPaintSkeletalMeshComponentAdapter::Initialize

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 31 · prototype

```
UE_API bool FMeshPaintSkeletalMeshComponentAdapter::Initialize()
```

[Разбор связанной реализации](symbols-0476.md#sym-475517)

<a id="sym-475872"></a>

## FMeshPaintSkeletalMeshComponentAdapter::OnAdded

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 32 · prototype

```
UE_API void FMeshPaintSkeletalMeshComponentAdapter::OnAdded()
```

[Разбор связанной реализации](symbols-0476.md#sym-475523)

<a id="sym-475873"></a>

## FMeshPaintSkeletalMeshComponentAdapter::OnRemoved

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 33 · prototype

```
UE_API void FMeshPaintSkeletalMeshComponentAdapter::OnRemoved()
```

[Разбор связанной реализации](symbols-0476.md#sym-475524)

<a id="sym-475874"></a>

## FMeshPaintSkeletalMeshComponentAdapter::IsValid

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 34 · function

```
bool FMeshPaintSkeletalMeshComponentAdapter::IsValid() const
```

AST · строки 34–34

```
34 Возвращает SkeletalMeshComponent.IsValid() && ReferencedSkeletalMesh && SkeletalMeshComponent->GetSkeletalMeshAsset() == ReferencedSkeletalMesh
```

<a id="sym-475875"></a>

## FMeshPaintSkeletalMeshComponentAdapter::SupportsTexturePaint

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 35 · function

```
bool FMeshPaintSkeletalMeshComponentAdapter::SupportsTexturePaint() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-475876"></a>

## FMeshPaintSkeletalMeshComponentAdapter::SupportsTextureColorPaint

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 36 · function

```
bool FMeshPaintSkeletalMeshComponentAdapter::SupportsTextureColorPaint() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-475877"></a>

## FMeshPaintSkeletalMeshComponentAdapter::SupportsVertexPaint

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 37 · function

```
bool FMeshPaintSkeletalMeshComponentAdapter::SupportsVertexPaint() const
```

Возвращает результат SkeletalMeshComponent.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает SkeletalMeshComponent.IsValid()
```

<a id="sym-475878"></a>

## FMeshPaintSkeletalMeshComponentAdapter::GetNumUVChannels

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 38 · prototype

```
UE_API int32 FMeshPaintSkeletalMeshComponentAdapter::GetNumUVChannels() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475525)

<a id="sym-475879"></a>

## FMeshPaintSkeletalMeshComponentAdapter::LineTraceComponent

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 39 · prototype

```
UE_API bool FMeshPaintSkeletalMeshComponentAdapter::LineTraceComponent(struct FHitResult & OutHit,const FVector Start,const FVector End,const struct FCollisionQueryParams & Params) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475526)

<a id="sym-475880"></a>

## FMeshPaintSkeletalMeshComponentAdapter::QueryPaintableTextures

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 40 · prototype

```
UE_API void FMeshPaintSkeletalMeshComponentAdapter::QueryPaintableTextures(int32 MaterialIndex,int32 & OutDefaultIndex,TArray<struct FPaintableTexture> & InOutTextureList)
```

[Разбор связанной реализации](symbols-0476.md#sym-475527)

<a id="sym-475881"></a>

## FMeshPaintSkeletalMeshComponentAdapter::ApplyOrRemoveTextureOverride

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 41 · prototype

```
UE_API void FMeshPaintSkeletalMeshComponentAdapter::ApplyOrRemoveTextureOverride(UTexture * SourceTexture,UTexture * OverrideTexture,FMaterialUpdateContext & MaterialUpdateContext) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475528)

<a id="sym-475882"></a>

## FMeshPaintSkeletalMeshComponentAdapter::AddReferencedObjects

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 42 · prototype

```
UE_API void FMeshPaintSkeletalMeshComponentAdapter::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0476.md#sym-475521)

<a id="sym-475883"></a>

## FMeshPaintSkeletalMeshComponentAdapter::PreEdit

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 43 · prototype

```
UE_API void FMeshPaintSkeletalMeshComponentAdapter::PreEdit()
```

[Разбор связанной реализации](symbols-0476.md#sym-475530)

<a id="sym-475884"></a>

## FMeshPaintSkeletalMeshComponentAdapter::PostEdit

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 44 · prototype

```
UE_API void FMeshPaintSkeletalMeshComponentAdapter::PostEdit()
```

[Разбор связанной реализации](symbols-0476.md#sym-475531)

<a id="sym-475885"></a>

## FMeshPaintSkeletalMeshComponentAdapter::GetTextureCoordinate

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 45 · prototype

```
UE_API void FMeshPaintSkeletalMeshComponentAdapter::GetTextureCoordinate(int32 VertexIndex,int32 ChannelIndex,FVector2D & OutTextureCoordinate) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475529)

<a id="sym-475886"></a>

## FMeshPaintSkeletalMeshComponentAdapter::GetVertexColor

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 46 · prototype

```
UE_API void FMeshPaintSkeletalMeshComponentAdapter::GetVertexColor(int32 VertexIndex,FColor & OutColor,bool bInstance=true) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475532)

<a id="sym-475887"></a>

## FMeshPaintSkeletalMeshComponentAdapter::SetVertexColor

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 47 · prototype

```
UE_API void FMeshPaintSkeletalMeshComponentAdapter::SetVertexColor(int32 VertexIndex,FColor Color,bool bInstance=true)
```

[Разбор связанной реализации](symbols-0476.md#sym-475533)

<a id="sym-475888"></a>

## FMeshPaintSkeletalMeshComponentAdapter::GetComponentToWorldMatrix

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 48 · prototype

```
UE_API FMatrix FMeshPaintSkeletalMeshComponentAdapter::GetComponentToWorldMatrix() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475534)

<a id="sym-475889"></a>

## FMeshPaintSkeletalMeshComponentAdapter::InitializeVertexData

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 52 · prototype

```
UE_API bool FMeshPaintSkeletalMeshComponentAdapter::InitializeVertexData()
```

[Разбор связанной реализации](symbols-0476.md#sym-475518)

Комментарий исходника

```
Start FBaseMeshPaintGeometryAdapter Overrides
```

<a id="sym-475890"></a>

## FMeshPaintSkeletalMeshComponentAdapter::OnSkeletalMeshChanged

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 56 · prototype

```
UE_API void FMeshPaintSkeletalMeshComponentAdapter::OnSkeletalMeshChanged()
```

[Разбор связанной реализации](symbols-0476.md#sym-475515)

Комментарий исходника

```
Callback for when the skeletal mesh on the component is changed
```

<a id="sym-475891"></a>

## FMeshPaintSkeletalMeshComponentAdapter::OnPostMeshCached

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 58 · prototype

```
UE_API void FMeshPaintSkeletalMeshComponentAdapter::OnPostMeshCached(USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0476.md#sym-475516)

Комментарий исходника

```
Callback for when skeletal mesh DDC data is rebuild
```

<a id="sym-475892"></a>

## FMeshPaintSkeletalMeshComponentAdapterFactory::Construct

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 87 · prototype

```
UE_API TSharedPtr<IMeshPaintComponentAdapter> FMeshPaintSkeletalMeshComponentAdapterFactory::Construct(UMeshComponent * InComponent,int32 InMeshLODIndex) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475535)

<a id="sym-475893"></a>

## FMeshPaintSkeletalMeshComponentAdapterFactory::InitializeAdapterGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 88 · function

```
void FMeshPaintSkeletalMeshComponentAdapterFactory::InitializeAdapterGlobals()
```

Передаёт управление FMeshPaintSkeletalMeshComponentAdapter::InitializeAdapterGlobals без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–88

```
88 Вызывает FMeshPaintSkeletalMeshComponentAdapter::InitializeAdapterGlobals()
```

<a id="sym-475894"></a>

## FMeshPaintSkeletalMeshComponentAdapterFactory::AddReferencedObjectsGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 89 · function

```
void FMeshPaintSkeletalMeshComponentAdapterFactory::AddReferencedObjectsGlobals(FReferenceCollector & Collector)
```

Передаёт управление FMeshPaintSkeletalMeshComponentAdapter::AddReferencedObjectsGlobals с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 89–89

```
89 Вызывает FMeshPaintSkeletalMeshComponentAdapter::AddReferencedObjectsGlobals(Collector)
```

<a id="sym-475895"></a>

## FMeshPaintSkeletalMeshComponentAdapterFactory::CleanupGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSkeletalMeshAdapter.h, строка 90 · function

```
void FMeshPaintSkeletalMeshComponentAdapterFactory::CleanupGlobals()
```

Передаёт управление FMeshPaintSkeletalMeshComponentAdapter::CleanupGlobals без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–90

```
90 Вызывает FMeshPaintSkeletalMeshComponentAdapter::CleanupGlobals()
```

<a id="sym-475896"></a>

## FMeshPaintSplineMeshComponentAdapter::InitializeVertexData

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSplineMeshAdapter.h, строка 15 · prototype

```
UE_API bool FMeshPaintSplineMeshComponentAdapter::InitializeVertexData()
```

[Разбор связанной реализации](symbols-0476.md#sym-475536)

<a id="sym-475897"></a>

## FMeshPaintSplineMeshComponentAdapterFactory::Construct

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintSplineMeshAdapter.h, строка 24 · prototype

```
UE_API TSharedPtr<IMeshPaintComponentAdapter> FMeshPaintSplineMeshComponentAdapterFactory::Construct(class UMeshComponent * InComponent,int32 MeshLODIndex) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475537)

<a id="sym-475898"></a>

## FMeshPaintStaticMeshComponentAdapter::InitializeAdapterGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 22 · prototype

```
UE_API void FMeshPaintStaticMeshComponentAdapter::InitializeAdapterGlobals()
```

[Разбор связанной реализации](symbols-0476.md#sym-475545)

<a id="sym-475899"></a>

## FMeshPaintStaticMeshComponentAdapter::AddReferencedObjectsGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 23 · prototype

```
UE_API void FMeshPaintStaticMeshComponentAdapter::AddReferencedObjectsGlobals(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0476.md#sym-475546)

<a id="sym-475900"></a>

## FMeshPaintStaticMeshComponentAdapter::CleanupGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 24 · prototype

```
UE_API void FMeshPaintStaticMeshComponentAdapter::CleanupGlobals()
```

[Разбор связанной реализации](symbols-0476.md#sym-475547)

<a id="sym-475901"></a>

## FMeshPaintStaticMeshComponentAdapter::Construct

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 26 · prototype

```
UE_API bool FMeshPaintStaticMeshComponentAdapter::Construct(UMeshComponent * InComponent,int32 InMeshLODIndex)
```

[Разбор связанной реализации](symbols-0476.md#sym-475538)

Комментарий исходника

```
Start IMeshPaintGeometryAdapter Overrides
```

<a id="sym-475902"></a>

## FMeshPaintStaticMeshComponentAdapter::~FMeshPaintStaticMeshComponentAdapter

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 27 · prototype

```
UE_API FMeshPaintStaticMeshComponentAdapter::~FMeshPaintStaticMeshComponentAdapter()
```

[Разбор связанной реализации](symbols-0476.md#sym-475539)

<a id="sym-475903"></a>

## FMeshPaintStaticMeshComponentAdapter::Initialize

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 28 · prototype

```
UE_API bool FMeshPaintStaticMeshComponentAdapter::Initialize()
```

[Разбор связанной реализации](symbols-0476.md#sym-475542)

<a id="sym-475904"></a>

## FMeshPaintStaticMeshComponentAdapter::OnAdded

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 29 · function

```
void FMeshPaintStaticMeshComponentAdapter::OnAdded()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-475905"></a>

## FMeshPaintStaticMeshComponentAdapter::OnRemoved

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 30 · function

```
void FMeshPaintStaticMeshComponentAdapter::OnRemoved()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-475906"></a>

## FMeshPaintStaticMeshComponentAdapter::IsValid

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 31 · function

```
bool FMeshPaintStaticMeshComponentAdapter::IsValid() const
```

AST · строки 31–31

```
31 Возвращает StaticMeshComponent.IsValid() && ReferencedStaticMesh && StaticMeshComponent->GetStaticMesh() == ReferencedStaticMesh
```

<a id="sym-475907"></a>

## FMeshPaintStaticMeshComponentAdapter::SupportsTexturePaint

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 32 · function

```
bool FMeshPaintStaticMeshComponentAdapter::SupportsTexturePaint() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-475908"></a>

## FMeshPaintStaticMeshComponentAdapter::SupportsTextureColorPaint

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 33 · function

```
bool FMeshPaintStaticMeshComponentAdapter::SupportsTextureColorPaint() const
```

AST · строки 33–33

```
33 Возвращает StaticMeshComponent.IsValid() && StaticMeshComponent->CanMeshPaintTextureColors()
```

<a id="sym-475909"></a>

## FMeshPaintStaticMeshComponentAdapter::GetNumUVChannels

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 34 · prototype

```
UE_API int32 FMeshPaintStaticMeshComponentAdapter::GetNumUVChannels() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475549)

<a id="sym-475910"></a>

## FMeshPaintStaticMeshComponentAdapter::SupportsVertexPaint

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 35 · function

```
bool FMeshPaintStaticMeshComponentAdapter::SupportsVertexPaint() const
```

AST · строки 35–35

```
35 Возвращает StaticMeshComponent.IsValid() && StaticMeshComponent->CanMeshPaintVertexColors()
```

<a id="sym-475911"></a>

## FMeshPaintStaticMeshComponentAdapter::LineTraceComponent

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 36 · prototype

```
UE_API bool FMeshPaintStaticMeshComponentAdapter::LineTraceComponent(struct FHitResult & OutHit,const FVector Start,const FVector End,const struct FCollisionQueryParams & Params) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475550)

<a id="sym-475912"></a>

## FMeshPaintStaticMeshComponentAdapter::QueryPaintableTextures

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 37 · prototype

```
UE_API void FMeshPaintStaticMeshComponentAdapter::QueryPaintableTextures(int32 MaterialIndex,int32 & OutDefaultIndex,TArray<struct FPaintableTexture> & InOutTextureList)
```

[Разбор связанной реализации](symbols-0476.md#sym-475551)

<a id="sym-475913"></a>

## FMeshPaintStaticMeshComponentAdapter::ApplyOrRemoveTextureOverride

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 38 · prototype

```
UE_API void FMeshPaintStaticMeshComponentAdapter::ApplyOrRemoveTextureOverride(UTexture * SourceTexture,UTexture * OverrideTexture,FMaterialUpdateContext & MaterialUpdateContext) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475552)

<a id="sym-475914"></a>

## FMeshPaintStaticMeshComponentAdapter::AddReferencedObjects

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 39 · prototype

```
UE_API void FMeshPaintStaticMeshComponentAdapter::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0476.md#sym-475548)

<a id="sym-475915"></a>

## FMeshPaintStaticMeshComponentAdapter::GetTextureCoordinate

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 40 · prototype

```
UE_API void FMeshPaintStaticMeshComponentAdapter::GetTextureCoordinate(int32 VertexIndex,int32 ChannelIndex,FVector2D & OutTextureCoordinate) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475556)

<a id="sym-475916"></a>

## FMeshPaintStaticMeshComponentAdapter::GetVertexColor

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 41 · prototype

```
UE_API void FMeshPaintStaticMeshComponentAdapter::GetVertexColor(int32 VertexIndex,FColor & OutColor,bool bInstance=true) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475553)

<a id="sym-475917"></a>

## FMeshPaintStaticMeshComponentAdapter::SetVertexColor

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 42 · prototype

```
UE_API void FMeshPaintStaticMeshComponentAdapter::SetVertexColor(int32 VertexIndex,FColor Color,bool bInstance=true)
```

[Разбор связанной реализации](symbols-0476.md#sym-475554)

<a id="sym-475918"></a>

## FMeshPaintStaticMeshComponentAdapter::GetComponentToWorldMatrix

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 43 · prototype

```
UE_API FMatrix FMeshPaintStaticMeshComponentAdapter::GetComponentToWorldMatrix() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475555)

<a id="sym-475919"></a>

## FMeshPaintStaticMeshComponentAdapter::PreEdit

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 44 · prototype

```
UE_API void FMeshPaintStaticMeshComponentAdapter::PreEdit()
```

[Разбор связанной реализации](symbols-0476.md#sym-475557)

<a id="sym-475920"></a>

## FMeshPaintStaticMeshComponentAdapter::PostEdit

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 45 · prototype

```
UE_API void FMeshPaintStaticMeshComponentAdapter::PostEdit()
```

[Разбор связанной реализации](symbols-0476.md#sym-475544)

<a id="sym-475921"></a>

## FMeshPaintStaticMeshComponentAdapter::InitializeVertexData

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 49 · prototype

```
UE_API bool FMeshPaintStaticMeshComponentAdapter::InitializeVertexData()
```

[Разбор связанной реализации](symbols-0476.md#sym-475543)

Комментарий исходника

```
Begin FMeshBasePaintGeometryAdapter
```

<a id="sym-475922"></a>

## FMeshPaintStaticMeshComponentAdapter::OnPostMeshBuild

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 54 · prototype

```
UE_API void FMeshPaintStaticMeshComponentAdapter::OnPostMeshBuild(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-0476.md#sym-475540)

Комментарий исходника

```
Callback for when the static mesh data is rebuilt
```

<a id="sym-475923"></a>

## FMeshPaintStaticMeshComponentAdapter::OnStaticMeshChanged

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 56 · prototype

```
UE_API void FMeshPaintStaticMeshComponentAdapter::OnStaticMeshChanged(UStaticMeshComponent * StaticMeshComponent)
```

[Разбор связанной реализации](symbols-0476.md#sym-475541)

Комментарий исходника

```
Callback for when the static mesh on the component is changed
```

<a id="sym-475924"></a>

## FMeshPaintStaticMeshComponentAdapterFactory::Construct

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 77 · prototype

```
UE_API TSharedPtr<IMeshPaintComponentAdapter> FMeshPaintStaticMeshComponentAdapterFactory::Construct(class UMeshComponent * InComponent,int32 InMeshLODIndex) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475558)

<a id="sym-475925"></a>

## FMeshPaintStaticMeshComponentAdapterFactory::InitializeAdapterGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 78 · function

```
void FMeshPaintStaticMeshComponentAdapterFactory::InitializeAdapterGlobals()
```

Передаёт управление FMeshPaintStaticMeshComponentAdapter::InitializeAdapterGlobals без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–78

```
78 Вызывает FMeshPaintStaticMeshComponentAdapter::InitializeAdapterGlobals()
```

<a id="sym-475926"></a>

## FMeshPaintStaticMeshComponentAdapterFactory::AddReferencedObjectsGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 79 · function

```
void FMeshPaintStaticMeshComponentAdapterFactory::AddReferencedObjectsGlobals(FReferenceCollector & Collector)
```

Передаёт управление FMeshPaintStaticMeshComponentAdapter::AddReferencedObjectsGlobals с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 79–79

```
79 Вызывает FMeshPaintStaticMeshComponentAdapter::AddReferencedObjectsGlobals(Collector)
```

<a id="sym-475927"></a>

## FMeshPaintStaticMeshComponentAdapterFactory::CleanupGlobals

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintStaticMeshAdapter.h, строка 80 · function

```
void FMeshPaintStaticMeshComponentAdapterFactory::CleanupGlobals()
```

Передаёт управление FMeshPaintStaticMeshComponentAdapter::CleanupGlobals без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–80

```
80 Вызывает FMeshPaintStaticMeshComponentAdapter::CleanupGlobals()
```

<a id="sym-475928"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintingToolsetTypes.h, строка 17 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FApplyVertexPaintData,const FMeshPaintParameters &,const FLinearColor &,FLinearColor &,const float)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FApplyVertexPaintData,const FMeshPaintParameters &,const FLinearColor &,FLinearColor &,const float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-475929"></a>

## FPaintableTexture::FPaintableTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintingToolsetTypes.h, строка 95 · function

```
FPaintableTexture::FPaintableTexture()
```

AST · строки 95–99

```
96 Инициализирует — : Texture(nullptr) , UVChannelIndex(0) , bIsMeshTexture(false)
99 Пустое тело функции.
```

<a id="sym-475930"></a>

## FPaintableTexture::FPaintableTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintingToolsetTypes.h, строка 105 · function

```
FPaintableTexture::FPaintableTexture(T InTexture=nullptr,uint32 InUVChannelIndex=0,bool bInIsMeshTexture=false)
```

AST · строки 105–109

```
106 Инициализирует — : Texture(InTexture) , UVChannelIndex(InUVChannelIndex) , bIsMeshTexture(bInIsMeshTexture)
109 Пустое тело функции.
```

<a id="sym-475931"></a>

## FPaintableTexture::operator ==

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintingToolsetTypes.h, строка 112 · function

```
bool FPaintableTexture::operator ==(const FPaintableTexture & rhs) const
```

AST · строки 112–115

```
114 Возвращает Texture == rhs.Texture && UVChannelIndex == rhs.UVChannelIndex && bIsMeshTexture == rhs.bIsMeshTexture
```

<a id="sym-475932"></a>

## FPaintTexture2DData::FPaintTexture2DData

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintingToolsetTypes.h, строка 123 · prototype

```
GENERATED_USTRUCT_BODY () FPaintTexture2DData::FPaintTexture2DData()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-475933"></a>

## FPaintTexture2DData::FPaintTexture2DData

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshPaintingToolsetTypes.h, строка 125 · function

```
FPaintTexture2DData::FPaintTexture2DData(UTexture2D * InPaintingTexture2D)
```

AST · строки 125–128

```
126 Инициализирует — : PaintingTexture2D(InPaintingTexture2D)
127 Пустое тело функции.
```

<a id="sym-475934"></a>

## UVertexAdapterClickToolBuilder::CanBuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshSelect.h, строка 25 · prototype

```
UE_API bool UVertexAdapterClickToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475565)

<a id="sym-475935"></a>

## UVertexAdapterClickToolBuilder::BuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshSelect.h, строка 26 · prototype

```
UE_API UInteractiveTool * UVertexAdapterClickToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475566)

<a id="sym-475936"></a>

## UTextureColorAdapterClickToolBuilder::CanBuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshSelect.h, строка 39 · prototype

```
UE_API bool UTextureColorAdapterClickToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475567)

<a id="sym-475937"></a>

## UTextureColorAdapterClickToolBuilder::BuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshSelect.h, строка 40 · prototype

```
UE_API UInteractiveTool * UTextureColorAdapterClickToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475568)

<a id="sym-475938"></a>

## UTextureAssetAdapterClickToolBuilder::CanBuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshSelect.h, строка 53 · prototype

```
UE_API bool UTextureAssetAdapterClickToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475569)

<a id="sym-475939"></a>

## UTextureAssetAdapterClickToolBuilder::BuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshSelect.h, строка 54 · prototype

```
UE_API UInteractiveTool * UTextureAssetAdapterClickToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475570)

<a id="sym-475940"></a>

## UMeshClickTool::UMeshClickTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshSelect.h, строка 76 · prototype

```
UE_API UMeshClickTool::UMeshClickTool()
```

[Разбор связанной реализации](symbols-0476.md#sym-475571)

<a id="sym-475941"></a>

## UMeshClickTool::Setup

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshSelect.h, строка 79 · prototype

```
UE_API void UMeshClickTool::Setup()
```

[Разбор связанной реализации](symbols-0476.md#sym-475572)

Комментарий исходника

```
USingleClickTool overrides
```

<a id="sym-475942"></a>

## UMeshClickTool::OnUpdateModifierState

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshSelect.h, строка 80 · prototype

```
UE_API void UMeshClickTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0476.md#sym-475573)

<a id="sym-475943"></a>

## UMeshClickTool::IsHitByClick

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshSelect.h, строка 81 · prototype

```
UE_API FInputRayHit UMeshClickTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0476.md#sym-475574)

<a id="sym-475944"></a>

## UMeshClickTool::OnClicked

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshSelect.h, строка 82 · prototype

```
UE_API void UMeshClickTool::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0476.md#sym-475575)

<a id="sym-475945"></a>

## UMeshClickTool::IsMeshAdapterSupported

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshSelect.h, строка 83 · prototype

```
UE_API bool UMeshClickTool::IsMeshAdapterSupported(TSharedPtr<IMeshPaintComponentAdapter> MeshAdapter) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475576)

<a id="sym-475946"></a>

## UMeshClickTool::AllowsMultiselect

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshSelect.h, строка 84 · function

```
bool UMeshClickTool::AllowsMultiselect() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 84–84

```
84 Возвращает false
```

<a id="sym-475947"></a>

## UVertexAdapterClickTool::AllowsMultiselect

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshSelect.h, строка 101 · function

```
bool UVertexAdapterClickTool::AllowsMultiselect() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 101–101

```
101 Возвращает true
```

<a id="sym-475948"></a>

## UTextureColorAdapterClickTool::AllowsMultiselect

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshSelect.h, строка 110 · function

```
bool UTextureColorAdapterClickTool::AllowsMultiselect() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 110–110

```
110 Возвращает true
```

<a id="sym-475949"></a>

## UMeshTextureColorPaintingToolBuilder::CanBuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 36 · prototype

```
UE_API bool UMeshTextureColorPaintingToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475577)

<a id="sym-475950"></a>

## UMeshTextureColorPaintingToolBuilder::BuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 37 · prototype

```
UE_API UInteractiveTool * UMeshTextureColorPaintingToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475578)

<a id="sym-475951"></a>

## UMeshTextureAssetPaintingToolBuilder::CanBuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 51 · prototype

```
UE_API bool UMeshTextureAssetPaintingToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475579)

<a id="sym-475952"></a>

## UMeshTextureAssetPaintingToolBuilder::BuildTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 52 · prototype

```
UE_API UInteractiveTool * UMeshTextureAssetPaintingToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475580)

<a id="sym-475953"></a>

## UMeshTexturePaintingToolProperties::GetWriteMask

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 100 · function

```
void UMeshTexturePaintingToolProperties::GetWriteMask(bool & bOutWriteRed,bool & bOutWriteGreen,bool & bOutWriteBlue,bool & bOutWriteAlpha) const
```

AST · строки 100–106

```
102 Записывает в bOutWriteRed значение bWriteRed
103 Записывает в bOutWriteGreen значение bWriteGreen
104 Записывает в bOutWriteBlue значение bWriteBlue
105 Записывает в bOutWriteAlpha значение bWriteAlpha
```

<a id="sym-475954"></a>

## UMeshTextureAssetPaintingToolProperties::GetChannelNames

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 151 · prototype

```
TArray<FName> UMeshTextureAssetPaintingToolProperties::GetChannelNames() const
```

[Разбор связанной реализации](symbols-0476.md#sym-475641)

Комментарий исходника

```
Helper function to get the ChannelNames from the currently selected ChannelSet.
```

<a id="sym-475955"></a>

## UMeshTextureAssetPaintingToolProperties::CanEditChange

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 155 · prototype

```
bool UMeshTextureAssetPaintingToolProperties::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475642)

Комментарий исходника

```
Begin UObject Interface.
```

<a id="sym-475956"></a>

## UMeshTextureAssetPaintingToolProperties::GetWriteMask

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 160 · prototype

```
void UMeshTextureAssetPaintingToolProperties::GetWriteMask(bool & bOutWriteRed,bool & bOutWriteGreen,bool & bOutWriteBlue,bool & bOutWriteAlpha) const
```

[Разбор связанной реализации](symbols-0476.md#sym-475643)

Комментарий исходника

```
Begin UMeshTexturePaintingToolProperties Interface.
```

<a id="sym-475957"></a>

## UMeshTexturePaintingTool::UMeshTexturePaintingTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 174 · prototype

```
UE_API UMeshTexturePaintingTool::UMeshTexturePaintingTool()
```

[Разбор связанной реализации](symbols-0476.md#sym-475581)

<a id="sym-475958"></a>

## UMeshTexturePaintingTool::DECLARE_DELEGATE_OneParam

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 176 · prototype

```
UMeshTexturePaintingTool::DECLARE_DELEGATE_OneParam(FOnPaintingFinishedDelegate,UMeshComponent *)
```

Явное объявление · строки 176–176

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPaintingFinishedDelegate,UMeshComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-475959"></a>

## UMeshTexturePaintingTool::OnPaintingFinished

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 177 · function

```
FOnPaintingFinishedDelegate & UMeshTexturePaintingTool::OnPaintingFinished()
```

Границы Ctags · строки 177–177

```
177 Возвращает OnPaintingFinishedDelegate
```

<a id="sym-475960"></a>

## UMeshTexturePaintingTool::FloodCurrentPaintTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 179 · prototype

```
UE_API void UMeshTexturePaintingTool::FloodCurrentPaintTexture()
```

[Разбор связанной реализации](symbols-0476.md#sym-475614)

<a id="sym-475961"></a>

## UMeshTexturePaintingTool::GetModifiedTexturesToSave

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 181 · function

```
void UMeshTexturePaintingTool::GetModifiedTexturesToSave(TArray<UObject * > & OutTexturesToSave) const
```

AST · строки 181–181

```
181 Пустое тело функции.
```

<a id="sym-475962"></a>

## UMeshTexturePaintingTool::GetSelectedUVChannel

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 182 · function

```
int32 UMeshTexturePaintingTool::GetSelectedUVChannel(UMeshComponent const * InMeshComponent) const
```

AST · строки 182–182

```
182 Возвращает 0
```

<a id="sym-475963"></a>

## UMeshTexturePaintingTool::Setup

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 186 · prototype

```
UE_API void UMeshTexturePaintingTool::Setup()
```

[Разбор связанной реализации](symbols-0476.md#sym-475582)

Комментарий исходника

```
Begin UInteractiveTool Interface.
```

<a id="sym-475964"></a>

## UMeshTexturePaintingTool::Shutdown

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 187 · prototype

```
UE_API void UMeshTexturePaintingTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0476.md#sym-475583)

<a id="sym-475965"></a>

## UMeshTexturePaintingTool::Render

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 188 · prototype

```
UE_API void UMeshTexturePaintingTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0476.md#sym-475584)

<a id="sym-475966"></a>

## UMeshTexturePaintingTool::OnTick

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 189 · prototype

```
UE_API void UMeshTexturePaintingTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0476.md#sym-475585)

<a id="sym-475967"></a>

## UMeshTexturePaintingTool::HasCancel

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 190 · function

```
bool UMeshTexturePaintingTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 190–190

```
190 Возвращает false
```

<a id="sym-475968"></a>

## UMeshTexturePaintingTool::HasAccept

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 191 · function

```
bool UMeshTexturePaintingTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 191–191

```
191 Возвращает false
```

<a id="sym-475969"></a>

## UMeshTexturePaintingTool::CanAccept

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 192 · function

```
bool UMeshTexturePaintingTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 192–192

```
192 Возвращает false
```

<a id="sym-475970"></a>

## UMeshTexturePaintingTool::CanBeginClickDragSequence

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 193 · prototype

```
UE_API FInputRayHit UMeshTexturePaintingTool::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0476.md#sym-475596)

<a id="sym-475971"></a>

## UMeshTexturePaintingTool::OnUpdateModifierState

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 194 · prototype

```
UE_API void UMeshTexturePaintingTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0476.md#sym-475597)

<a id="sym-475972"></a>

## UMeshTexturePaintingTool::OnBeginDrag

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 195 · prototype

```
UE_API void UMeshTexturePaintingTool::OnBeginDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0476.md#sym-475598)

<a id="sym-475973"></a>

## UMeshTexturePaintingTool::OnUpdateDrag

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 196 · prototype

```
UE_API void UMeshTexturePaintingTool::OnUpdateDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0476.md#sym-475599)

<a id="sym-475974"></a>

## UMeshTexturePaintingTool::OnEndDrag

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 197 · prototype

```
UE_API void UMeshTexturePaintingTool::OnEndDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0476.md#sym-475600)

<a id="sym-475975"></a>

## UMeshTexturePaintingTool::HitTest

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 198 · prototype

```
UE_API bool UMeshTexturePaintingTool::HitTest(const FRay & Ray,FHitResult & OutHit)
```

[Разбор связанной реализации](symbols-0476.md#sym-475601)

<a id="sym-475976"></a>

## UMeshTexturePaintingTool::OnPropertyModified

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 199 · prototype

```
UE_API void UMeshTexturePaintingTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0476.md#sym-475586)

<a id="sym-475977"></a>

## UMeshTexturePaintingTool::EstimateMaximumTargetDimension

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 200 · prototype

```
UE_API double UMeshTexturePaintingTool::EstimateMaximumTargetDimension()
```

[Разбор связанной реализации](symbols-0476.md#sym-475587)

<a id="sym-475978"></a>

## UMeshTexturePaintingTool::GetPaintTargetData

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 203 · prototype

```
UE_API FPaintTexture2DData * UMeshTexturePaintingTool::GetPaintTargetData(const UTexture2D * InTexture)
```

[Разбор связанной реализации](symbols-0476.md#sym-475603)

<a id="sym-475979"></a>

## UMeshTexturePaintingTool::AddPaintTargetData

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 204 · prototype

```
UE_API FPaintTexture2DData * UMeshTexturePaintingTool::AddPaintTargetData(UTexture2D * InTexture)
```

[Разбор связанной реализации](symbols-0476.md#sym-475604)

<a id="sym-475980"></a>

## UMeshTexturePaintingTool::SetAllTextureOverrides

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 206 · prototype

```
UE_API void UMeshTexturePaintingTool::SetAllTextureOverrides(FMaterialUpdateContext & MaterialUpdateContext)
```

[Разбор связанной реализации](symbols-0476.md#sym-475613)

<a id="sym-475981"></a>

## UMeshTexturePaintingTool::ClearAllTextureOverrides

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 207 · prototype

```
UE_API void UMeshTexturePaintingTool::ClearAllTextureOverrides(FMaterialUpdateContext & MaterialUpdateContext)
```

[Разбор связанной реализации](symbols-0476.md#sym-475612)

<a id="sym-475982"></a>

## UMeshTexturePaintingTool::GetSelectedPaintTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 209 · function

```
UTexture2D * UMeshTexturePaintingTool::GetSelectedPaintTexture(UMeshComponent const * InMeshComponent) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 209–209

```
209 Возвращает nullptr
```

<a id="sym-475983"></a>

## UMeshTexturePaintingTool::CacheTexturePaintData

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 210 · function

```
void UMeshTexturePaintingTool::CacheTexturePaintData()
```

AST · строки 210–210

```
210 Пустое тело функции.
```

<a id="sym-475984"></a>

## UMeshTexturePaintingTool::CanPaintTextureToComponent

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 211 · function

```
bool UMeshTexturePaintingTool::CanPaintTextureToComponent(UTexture * InTexture,UMeshComponent const * InMeshComponent) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 211–211

```
211 Возвращает false
```

<a id="sym-475985"></a>

## UMeshTexturePaintingTool::ApplyWorldChannelUVs

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 212 · function

```
void UMeshTexturePaintingTool::ApplyWorldChannelUVs(TArrayView<FTexturePaintTriangleInfo> TriangleInfo) const
```

AST · строки 212–212

```
212 Пустое тело функции.
```

<a id="sym-475986"></a>

## UMeshTexturePaintingTool::CacheSelectionData

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 215 · prototype

```
void UMeshTexturePaintingTool::CacheSelectionData()
```

[Разбор связанной реализации](symbols-0476.md#sym-475591)

<a id="sym-475987"></a>

## UMeshTexturePaintingTool::AddTextureOverrideToComponent

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 216 · prototype

```
void UMeshTexturePaintingTool::AddTextureOverrideToComponent(FPaintTexture2DData & TextureData,UMeshComponent * MeshComponent,const IMeshPaintComponentAdapter * MeshPaintAdapter,FMaterialUpdateContext & MaterialUpdateContext)
```

[Разбор связанной реализации](symbols-0476.md#sym-475594)

<a id="sym-475988"></a>

## UMeshTexturePaintingTool::CalculateTargetEdgeLength

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 217 · prototype

```
double UMeshTexturePaintingTool::CalculateTargetEdgeLength(int TargetTriCount)
```

[Разбор связанной реализации](symbols-0476.md#sym-475588)

<a id="sym-475989"></a>

## UMeshTexturePaintingTool::StartPaintingTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 218 · prototype

```
void UMeshTexturePaintingTool::StartPaintingTexture(UMeshComponent * InMeshComponent,const IMeshPaintComponentAdapter & GeometryInfo)
```

[Разбор связанной реализации](symbols-0476.md#sym-475606)

<a id="sym-475990"></a>

## UMeshTexturePaintingTool::UpdateResult

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 219 · prototype

```
void UMeshTexturePaintingTool::UpdateResult()
```

[Разбор связанной реализации](symbols-0476.md#sym-475595)

<a id="sym-475991"></a>

## UMeshTexturePaintingTool::GatherTextureTriangles

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 220 · prototype

```
void UMeshTexturePaintingTool::GatherTextureTriangles(IMeshPaintComponentAdapter * Adapter,int32 TriangleIndex,const int32 VertexIndices[3],TArray<FTexturePaintTriangleInfo> * TriangleInfo,TArray<FTexturePaintMeshSectionInfo> * SectionInfos,int32 UVChannelIndex)
```

[Разбор связанной реализации](symbols-0476.md#sym-475605)

<a id="sym-475992"></a>

## UMeshTexturePaintingTool::Paint

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 221 · prototype

```
bool UMeshTexturePaintingTool::Paint(const FVector & InRayOrigin,const FVector & InRayDirection)
```

[Разбор связанной реализации](symbols-0476.md#sym-475589)

<a id="sym-475993"></a>

## UMeshTexturePaintingTool::Paint

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 222 · prototype

```
bool UMeshTexturePaintingTool::Paint(const TArrayView<TPair<FVector,FVector>> & Rays)
```

[Разбор связанной реализации](symbols-0476.md#sym-475590)

<a id="sym-475994"></a>

## UMeshTexturePaintingTool::PaintTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 223 · prototype

```
void UMeshTexturePaintingTool::PaintTexture(FMeshPaintParameters & InParams,int32 UVChannel,TArray<FTexturePaintTriangleInfo> & InInfluencedTriangles,UMeshComponent * MeshComponent,const IMeshPaintComponentAdapter & GeometryInfo,FMeshPaintParameters * LastParams=nullptr)
```

[Разбор связанной реализации](symbols-0476.md#sym-475607)

<a id="sym-475995"></a>

## UMeshTexturePaintingTool::PaintInternal

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 224 · prototype

```
bool UMeshTexturePaintingTool::PaintInternal(const TArrayView<TPair<FVector,FVector>> & Rays,EMeshPaintModeAction PaintAction,float PaintStrength)
```

[Разбор связанной реализации](symbols-0476.md#sym-475592)

<a id="sym-475996"></a>

## UMeshTexturePaintingTool::FinishPaintingTexture

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 225 · prototype

```
void UMeshTexturePaintingTool::FinishPaintingTexture()
```

[Разбор связанной реализации](symbols-0476.md#sym-475611)

<a id="sym-475997"></a>

## UMeshTexturePaintingTool::FinishPainting

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 226 · prototype

```
void UMeshTexturePaintingTool::FinishPainting()
```

[Разбор связанной реализации](symbols-0476.md#sym-475602)

<a id="sym-475998"></a>

## UMeshTextureColorPaintingTool::UMeshTextureColorPaintingTool

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 281 · prototype

```
UE_API UMeshTextureColorPaintingTool::UMeshTextureColorPaintingTool()
```

[Разбор связанной реализации](symbols-0476.md#sym-475615)

<a id="sym-475999"></a>

## UMeshTextureColorPaintingTool::Setup

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 285 · prototype

```
UE_API void UMeshTextureColorPaintingTool::Setup()
```

[Разбор связанной реализации](symbols-0476.md#sym-475616)

Комментарий исходника

```
Begin UInteractiveTool Interface.
```

<a id="sym-476000"></a>

## UMeshTextureColorPaintingTool::AllowsMultiselect

Plugins/MeshPainting/Source/MeshPaintingToolset/Public/MeshTexturePaintingTool.h, строка 289 · function

```
bool UMeshTextureColorPaintingTool::AllowsMultiselect() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 289–289

```
289 Возвращает true
```

