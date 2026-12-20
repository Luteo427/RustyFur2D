# Записи 917001–918000

[По модулям](README.md) · [Предыдущий том](symbols-0917.md) · [Следующий том](symbols-0919.md)

<a id="sym-917001"></a>

## UEditorOnlyModifierFactory::GetDisplayName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/EditorOnlyModifierFactory.h, строка 20 · prototype

```
FText UEditorOnlyModifierFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916996)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-917002"></a>

## UEditorOnlyModifierFactory::GetToolTip

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/EditorOnlyModifierFactory.h, строка 21 · prototype

```
FText UEditorOnlyModifierFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916997)

<a id="sym-917003"></a>

## UEditorOnlyModifierFactory::FactoryCreateNew

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/EditorOnlyModifierFactory.h, строка 22 · prototype

```
UObject * UEditorOnlyModifierFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0917.md#sym-916998)

<a id="sym-917004"></a>

## UEditorOnlyModifierFactory::GetMenuCategories

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/EditorOnlyModifierFactory.h, строка 23 · prototype

```
uint32 UEditorOnlyModifierFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916999)

<a id="sym-917005"></a>

## UVCamModifierFactory::UVCamModifierFactory

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamModifierFactory.cpp, строка 13 · function

```
UVCamModifierFactory::UVCamModifierFactory()
```

AST · строки 13–20

```
15 Записывает в SupportedClass значение UBlueprint::StaticClass()
16 Записывает в ParentClass значение UVCamBlueprintModifier::StaticClass()
18 Записывает в bCreateNew значение true
19 Записывает в bEditAfterNew значение true
```

<a id="sym-917006"></a>

## UVCamModifierFactory::GetDisplayName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamModifierFactory.cpp, строка 22 · function

```
FText UVCamModifierFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "VCam Modifier". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("DisplayName", "VCam Modifier")
```

<a id="sym-917007"></a>

## UVCamModifierFactory::GetToolTip

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamModifierFactory.cpp, строка 27 · function

```
FText UVCamModifierFactory::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "Tooltip", "Modifiers can manipulate the camera associated with a VCam Component. You can create custom modifiers with Blueprints or C++ and add them to the modifier stack of a VCam Component to layer different effects.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает LOCTEXT("Tooltip", "Modifiers can manipulate the camera associated with a VCam Component. You can create custom modifiers with Blueprints or C++ and add them to the modifier stack of a VCam Component to layer different effects.")
```

<a id="sym-917008"></a>

## UVCamModifierFactory::FactoryCreateNew

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamModifierFactory.cpp, строка 32 · function

```
UObject * UVCamModifierFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 32–49

```
34 Объявляет — UBlueprint* ModifierBlueprint = nullptr;
35 Если (ensure(SupportedClass == Class))
37   Вызывает ensure(0 != (RF_Public & Flags))
38   Записывает в ModifierBlueprint значение FKismetEditorUtilities::CreateBlueprint(ParentClass, InParent, Name, BPTYPE_Normal, UBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass(), NAME_None)
39   Если (TSubclassOf<UObject> GeneratedClass = ModifierBlueprint->GeneratedClass)
41     Если (UVCamBlueprintModifier* DefaultSubject = GeneratedClass->GetDefaultObject<UVCamBlueprintModifier>())
43       Записывает в DefaultSubject->InputMappingContext значение InputMappingContext
46   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(ModifierBlueprint)
48 Возвращает ModifierBlueprint
```

<a id="sym-917009"></a>

## UVCamModifierFactory::GetMenuCategories

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamModifierFactory.cpp, строка 51 · function

```
uint32 UVCamModifierFactory::GetMenuCategories() const
```

AST · строки 51–54

```
53 Возвращает UE::VCamCoreEditor::IVCamCoreEditorModule::Get().GetAdvancedAssetCategoryForVCam()
```

<a id="sym-917010"></a>

## UVCamModifierFactory::UVCamModifierFactory

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamModifierFactory.h, строка 14 · prototype

```
UVCamModifierFactory::UVCamModifierFactory()
```

[Разбор связанной реализации](symbols-0918.md#sym-917005)

<a id="sym-917011"></a>

## UVCamModifierFactory::GetDisplayName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamModifierFactory.h, строка 17 · prototype

```
FText UVCamModifierFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917006)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-917012"></a>

## UVCamModifierFactory::GetToolTip

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamModifierFactory.h, строка 18 · prototype

```
FText UVCamModifierFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917007)

<a id="sym-917013"></a>

## UVCamModifierFactory::FactoryCreateNew

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamModifierFactory.h, строка 19 · prototype

```
UObject * UVCamModifierFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0918.md#sym-917008)

<a id="sym-917014"></a>

## UVCamModifierFactory::GetMenuCategories

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamModifierFactory.h, строка 20 · prototype

```
uint32 UVCamModifierFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917009)

<a id="sym-917015"></a>

## UVCamObjectWithInputFactory::ConfigureProperties

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamObjectWithInputFactory.cpp, строка 18 · function

```
bool UVCamObjectWithInputFactory::ConfigureProperties()
```

AST · строки 18–148

```
20 Операция — class FVCamWidgetFactoryUI : public TSharedFromThis<FVCamWidgetFactoryUI> { public: FReply OnCreate() { if (PickerWindow.IsValid()) { PickerWindow->RequestDestroyWindow(); } bWasCanceled= false; return FReply::Handled(); } bool WasCanceled() const { return bWasCanceled; } void OpenMappingSelector(UVCamObjectWithInputFactory* Factory) { AssetThumbnailPool = MakeShared<FAssetThumbnailPool>(1); PickerWindow = SNew(SWindow) .Title(LOCTEXT("PickerTitle", "Select Input Mapping Context")) .ClientSize(FVector2D(450, 150)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(10) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("DialogText", "Your class needs an Input Mapping Context if you want to accept hardware input. You can add or change this selection later in the Class Defaults.")) .AutoWrapText(true) ] + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(0, 0, 20, 0)) [ SNew(STextBlock) .Text(LOCTEXT("InputMappingContext", "Input Mapping Context")) ] + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(SObjectPropertyEntryBox) .DisplayThumbnail(true) .ThumbnailPool(AssetThumbnailPool) .AllowClear(true) .DisplayUseSelected(false) .DisplayBrowse(false) .AllowedClass(UInputMappingContext::StaticClass()) .ObjectPath_Lambda([Factory]() -> FString { return (Factory && Factory->InputMappingContext) ? Factory->InputMappingContext->GetPathName() : TEXT("None"); }) .OnObjectChanged_Lambda([Factory](const FAssetData& AssetData) -> void { if (Factory) { Factory->InputMappingContext = Cast<UInputMappingContext>(AssetData.GetAsset()); } }) ] ] + SVerticalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(5,0)) [ SNew(SButton) .Text(LOCTEXT("OK", "OK")) .ToolTipText(LOCTEXT("OkTooltip", "Continues creation using the specified Input Mapping Context")) .OnClicked(this, &FVCamWidgetFactoryUI::OnCreate) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(5,0)) [ SNew(SButton) .Text(LOCTEXT("Skip", "Skip")) .ToolTipText(LOCTEXT("SkipTooltip", "Continues creation without assigning an Input Mapping Context")) .OnClicked_Lambda([Factory, this]() -> FReply { // If we skipped then create the widget but with no IMC set if (Factory) { Factory->InputMappingContext = nullptr; } return OnCreate(); }) ] ] ] ]; if (GEditor) { GEditor->EditorAddModalWindow(PickerWindow.ToSharedRef()); } PickerWindow.Reset(); } private: TSharedPtr<SWindow> PickerWindow; TSharedPtr<FAssetThumbnailPool> AssetThumbnailPool; bool bWasCanceled = true; }
144 Объявляет — const TSharedRef<FVCamWidgetFactoryUI> InputMappingSelector = MakeShared<FVCamWidgetFactoryUI>();
145 Вызывает InputMappingSelector->OpenMappingSelector(this)
147 Возвращает !InputMappingSelector->WasCanceled()
```

<a id="sym-917016"></a>

## UVCamObjectWithInputFactory::ConfigureProperties::FVCamWidgetFactoryUI::OnCreate

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamObjectWithInputFactory.cpp, строка 23 · function

```
FReply UVCamObjectWithInputFactory::ConfigureProperties::FVCamWidgetFactoryUI::OnCreate()
```

AST · строки 23–31

```
25 Если (PickerWindow.IsValid())
27   Вызывает PickerWindow->RequestDestroyWindow()
29 Записывает в bWasCanceled значение false
30 Возвращает FReply::Handled()
```

<a id="sym-917017"></a>

## UVCamObjectWithInputFactory::ConfigureProperties::FVCamWidgetFactoryUI::WasCanceled

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamObjectWithInputFactory.cpp, строка 33 · function

```
bool UVCamObjectWithInputFactory::ConfigureProperties::FVCamWidgetFactoryUI::WasCanceled() const
```

AST · строки 33–36

```
35 Возвращает bWasCanceled
```

<a id="sym-917018"></a>

## UVCamObjectWithInputFactory::ConfigureProperties::FVCamWidgetFactoryUI::OpenMappingSelector

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamObjectWithInputFactory.cpp, строка 38 · function

```
void UVCamObjectWithInputFactory::ConfigureProperties::FVCamWidgetFactoryUI::OpenMappingSelector(UVCamObjectWithInputFactory * Factory)
```

AST · строки 38–136

```
40 Записывает в AssetThumbnailPool значение MakeShared<FAssetThumbnailPool>(1)
41 Записывает в PickerWindow значение SNew(SWindow) .Title(LOCTEXT("PickerTitle", "Select Input Mapping Context")) .ClientSize(FVector2D(450, 150)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(10) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("DialogText", "Your class needs an Input Mapping Context if you want to accept hardware input. You can add or change this selection later in the Class Defaults.")) .AutoWrapText(true) ] + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(0, 0, 20, 0)) [ SNew(STextBlock) .Text(LOCTEXT("InputMappingContext", "Input Mapping Context")) ] + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(SObjectPropertyEntryBox) .DisplayThumbnail(true) .ThumbnailPool(AssetThumbnailPool) .AllowClear(true) .DisplayUseSelected(false) .DisplayBrowse(false) .AllowedClass(UInputMappingContext::StaticClass()) .ObjectPath_Lambda([Factory]() -> FString { return (Factory && Factory->InputMappingContext) ? Factory->InputMappingContext->GetPathName() : TEXT("None"); }) .OnObjectChanged_Lambda([Factory](const FAssetData& AssetData) -> void { if (Factory) { Factory->InputMappingContext = Cast<UInputMappingContext>(AssetData.GetAsset()); } }) ] ] + SVerticalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(5,0)) [ SNew(SButton) .Text(LOCTEXT("OK", "OK")) .ToolTipText(LOCTEXT("OkTooltip", "Continues creation using the specified Input Mapping Context")) .OnClicked(this, &FVCamWidgetFactoryUI::OnCreate) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(5,0)) [ SNew(SButton) .Text(LOCTEXT("Skip", "Skip")) .ToolTipText(LOCTEXT("SkipTooltip", "Continues creation without assigning an Input Mapping Context")) .OnClicked_Lambda([Factory, this]() -> FReply { // If we skipped then create the widget but with no IMC set if (Factory) { Factory->InputMappingContext = nullptr; } return OnCreate(); }) ] ] ] ]
131 Если (GEditor)
133   Вызывает GEditor->EditorAddModalWindow(PickerWindow.ToSharedRef())
135 Вызывает PickerWindow.Reset()
```

<a id="sym-917019"></a>

## UVCamObjectWithInputFactory::ConfigureProperties::FVCamWidgetFactoryUI::OpenMappingSelector::__anona13ebecd0102

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamObjectWithInputFactory.cpp, строка 84 · function

```
FString UVCamObjectWithInputFactory::ConfigureProperties::FVCamWidgetFactoryUI::OpenMappingSelector::__anona13ebecd0102()
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [Factory]
85 Возвращает (Factory && Factory->InputMappingContext) ? Factory->InputMappingContext->GetPathName() : TEXT("None")
```

<a id="sym-917020"></a>

## UVCamObjectWithInputFactory::ConfigureProperties::FVCamWidgetFactoryUI::OpenMappingSelector::__anona13ebecd0202

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamObjectWithInputFactory.cpp, строка 88 · function

```
void UVCamObjectWithInputFactory::ConfigureProperties::FVCamWidgetFactoryUI::OpenMappingSelector::__anona13ebecd0202(const FAssetData& AssetData)
```

Лямбда AST · строки 88–93

```
87 Захват лямбды — [Factory]
89 Если (Factory)
91   Записывает в Factory->InputMappingContext значение Cast<UInputMappingContext>(AssetData.GetAsset())
```

<a id="sym-917021"></a>

## UVCamObjectWithInputFactory::ConfigureProperties::FVCamWidgetFactoryUI::OpenMappingSelector::__anona13ebecd0302

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamObjectWithInputFactory.cpp, строка 119 · function

```
FReply UVCamObjectWithInputFactory::ConfigureProperties::FVCamWidgetFactoryUI::OpenMappingSelector::__anona13ebecd0302()
```

Лямбда AST · строки 119–126

```
118 Захват лямбды — [Factory, this]
121 Если (Factory)
123   Записывает в Factory->InputMappingContext значение nullptr
125 Возвращает OnCreate()
```

<a id="sym-917022"></a>

## UVCamObjectWithInputFactory::GetAssetMenuPathsForCategory

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamObjectWithInputFactory.cpp, строка 150 · function

```
TArray<FAssetCategoryPath> UVCamObjectWithInputFactory::GetAssetMenuPathsForCategory(FName InCategory) const
```

AST · строки 150–158

```
152 Если (SupportedClass == UBlueprint::StaticClass() && ParentClass)
154   Возвращает GetAssetMenuPaths(ParentClass, InCategory)
157 Возвращает Super::GetAssetMenuPathsForCategory(InCategory)
```

<a id="sym-917023"></a>

## UVCamObjectWithInputFactory::ConfigureProperties

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamObjectWithInputFactory.h, строка 25 · prototype

```
bool UVCamObjectWithInputFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0918.md#sym-917015)

Комментарий исходника

```
Begin UFactory Interface
```

<a id="sym-917024"></a>

## UVCamObjectWithInputFactory::GetAssetMenuPathsForCategory

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamObjectWithInputFactory.h, строка 26 · prototype

```
TArray<FAssetCategoryPath> UVCamObjectWithInputFactory::GetAssetMenuPathsForCategory(FName InCategory) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917022)

<a id="sym-917025"></a>

## UVCamStateSwitcherWidgetFactory::UVCamStateSwitcherWidgetFactory

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamStateSwitcherWidgetFactory.cpp, строка 9 · function

```
UVCamStateSwitcherWidgetFactory::UVCamStateSwitcherWidgetFactory()
```

AST · строки 9–12

```
11 Записывает в ParentClass значение UVCamStateSwitcherWidget::StaticClass()
```

<a id="sym-917026"></a>

## UVCamStateSwitcherWidgetFactory::GetDisplayName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamStateSwitcherWidgetFactory.cpp, строка 14 · function

```
FText UVCamStateSwitcherWidgetFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "VCam State Switcher Widget". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает LOCTEXT("DisplayName", "VCam State Switcher Widget")
```

<a id="sym-917027"></a>

## UVCamStateSwitcherWidgetFactory::GetToolTip

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamStateSwitcherWidgetFactory.cpp, строка 19 · function

```
FText UVCamStateSwitcherWidgetFactory::GetToolTip() const
```

AST · строки 19–22

```
21 Возвращает LOCTEXT("Tooltip", "Extends VCamWidget with a states.\n\nYou can switch between states using SetCurrentState.\nFor each state you can specify a set of VCam subwidgets (widgets you've added to the state switcher) and connections points those widgets should bind to in the given state.")
```

<a id="sym-917028"></a>

## UVCamStateSwitcherWidgetFactory::UVCamStateSwitcherWidgetFactory

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamStateSwitcherWidgetFactory.h, строка 14 · prototype

```
UVCamStateSwitcherWidgetFactory::UVCamStateSwitcherWidgetFactory()
```

[Разбор связанной реализации](symbols-0918.md#sym-917025)

<a id="sym-917029"></a>

## UVCamStateSwitcherWidgetFactory::GetDisplayName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamStateSwitcherWidgetFactory.h, строка 17 · prototype

```
FText UVCamStateSwitcherWidgetFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917026)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-917030"></a>

## UVCamStateSwitcherWidgetFactory::GetToolTip

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamStateSwitcherWidgetFactory.h, строка 18 · prototype

```
FText UVCamStateSwitcherWidgetFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917027)

<a id="sym-917031"></a>

## UVCamWidgetFactory::UVCamWidgetFactory

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamWidgetFactory.cpp, строка 14 · function

```
UVCamWidgetFactory::UVCamWidgetFactory()
```

AST · строки 14–21

```
16 Записывает в SupportedClass значение UBlueprint::StaticClass()
17 Записывает в ParentClass значение UVCamWidget::StaticClass()
19 Записывает в bCreateNew значение true
20 Записывает в bEditAfterNew значение true
```

<a id="sym-917032"></a>

## UVCamWidgetFactory::GetDisplayName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamWidgetFactory.cpp, строка 23 · function

```
FText UVCamWidgetFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "VCam Widget". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("DisplayName", "VCam Widget")
```

<a id="sym-917033"></a>

## UVCamWidgetFactory::GetToolTip

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamWidgetFactory.cpp, строка 28 · function

```
FText UVCamWidgetFactory::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "Tooltip", "A wrapper widget class that contains a set of VCam Connections\n\nIf you add a widget deriving from VCam Widget to an Overlay Widget for a VCam Output Provider then when the Overlay is created by the Provider it will also call InitializeConnections with the owning VCam Component.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("Tooltip", "A wrapper widget class that contains a set of VCam Connections\n\nIf you add a widget deriving from VCam Widget to an Overlay Widget for a VCam Output Provider then when the Overlay is created by the Provider it will also call InitializeConnections with the owning VCam Component.")
```

<a id="sym-917034"></a>

## UVCamWidgetFactory::FactoryCreateNew

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamWidgetFactory.cpp, строка 33 · function

```
UObject * UVCamWidgetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 33–50

```
35 Объявляет — UBlueprint* WidgetBlueprint = nullptr;
36 Если (ensure(SupportedClass == Class))
38   Вызывает ensure(0 != (RF_Public & Flags))
39   Записывает в WidgetBlueprint значение FKismetEditorUtilities::CreateBlueprint(ParentClass, InParent, Name, BPTYPE_Normal, UWidgetBlueprint::StaticClass(), UWidgetBlueprintGeneratedClass::StaticClass(), NAME_None)
40   Если (TSubclassOf<UObject> GeneratedClass = WidgetBlueprint->GeneratedClass)
42     Если (UVCamWidget* DefaultSubject = GeneratedClass->GetDefaultObject<UVCamWidget>())
44       Записывает в DefaultSubject->InputMappingContext значение InputMappingContext
47   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(WidgetBlueprint)
49 Возвращает WidgetBlueprint
```

<a id="sym-917035"></a>

## UVCamWidgetFactory::GetMenuCategories

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamWidgetFactory.cpp, строка 52 · function

```
uint32 UVCamWidgetFactory::GetMenuCategories() const
```

AST · строки 52–55

```
54 Возвращает UE::VCamCoreEditor::IVCamCoreEditorModule::Get().GetAdvancedAssetCategoryForVCam()
```

<a id="sym-917036"></a>

## UVCamWidgetFactory::UVCamWidgetFactory

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamWidgetFactory.h, строка 14 · prototype

```
UVCamWidgetFactory::UVCamWidgetFactory()
```

[Разбор связанной реализации](symbols-0918.md#sym-917031)

<a id="sym-917037"></a>

## UVCamWidgetFactory::GetDisplayName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamWidgetFactory.h, строка 17 · prototype

```
FText UVCamWidgetFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917032)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-917038"></a>

## UVCamWidgetFactory::GetToolTip

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamWidgetFactory.h, строка 18 · prototype

```
FText UVCamWidgetFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917033)

<a id="sym-917039"></a>

## UVCamWidgetFactory::FactoryCreateNew

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamWidgetFactory.h, строка 19 · prototype

```
UObject * UVCamWidgetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0918.md#sym-917034)

<a id="sym-917040"></a>

## UVCamWidgetFactory::GetMenuCategories

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/VCamWidgetFactory.h, строка 20 · prototype

```
uint32 UVCamWidgetFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917035)

<a id="sym-917041"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/LogVCamEditor.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogVCamEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-917042"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/LogVCamEditor.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVCamEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-917043"></a>

## UE::VCamCoreEditor::StateSwitcher::CustomizeCurrentState

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Util/SharedPropertyCustomizationUtils.cpp, строка 18 · function

```
void UE::VCamCoreEditor::StateSwitcher::CustomizeCurrentState(UVCamStateSwitcherWidget & StateSwitcher,IDetailPropertyRow & DetailPropertyRow,TSharedRef<IPropertyHandle> CurrentStatePropertyHandle,const FSlateFontInfo & RegularFont)
```

AST · строки 18–79

```
20 Объявляет — TWeakObjectPtr<UVCamStateSwitcherWidget> WeakStateSwitcher = &StateSwitcher;
21 Операция — DetailPropertyRow .CustomWidget() .NameContent() [ CurrentStatePropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) // I don't expect this to ever show since UVCamStateSwitcherWidget SHOULD handle incorrect states +SHorizontalBox::Slot() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .DesiredSizeOverride(FVector2D{ 24.f, 24.f }) .Image(FAppStyle::Get().GetBrush("Icons.WarningWithColor")) .ToolTipText(LOCTEXT("StateNotFound", "This state was not found on the target widget. Was it removed?")) .Visibility_Lambda([WeakStateSwitcher]() { if (WeakStateSwitcher.IsValid()) { return WeakStateSwitcher->GetStates().Contains(WeakStateSwitcher->GetCurrentState()) ? EVisibility::Collapsed : EVisibility::Visible; } return EVisibility::Collapsed; }) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SStringSelectionComboBox) .ToolTipText(CurrentStatePropertyHandle->GetToolTipText()) .SelectedItem_Lambda([CurrentStatePropertyHandle]() { FName Name; CurrentStatePropertyHandle->GetValue(Name); return Name.ToString(); }) .ItemList_Lambda([WeakStateSwitcher]() -> TArray<FString> { if (WeakStateSwitcher.IsValid()) { TArray<FString> States; Algo::Transform(WeakStateSwitcher->GetStates(), States, [](const FName& Name){ return Name.ToString(); }); return States; } return {}; }) .OnItemSelected_Lambda([CurrentStatePropertyHandle](const FString& SelectedItem) { CurrentStatePropertyHandle->SetValue(FName(*SelectedItem)); }) .Font(RegularFont) ] ]
```

<a id="sym-917044"></a>

## UE::VCamCoreEditor::StateSwitcher::CustomizeCurrentState::__anon3247780f0102

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Util/SharedPropertyCustomizationUtils.cpp, строка 40 · function

```
UE::VCamCoreEditor::StateSwitcher::CustomizeCurrentState::__anon3247780f0102()
```

Лямбда AST · строки 40–48

```
39 Захват лямбды — [WeakStateSwitcher]
41 Если (WeakStateSwitcher.IsValid())
43   Возвращает WeakStateSwitcher->GetStates().Contains(WeakStateSwitcher->GetCurrentState()) ? EVisibility::Collapsed : EVisibility::Visible
47 Возвращает EVisibility::Collapsed
```

<a id="sym-917045"></a>

## UE::VCamCoreEditor::StateSwitcher::CustomizeCurrentState::__anon3247780f0202

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Util/SharedPropertyCustomizationUtils.cpp, строка 57 · function

```
UE::VCamCoreEditor::StateSwitcher::CustomizeCurrentState::__anon3247780f0202()
```

Лямбда AST · строки 57–61

```
56 Захват лямбды — [CurrentStatePropertyHandle]
58 Объявляет — FName Name;
59 Вызывает CurrentStatePropertyHandle->GetValue(Name)
60 Возвращает Name.ToString()
```

<a id="sym-917046"></a>

## UE::VCamCoreEditor::StateSwitcher::CustomizeCurrentState::__anon3247780f0302

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Util/SharedPropertyCustomizationUtils.cpp, строка 63 · function

```
TArray<FString> UE::VCamCoreEditor::StateSwitcher::CustomizeCurrentState::__anon3247780f0302()
```

Лямбда AST · строки 63–71

```
62 Захват лямбды — [WeakStateSwitcher]
64 Если (WeakStateSwitcher.IsValid())
66   Объявляет — TArray<FString> States;
67   Вызывает Algo::Transform(WeakStateSwitcher->GetStates(), States, [](const FName& Name){ return Name.ToString(); })
68   Возвращает States
70 Возвращает {}
```

<a id="sym-917047"></a>

## UE::VCamCoreEditor::StateSwitcher::CustomizeCurrentState::__anon3247780f0302::__anon3247780f0402

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Util/SharedPropertyCustomizationUtils.cpp, строка 67 · function

```
UE::VCamCoreEditor::StateSwitcher::CustomizeCurrentState::__anon3247780f0302::__anon3247780f0402(const FName& Name)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — []
67 Возвращает Name.ToString()
```

<a id="sym-917048"></a>

## UE::VCamCoreEditor::StateSwitcher::CustomizeCurrentState::__anon3247780f0502

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Util/SharedPropertyCustomizationUtils.cpp, строка 73 · function

```
UE::VCamCoreEditor::StateSwitcher::CustomizeCurrentState::__anon3247780f0502(const FString& SelectedItem)
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — [CurrentStatePropertyHandle]
74 Вызывает CurrentStatePropertyHandle->SetValue(FName(*SelectedItem))
```

<a id="sym-917049"></a>

## UE::VCamCoreEditor::StateSwitcher::CustomizeCurrentState

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Util/SharedPropertyCustomizationUtils.h, строка 15 · prototype

```
void UE::VCamCoreEditor::StateSwitcher::CustomizeCurrentState(UVCamStateSwitcherWidget & StateSwitcher,IDetailPropertyRow & DetailPropertyRow,TSharedRef<IPropertyHandle> CurrentStatePropertyHandle,const FSlateFontInfo & RegularFont)
```

[Разбор связанной реализации](symbols-0918.md#sym-917043)

Комментарий исходника

```
Shared logic for customizing UVCamStateSwitcherWidget::CurrentState to display a drop-down widget.
```

<a id="sym-917050"></a>

## UE::VCamCoreEditor::FVCamCoreEditorModule::CreateConnectionRemapCustomization

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.cpp, строка 48 · function

```
TSharedPtr<IConnectionRemapCustomization> UE::VCamCoreEditor::FVCamCoreEditorModule::CreateConnectionRemapCustomization(TSubclassOf<UVCamWidget> Class) const
```

AST · строки 48–59

```
50 Цикл — for (UClass* const CurrentClass = Class; CurrentClass != UUserWidget::StaticClass(); Class = Class->GetSuperClass())
52   Объявляет — const FGetConnectionRemappingCustomization* FactoryDelegate = ConnectionRemappingCustomizationFactories.Find(Class);
53   Если (FactoryDelegate)
55     Возвращает FactoryDelegate->Execute()
58 Возвращает nullptr
```

<a id="sym-917051"></a>

## UE::VCamCoreEditor::FVCamCoreEditorModule::StartupModule

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.cpp, строка 61 · function

```
void UE::VCamCoreEditor::FVCamCoreEditorModule::StartupModule()
```

AST · строки 61–75

```
63 Вызывает RegisterAutoGeneratedDefaultEvents()
64 Вызывает RegisterCustomizations()
65 Вызывает RegisterDefaultConnectionRemappingCustomizations()
67 Записывает в CompilationExtensionManager значение MakeShared<FCompilationExtensionManager>()
68 Вызывает CompilationExtensionManager->Init()
71 Объявляет — IKismetCompilerInterface& KismetCompilerModule = FModuleManager::LoadModuleChecked<IKismetCompilerInterface>("KismetCompiler");
72 Вызывает KismetCompilerModule.OverrideBPTypeForClass(UEditorOnlyVCamModifier::StaticClass(), UEditorOnlyVCamModifierBlueprint::StaticClass())
74 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FVCamCoreEditorModule::RegisterMultiUserFilters)
```

<a id="sym-917052"></a>

## UE::VCamCoreEditor::FVCamCoreEditorModule::ShutdownModule

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.cpp, строка 77 · function

```
void UE::VCamCoreEditor::FVCamCoreEditorModule::ShutdownModule()
```

AST · строки 77–86

```
79 Вызывает CompilationExtensionManager.Reset()
81 Вызывает FKismetEditorUtilities::UnregisterAutoBlueprintNodeCreation(this)
82 Если (UObjectInitialized() && !IsEngineExitRequested())
84   Вызывает UnregisterCustomizations()
```

<a id="sym-917053"></a>

## UE::VCamCoreEditor::FVCamCoreEditorModule::RegisterConnectionRemapCustomization

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.cpp, строка 88 · function

```
void UE::VCamCoreEditor::FVCamCoreEditorModule::RegisterConnectionRemapCustomization(TSubclassOf<UVCamWidget> Class,FGetConnectionRemappingCustomization GetterDelegate)
```

AST · строки 88–114

```
90 Если (!Class)
92   Завершает вызов без значения
95 Если (Class->GetClass()->IsChildOf(UBlueprintGeneratedClass::StaticClass()))
97   Вызывает UE_LOGF(LogVCamEditor, Error, "RegisterConnectionTargetRemappingCustomizer is designed for native C++ base classes." "Blueprints are untested and will likely break due to recompilation and reinstancing." "'%ls' is will not be registered!", *Class->GetName() )
104   Завершает вызов без значения
107 Если (ConnectionRemappingCustomizationFactories.Contains(Class))
109   Вызывает UE_LOGF(LogVCamEditor, Error, "Class '%ls' is already registered!", *Class->GetName())
110   Завершает вызов без значения
113 Вызывает ConnectionRemappingCustomizationFactories.Add(Class, MoveTemp(GetterDelegate))
```

<a id="sym-917054"></a>

## UE::VCamCoreEditor::FVCamCoreEditorModule::UnregisterConnectionRemapCustomization

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.cpp, строка 116 · function

```
void UE::VCamCoreEditor::FVCamCoreEditorModule::UnregisterConnectionRemapCustomization(TSubclassOf<UVCamWidget> Class)
```

AST · строки 116–128

```
118 Объявляет — const bool bIsInvalidClass = Class == UVCamWidget::StaticClass() || Class == UVCamStateSwitcherWidget::StaticClass();
120 Если (bIsInvalidClass)
122   Вызывает UE_LOGF(LogVCamEditor, Error, "Class '%ls' cannot be unregistered!", Class ? *Class->GetName() : TEXT("null"))
123   Завершает вызов без значения
127 Вызывает ConnectionRemappingCustomizationFactories.Remove(Class)
```

<a id="sym-917055"></a>

## UE::VCamCoreEditor::FVCamCoreEditorModule::GetAdvancedAssetCategoryForVCam

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.cpp, строка 130 · function

```
uint32 UE::VCamCoreEditor::FVCamCoreEditorModule::GetAdvancedAssetCategoryForVCam() const
```

AST · строки 130–134

```
132 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
133 Возвращает AssetTools.RegisterAdvancedAssetCategory("VirtualProduction", LOCTEXT("VirtualProductionCategory", "Virtual Production"))
```

<a id="sym-917056"></a>

## UE::VCamCoreEditor::FVCamCoreEditorModule::RegisterAutoGeneratedDefaultEvents

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.cpp, строка 136 · function

```
void UE::VCamCoreEditor::FVCamCoreEditorModule::RegisterAutoGeneratedDefaultEvents()
```

AST · строки 136–141

```
138 Вызывает FKismetEditorUtilities::RegisterAutoGeneratedDefaultEvent(this, UVCamBlueprintModifier::StaticClass(), "OnInitialize")
139 Вызывает FKismetEditorUtilities::RegisterAutoGeneratedDefaultEvent(this, UVCamBlueprintModifier::StaticClass(), "OnDeinitialize")
140 Вызывает FKismetEditorUtilities::RegisterAutoGeneratedDefaultEvent(this, UVCamBlueprintModifier::StaticClass(), "OnApply")
```

<a id="sym-917057"></a>

## UE::VCamCoreEditor::FVCamCoreEditorModule::RegisterCustomizations

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.cpp, строка 143 · function

```
void UE::VCamCoreEditor::FVCamCoreEditorModule::RegisterCustomizations()
```

AST · строки 143–199

```
145 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
147 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( FVCamInputProfile::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FVCamInputProfileCustomization::MakeInstance) )
151 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( FVCamConnectionTargetSettings::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([]() { using namespace ConnectionTargetContextFinding; TArray<TSharedRef<IContextFinderForConnectionTargetSettings>> ContextFinders { MakeShared<FInsideVCamConnectionContextFinder>(), MakeShared<FStateSwitcherContextFinder>() }; return FConnectionTargetSettingsTypeCustomization::MakeInstance( MakeShared<FListOfContextFinders>(MoveTemp(ContextFinders)) ); }) )
166 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( FWidgetConnectionConfig::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FWidgetConnectionConfigTypeCustomization::MakeInstance) )
170 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( FVCamViewportLocker::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FVCamViewportLockerTypeCustomization::MakeInstance) )
174 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( FChildWidgetReference::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FChildWidgetReferenceCustomization::MakeInstance) )
178 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( FVCamChildWidgetReference::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FVCamChildWidgetReferenceCustomization::MakeInstance) )
182 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( FVCamInputDeviceID::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FVCamInputDeviceIDTypeCustomization::MakeInstance) )
187 Вызывает PropertyModule.RegisterCustomClassLayout( UVCamOutputProviderBase::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FOutputProviderLayoutCustomization::MakeInstance) )
191 Вызывает PropertyModule.RegisterCustomClassLayout( AVCamBaseActor::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FVCamBaseActorCustomization::MakeInstance) )
195 Вызывает PropertyModule.RegisterCustomClassLayout( UVCamStateSwitcherWidget::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FVCamStateSwitcherWidgetCustomization::MakeInstance) )
```

<a id="sym-917058"></a>

## UE::VCamCoreEditor::FVCamCoreEditorModule::RegisterCustomizations::__anon668bc1390102

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.cpp, строка 154 · function

```
UE::VCamCoreEditor::FVCamCoreEditorModule::RegisterCustomizations::__anon668bc1390102()
```

Лямбда AST · строки 154–164

```
153 Захват лямбды — []
155 Объявляет — using namespace ConnectionTargetContextFinding;
156 Объявляет — TArray<TSharedRef<IContextFinderForConnectionTargetSettings>> ContextFinders { MakeShared<FInsideVCamConnectionContextFinder>(), MakeShared<FStateSwitcherContextFinder>() };
161 Возвращает FConnectionTargetSettingsTypeCustomization::MakeInstance( MakeShared<FListOfContextFinders>(MoveTemp(ContextFinders)) )
```

<a id="sym-917059"></a>

## UE::VCamCoreEditor::FVCamCoreEditorModule::RegisterDefaultConnectionRemappingCustomizations

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.cpp, строка 201 · function

```
void UE::VCamCoreEditor::FVCamCoreEditorModule::RegisterDefaultConnectionRemappingCustomizations()
```

AST · строки 201–211

```
203 Вызывает RegisterConnectionRemapCustomization( UVCamWidget::StaticClass(), FGetConnectionRemappingCustomization::CreateStatic(&FConnectionRemapCustomization_VCamWidget::Make) )
207 Вызывает RegisterConnectionRemapCustomization( UVCamStateSwitcherWidget::StaticClass(), FGetConnectionRemappingCustomization::CreateStatic(&FConnectionRemapCustomization_StateSwitcher::Make) )
```

<a id="sym-917060"></a>

## UE::VCamCoreEditor::FVCamCoreEditorModule::UnregisterCustomizations

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.cpp, строка 213 · function

```
void UE::VCamCoreEditor::FVCamCoreEditorModule::UnregisterCustomizations()
```

AST · строки 213–230

```
215 Если (FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
217   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FVCamInputProfile::StaticStruct()->GetFName())
218   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FVCamConnectionTargetSettings::StaticStruct()->GetFName())
219   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FWidgetConnectionConfig::StaticStruct()->GetFName())
220   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(UVCamOutputProviderBase::StaticClass()->GetFName())
221   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FVCamViewportLocker::StaticStruct()->GetFName())
222   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FChildWidgetReference::StaticStruct()->GetFName())
223   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FVCamChildWidgetReference::StaticStruct()->GetFName())
224   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FVCamInputDeviceID::StaticStruct()->GetFName())
226   Вызывает PropertyModule->UnregisterCustomClassLayout(UVCamOutputProviderBase::StaticClass()->GetFName())
227   Вызывает PropertyModule->UnregisterCustomClassLayout(AVCamBaseActor::StaticClass()->GetFName())
228   Вызывает PropertyModule->UnregisterCustomClassLayout(UVCamStateSwitcherWidget::StaticClass()->GetFName())
```

<a id="sym-917061"></a>

## UE::VCamCoreEditor::FVCamCoreEditorModule::RegisterMultiUserFilters

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.cpp, строка 232 · function

```
void UE::VCamCoreEditor::FVCamCoreEditorModule::RegisterMultiUserFilters()
```

AST · строки 232–243

```
235 Если (const TSharedPtr<IConcertSyncClient> Client = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")))
237   Объявляет — IConcertClientTransactionBridge* TransactionBridge = Client->GetTransactionBridge();
238   Вызывает TransactionBridge->RegisterTransactionFilter( TEXT("VCam"), FOnFilterTransactionDelegate::CreateRaw(this, &FVCamCoreEditorModule::ShouldObjectBeTransacted) )
```

<a id="sym-917062"></a>

## UE::VCamCoreEditor::FVCamCoreEditorModule::ShouldObjectBeTransacted

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.cpp, строка 245 · function

```
ETransactionFilterResult UE::VCamCoreEditor::FVCamCoreEditorModule::ShouldObjectBeTransacted(const FConcertTransactionFilterArgs & FilterArgs) const
```

AST · строки 245–250

```
248 Объявляет — const bool bIsInVCam = FilterArgs.ObjectToFilter && FilterArgs.ObjectToFilter->IsInA(UVCamComponent::StaticClass());
249 Возвращает bIsInVCam ? ETransactionFilterResult::IncludeObject : ETransactionFilterResult::UseDefault
```

<a id="sym-917063"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.cpp, строка 253 · prototype

```
IMPLEMENT_MODULE(UE::VCamCoreEditor::FVCamCoreEditorModule,VCamCoreEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-917064"></a>

## UE::VCamCoreEditor::FVCamCoreEditorModule::Get

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.h, строка 23 · function

```
FVCamCoreEditorModule & UE::VCamCoreEditor::FVCamCoreEditorModule::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::Get().GetModuleChecked<FVCamCoreEditorModule>("VCamCoreEditor")
```

<a id="sym-917065"></a>

## UE::VCamCoreEditor::FVCamCoreEditorModule::CreateConnectionRemapCustomization

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.h, строка 28 · prototype

```
TSharedPtr<IConnectionRemapCustomization> UE::VCamCoreEditor::FVCamCoreEditorModule::CreateConnectionRemapCustomization(TSubclassOf<UVCamWidget> Class) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917050)

<a id="sym-917066"></a>

## UE::VCamCoreEditor::FVCamCoreEditorModule::StartupModule

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.h, строка 31 · prototype

```
void UE::VCamCoreEditor::FVCamCoreEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0918.md#sym-917051)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-917067"></a>

## UE::VCamCoreEditor::FVCamCoreEditorModule::ShutdownModule

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.h, строка 32 · prototype

```
void UE::VCamCoreEditor::FVCamCoreEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0918.md#sym-917052)

<a id="sym-917068"></a>

## UE::VCamCoreEditor::FVCamCoreEditorModule::RegisterConnectionRemapCustomization

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.h, строка 36 · prototype

```
void UE::VCamCoreEditor::FVCamCoreEditorModule::RegisterConnectionRemapCustomization(TSubclassOf<UVCamWidget> Class,FGetConnectionRemappingCustomization GetterDelegate)
```

[Разбор связанной реализации](symbols-0918.md#sym-917053)

Комментарий исходника

```
~ Begin IVCamCoreEditorModule Interface
```

<a id="sym-917069"></a>

## UE::VCamCoreEditor::FVCamCoreEditorModule::UnregisterConnectionRemapCustomization

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.h, строка 37 · prototype

```
void UE::VCamCoreEditor::FVCamCoreEditorModule::UnregisterConnectionRemapCustomization(TSubclassOf<UVCamWidget> Class)
```

[Разбор связанной реализации](symbols-0918.md#sym-917054)

<a id="sym-917070"></a>

## UE::VCamCoreEditor::FVCamCoreEditorModule::GetAdvancedAssetCategoryForVCam

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.h, строка 38 · prototype

```
uint32 UE::VCamCoreEditor::FVCamCoreEditorModule::GetAdvancedAssetCategoryForVCam() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917055)

<a id="sym-917071"></a>

## UE::VCamCoreEditor::FVCamCoreEditorModule::RegisterAutoGeneratedDefaultEvents

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.h, строка 48 · prototype

```
void UE::VCamCoreEditor::FVCamCoreEditorModule::RegisterAutoGeneratedDefaultEvents()
```

[Разбор связанной реализации](symbols-0918.md#sym-917056)

<a id="sym-917072"></a>

## UE::VCamCoreEditor::FVCamCoreEditorModule::RegisterCustomizations

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.h, строка 49 · prototype

```
void UE::VCamCoreEditor::FVCamCoreEditorModule::RegisterCustomizations()
```

[Разбор связанной реализации](symbols-0918.md#sym-917057)

<a id="sym-917073"></a>

## UE::VCamCoreEditor::FVCamCoreEditorModule::RegisterDefaultConnectionRemappingCustomizations

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.h, строка 50 · prototype

```
void UE::VCamCoreEditor::FVCamCoreEditorModule::RegisterDefaultConnectionRemappingCustomizations()
```

[Разбор связанной реализации](symbols-0918.md#sym-917059)

<a id="sym-917074"></a>

## UE::VCamCoreEditor::FVCamCoreEditorModule::UnregisterCustomizations

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.h, строка 52 · prototype

```
void UE::VCamCoreEditor::FVCamCoreEditorModule::UnregisterCustomizations()
```

[Разбор связанной реализации](symbols-0918.md#sym-917060)

<a id="sym-917075"></a>

## UE::VCamCoreEditor::FVCamCoreEditorModule::RegisterMultiUserFilters

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.h, строка 54 · prototype

```
void UE::VCamCoreEditor::FVCamCoreEditorModule::RegisterMultiUserFilters()
```

[Разбор связанной реализации](symbols-0918.md#sym-917061)

<a id="sym-917076"></a>

## UE::VCamCoreEditor::FVCamCoreEditorModule::ShouldObjectBeTransacted

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamCoreEditorModule.h, строка 55 · prototype

```
ETransactionFilterResult UE::VCamCoreEditor::FVCamCoreEditorModule::ShouldObjectBeTransacted(const FConcertTransactionFilterArgs & FilterArgs) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917062)

<a id="sym-917077"></a>

## UVCamEditorLibrary::GetAllVCamComponentsInLevel

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/VCamEditorLibrary.cpp, строка 7 · function

```
void UVCamEditorLibrary::GetAllVCamComponentsInLevel(TArray<UVCamComponent * > & VCamComponents)
```

AST · строки 7–32

```
9 Вызывает VCamComponents.Empty()
12 Если (!IsInGameThread() || !GIsEditor || GEditor->PlayWorld || GIsPlayInEditorWorld)
14   Завершает вызов без значения
18 Объявляет — const EObjectFlags ExcludeFlags = RF_ClassDefaultObject;
19 Цикл — for (TObjectIterator<UVCamComponent> It(ExcludeFlags, true, EInternalObjectFlags::Garbage); It; ++It)
21   Объявляет — UVCamComponent* VCamComponent = *It;
22   Если (IsValid(VCamComponent))
25     Объявляет — UWorld* World = VCamComponent->GetWorld();
26     Если (World && World->WorldType == EWorldType::Editor)
28       Вызывает VCamComponents.Add(VCamComponent)
```

<a id="sym-917078"></a>

## UE::VCamCoreEditor::IConnectionRemapCustomization::CanGenerateGroup

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Public/Customization/IConnectionRemapCustomization.h, строка 51 · prototype

```
bool UE::VCamCoreEditor::IConnectionRemapCustomization::CanGenerateGroup(const FShouldGenerateArgs & Args) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917079"></a>

## UE::VCamCoreEditor::IConnectionRemapCustomization::Customize

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Public/Customization/IConnectionRemapCustomization.h, строка 54 · prototype

```
void UE::VCamCoreEditor::IConnectionRemapCustomization::Customize(const FConnectionRemapCustomizationArgs & Args)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917080"></a>

## UE::VCamCoreEditor::IConnectionRemapCustomization::~IConnectionRemapCustomization

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Public/Customization/IConnectionRemapCustomization.h, строка 56 · prototype

```
UE::VCamCoreEditor::IConnectionRemapCustomization::~IConnectionRemapCustomization()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-917081"></a>

## UE::VCamCoreEditor::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Public/Customization/IConnectionRemapUtils.h, строка 14 · prototype

```
UE::VCamCoreEditor::DECLARE_DELEGATE_OneParam(FOnTargetSettingsChanged,const FVCamConnectionTargetSettings & NewSettings)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTargetSettingsChanged,const FVCamConnectionTargetSettings & NewSettings). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-917082"></a>

## UE::VCamCoreEditor::FAddConnectionArgs::FAddConnectionArgs

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Public/Customization/IConnectionRemapUtils.h, строка 31 · function

```
UE::VCamCoreEditor::FAddConnectionArgs::FAddConnectionArgs(IDetailGroup & DetailGroup,FName ConnectionName,const FVCamConnection & ConnectionData,FOnTargetSettingsChanged OnTargetSettingsChangedDelegate,FSlateFontInfo Font)
```

AST · строки 31–37

```
32 Инициализирует — : DetailGroup(DetailGroup) , ConnectionName(ConnectionName) , ConnectionData(ConnectionData) , OnTargetSettingsChangedDelegate(MoveTemp(OnTargetSettingsChangedDelegate)) , Font(MoveTemp(Font))
37 Пустое тело функции.
```

<a id="sym-917083"></a>

## UE::VCamCoreEditor::IConnectionRemapUtils::AddConnection

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Public/Customization/IConnectionRemapUtils.h, строка 46 · prototype

```
void UE::VCamCoreEditor::IConnectionRemapUtils::AddConnection(FAddConnectionArgs Params)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917084"></a>

## UE::VCamCoreEditor::IConnectionRemapUtils::GetRegularFont

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Public/Customization/IConnectionRemapUtils.h, строка 49 · prototype

```
FSlateFontInfo UE::VCamCoreEditor::IConnectionRemapUtils::GetRegularFont() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917085"></a>

## UE::VCamCoreEditor::IConnectionRemapUtils::ForceRefreshProperties

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Public/Customization/IConnectionRemapUtils.h, строка 55 · prototype

```
void UE::VCamCoreEditor::IConnectionRemapUtils::ForceRefreshProperties() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917086"></a>

## UE::VCamCoreEditor::IConnectionRemapUtils::~IConnectionRemapUtils

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Public/Customization/IConnectionRemapUtils.h, строка 57 · prototype

```
UE::VCamCoreEditor::IConnectionRemapUtils::~IConnectionRemapUtils()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-917087"></a>

## UEditorOnlyVCamModifier::IsEditorOnly

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Public/EditorOnlyVCamModifier.h, строка 18 · function

```
bool UEditorOnlyVCamModifier::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–18

```
18 Возвращает true
```

<a id="sym-917088"></a>

## UE::VCamCoreEditor::IVCamCoreEditorModule::Get

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Public/IVCamCoreEditorModule.h, строка 22 · function

```
IVCamCoreEditorModule & UE::VCamCoreEditor::IVCamCoreEditorModule::Get()
```

Границы Ctags · строки 22–25

```
24 Возвращает FModuleManager::Get().GetModuleChecked<IVCamCoreEditorModule>("VCamCoreEditor")
```

<a id="sym-917089"></a>

## UE::VCamCoreEditor::IVCamCoreEditorModule::RegisterConnectionRemapCustomization

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Public/IVCamCoreEditorModule.h, строка 35 · prototype

```
void UE::VCamCoreEditor::IVCamCoreEditorModule::RegisterConnectionRemapCustomization(TSubclassOf<UVCamWidget> Class,FGetConnectionRemappingCustomization GetterDelegate)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917090"></a>

## UE::VCamCoreEditor::IVCamCoreEditorModule::UnregisterConnectionRemapCustomization

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Public/IVCamCoreEditorModule.h, строка 36 · prototype

```
void UE::VCamCoreEditor::IVCamCoreEditorModule::UnregisterConnectionRemapCustomization(TSubclassOf<UVCamWidget> Class)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917091"></a>

## UE::VCamCoreEditor::IVCamCoreEditorModule::GetAdvancedAssetCategoryForVCam

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Public/IVCamCoreEditorModule.h, строка 39 · prototype

```
uint32 UE::VCamCoreEditor::IVCamCoreEditorModule::GetAdvancedAssetCategoryForVCam() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917092"></a>

## UE::VCamCoreEditor::IVCamCoreEditorModule::~IVCamCoreEditorModule

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Public/IVCamCoreEditorModule.h, строка 41 · prototype

```
UE::VCamCoreEditor::IVCamCoreEditorModule::~IVCamCoreEditorModule()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-917093"></a>

## UVCamEditorLibrary::GetAllVCamComponentsInLevel

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Public/VCamEditorLibrary.h, строка 22 · prototype

```
void UVCamEditorLibrary::GetAllVCamComponentsInLevel(TArray<UVCamComponent * > & VCamComponents)
```

[Разбор связанной реализации](symbols-0918.md#sym-917077)

Комментарий исходника

```
Find all loaded VCam Components own by an actor in the world editor. Exclude actor that are pending kill, in PIE, PreviewEditor, ...
@param VCamComponents Output List of found VCamComponents
```

<a id="sym-917094"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScouting/Private/Module.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogVirtualScouting)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-917095"></a>

## FVirtualScoutingModule::StartupModule

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScouting/Private/Module.cpp, строка 13 · function

```
void FVirtualScoutingModule::StartupModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-917096"></a>

## FVirtualScoutingModule::ShutdownModule

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScouting/Private/Module.cpp, строка 18 · function

```
void FVirtualScoutingModule::ShutdownModule()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-917097"></a>

## FVirtualScoutingModule::StartupModule

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScouting/Private/Module.h, строка 11 · prototype

```
void FVirtualScoutingModule::StartupModule()
```

[Разбор связанной реализации](symbols-0918.md#sym-917095)

<a id="sym-917098"></a>

## FVirtualScoutingModule::ShutdownModule

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScouting/Private/Module.h, строка 12 · prototype

```
void FVirtualScoutingModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0918.md#sym-917096)

<a id="sym-917099"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScouting/Private/VirtualScoutingLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVirtualScouting,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-917100"></a>

## UVirtualScoutingSettings::GetCategoryName

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScouting/Private/VirtualScoutingSettings.cpp, строка 12 · function

```
FName UVirtualScoutingSettings::GetCategoryName() const
```

AST · строки 12–15

```
14 Возвращает UE::VirtualScouting::Private::PluginsCategoryName
```

<a id="sym-917101"></a>

## UVirtualScoutingSettings::GetVirtualScoutingSettings

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScouting/Private/VirtualScoutingSettings.cpp, строка 17 · function

```
UVirtualScoutingSettings * UVirtualScoutingSettings::GetVirtualScoutingSettings()
```

AST · строки 17–20

```
19 Возвращает GetMutableDefault<UVirtualScoutingSettings>()
```

<a id="sym-917102"></a>

## UVirtualScoutingEditorSettings::GetCategoryName

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScouting/Private/VirtualScoutingSettings.cpp, строка 22 · function

```
FName UVirtualScoutingEditorSettings::GetCategoryName() const
```

AST · строки 22–25

```
24 Возвращает UE::VirtualScouting::Private::PluginsCategoryName
```

<a id="sym-917103"></a>

## UVirtualScoutingEditorSettings::GetVirtualScoutingEditorSettings

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScouting/Private/VirtualScoutingSettings.cpp, строка 27 · function

```
UVirtualScoutingEditorSettings * UVirtualScoutingEditorSettings::GetVirtualScoutingEditorSettings()
```

AST · строки 27–30

```
29 Возвращает GetMutableDefault<UVirtualScoutingEditorSettings>()
```

<a id="sym-917104"></a>

## UVirtualScoutingSettings::GetCategoryName

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScouting/Public/VirtualScoutingSettings.h, строка 19 · prototype

```
FName UVirtualScoutingSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917100)

Комментарий исходника

```
~ Begin UDeveloperSettings interface
```

<a id="sym-917105"></a>

## UVirtualScoutingSettings::GetVirtualScoutingSettings

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScouting/Public/VirtualScoutingSettings.h, строка 23 · prototype

```
UVirtualScoutingSettings * UVirtualScoutingSettings::GetVirtualScoutingSettings()
```

[Разбор связанной реализации](symbols-0918.md#sym-917101)

<a id="sym-917106"></a>

## UVirtualScoutingEditorSettings::GetCategoryName

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScouting/Public/VirtualScoutingSettings.h, строка 60 · prototype

```
FName UVirtualScoutingEditorSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917102)

Комментарий исходника

```
~ Begin UDeveloperSettings interface
```

<a id="sym-917107"></a>

## UVirtualScoutingEditorSettings::GetVirtualScoutingEditorSettings

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScouting/Public/VirtualScoutingSettings.h, строка 64 · prototype

```
UVirtualScoutingEditorSettings * UVirtualScoutingEditorSettings::GetVirtualScoutingEditorSettings()
```

[Разбор связанной реализации](symbols-0918.md#sym-917103)

<a id="sym-917108"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingEditor/Private/VirtualScoutingEditorModule.cpp, строка 11 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS DEFINE_LOG_CATEGORY(LogVirtualScoutingEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-917109"></a>

## FVirtualScoutingEditorModule::StartupModule

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingEditor/Private/VirtualScoutingEditorModule.cpp, строка 17 · function

```
void FVirtualScoutingEditorModule::StartupModule()
```

AST · строки 17–26

```
21 Объявляет — UVRModeSettings* Settings = GetMutableDefault<UVRModeSettings>();
22 Если (Settings->ModeClass.IsNull())
24   Записывает в Settings->ModeClass значение FSoftObjectPath("/VirtualScouting/Core/Scouting_Default.Scouting_Default_C")
```

<a id="sym-917110"></a>

## FVirtualScoutingEditorModule::ShutdownModule

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingEditor/Private/VirtualScoutingEditorModule.cpp, строка 28 · function

```
void FVirtualScoutingEditorModule::ShutdownModule()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-917111"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingEditor/Private/VirtualScoutingEditorModule.cpp, строка 34 · prototype

```
IMPLEMENT_MODULE(FVirtualScoutingEditorModule,VirtualScoutingEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-917112"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingEditor/Private/VirtualScoutingEditorModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVirtualScoutingEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-917113"></a>

## FVirtualScoutingOpenXRExtension::FVirtualScoutingOpenXRExtension

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Internal/VirtualScoutingOpenXR.h, строка 19 · prototype

```
FVirtualScoutingOpenXRExtension::FVirtualScoutingOpenXRExtension()
```

[Разбор связанной реализации](symbols-0918.md#sym-917138)

<a id="sym-917114"></a>

## FVirtualScoutingOpenXRExtension::~FVirtualScoutingOpenXRExtension

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Internal/VirtualScoutingOpenXR.h, строка 20 · prototype

```
FVirtualScoutingOpenXRExtension::~FVirtualScoutingOpenXRExtension()
```

[Разбор связанной реализации](symbols-0918.md#sym-917140)

<a id="sym-917115"></a>

## FVirtualScoutingOpenXRExtension::GetDisplayName

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Internal/VirtualScoutingOpenXR.h, строка 23 · function

```
FString FVirtualScoutingOpenXRExtension::GetDisplayName()
```

AST · строки 23–26

```
25 Возвращает FString(TEXT("VirtualScouting"))
```

<a id="sym-917116"></a>

## FVirtualScoutingOpenXRExtension::GetOptionalExtensions

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Internal/VirtualScoutingOpenXR.h, строка 28 · prototype

```
bool FVirtualScoutingOpenXRExtension::GetOptionalExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

[Разбор связанной реализации](symbols-0918.md#sym-917141)

<a id="sym-917117"></a>

## FVirtualScoutingOpenXRExtension::OnEvent

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Internal/VirtualScoutingOpenXR.h, строка 29 · prototype

```
void FVirtualScoutingOpenXRExtension::OnEvent(XrSession InSession,const XrEventDataBaseHeader * InHeader)
```

[Разбор связанной реализации](symbols-0918.md#sym-917142)

<a id="sym-917118"></a>

## FVirtualScoutingOpenXRExtension::PostCreateInstance

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Internal/VirtualScoutingOpenXR.h, строка 30 · prototype

```
void FVirtualScoutingOpenXRExtension::PostCreateInstance(XrInstance InInstance)
```

[Разбор связанной реализации](symbols-0918.md#sym-917143)

<a id="sym-917119"></a>

## FVirtualScoutingOpenXRExtension::PostCreateSession

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Internal/VirtualScoutingOpenXR.h, строка 31 · prototype

```
void FVirtualScoutingOpenXRExtension::PostCreateSession(XrSession InSession)
```

[Разбор связанной реализации](symbols-0918.md#sym-917144)

<a id="sym-917120"></a>

## FVirtualScoutingOpenXRExtension::PostSyncActions

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Internal/VirtualScoutingOpenXR.h, строка 32 · prototype

```
void FVirtualScoutingOpenXRExtension::PostSyncActions(XrSession InSession)
```

[Разбор связанной реализации](symbols-0918.md#sym-917145)

<a id="sym-917121"></a>

## FVirtualScoutingOpenXRExtension::GetHmdDeviceTypeFuture

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Internal/VirtualScoutingOpenXR.h, строка 35 · function

```
TFuture<FName> & FVirtualScoutingOpenXRExtension::GetHmdDeviceTypeFuture()
```

Границы Ctags · строки 35–35

```
35 Возвращает DeviceTypeFuture
```

<a id="sym-917122"></a>

## FVirtualScoutingOpenXRExtension::OnVREditingModeEnter

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Internal/VirtualScoutingOpenXR.h, строка 38 · prototype

```
void FVirtualScoutingOpenXRExtension::OnVREditingModeEnter()
```

[Разбор связанной реализации](symbols-0918.md#sym-917148)

<a id="sym-917123"></a>

## FVirtualScoutingOpenXRExtension::OnVREditingModeExit

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Internal/VirtualScoutingOpenXR.h, строка 39 · prototype

```
void FVirtualScoutingOpenXRExtension::OnVREditingModeExit()
```

[Разбор связанной реализации](symbols-0918.md#sym-917149)

<a id="sym-917124"></a>

## FVirtualScoutingOpenXRExtension::TryGetHmdDeviceType

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Internal/VirtualScoutingOpenXR.h, строка 41 · prototype

```
TOptional<FName> FVirtualScoutingOpenXRExtension::TryGetHmdDeviceType()
```

[Разбор связанной реализации](symbols-0918.md#sym-917147)

<a id="sym-917125"></a>

## FVirtualScoutingOpenXRExtension::TryFulfillDeviceTypePromise

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Internal/VirtualScoutingOpenXR.h, строка 42 · prototype

```
void FVirtualScoutingOpenXRExtension::TryFulfillDeviceTypePromise()
```

[Разбор связанной реализации](symbols-0918.md#sym-917146)

<a id="sym-917126"></a>

## FVirtualScoutingOpenXRExtension::XrDebugUtilsMessengerCallback_Trampoline

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Internal/VirtualScoutingOpenXR.h, строка 59 · prototype

```
XrBool32 XRAPI_CALL FVirtualScoutingOpenXRExtension::XrDebugUtilsMessengerCallback_Trampoline(XrDebugUtilsMessageSeverityFlagsEXT InMessageSeverity,XrDebugUtilsMessageTypeFlagsEXT InMessageTypes,const XrDebugUtilsMessengerCallbackDataEXT * InCallbackData,void * InUserData)
```

[Разбор связанной реализации](symbols-0918.md#sym-917150)

<a id="sym-917127"></a>

## FVirtualScoutingOpenXRModule::Get

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Internal/VirtualScoutingOpenXRModule.h, строка 20 · function

```
FVirtualScoutingOpenXRModule & FVirtualScoutingOpenXRModule::Get()
```

Границы Ctags · строки 20–24

```
22 Объявляет — static const FName ModuleName = "VirtualScoutingOpenXR";
23 Возвращает FModuleManager::LoadModuleChecked<FVirtualScoutingOpenXRModule>(ModuleName)
```

<a id="sym-917128"></a>

## FVirtualScoutingOpenXRModule::StartupModule

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Internal/VirtualScoutingOpenXRModule.h, строка 26 · prototype

```
void FVirtualScoutingOpenXRModule::StartupModule()
```

[Разбор связанной реализации](symbols-0918.md#sym-917135)

<a id="sym-917129"></a>

## FVirtualScoutingOpenXRModule::ShutdownModule

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Internal/VirtualScoutingOpenXRModule.h, строка 27 · prototype

```
void FVirtualScoutingOpenXRModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0918.md#sym-917136)

<a id="sym-917130"></a>

## FVirtualScoutingOpenXRModule::GetOpenXRExt

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Internal/VirtualScoutingOpenXRModule.h, строка 29 · function

```
const TSharedPtr<FVirtualScoutingOpenXRExtension> & FVirtualScoutingOpenXRModule::GetOpenXRExt()
```

Границы Ctags · строки 29–29

```
29 Возвращает OpenXRExt
```

<a id="sym-917131"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Private/VirtualScoutingOpenXR.cpp, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVirtualScoutingOpenXR,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-917132"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Private/VirtualScoutingOpenXR.cpp, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVirtualScoutingOpenXRDebug,VeryVerbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-917133"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Private/VirtualScoutingOpenXR.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogVirtualScoutingOpenXR)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-917134"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Private/VirtualScoutingOpenXR.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(LogVirtualScoutingOpenXRDebug)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-917135"></a>

## FVirtualScoutingOpenXRModule::StartupModule

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Private/VirtualScoutingOpenXR.cpp, строка 31 · function

```
void FVirtualScoutingOpenXRModule::StartupModule()
```

AST · строки 31–34

```
33 Записывает в OpenXRExt значение MakeShared<FVirtualScoutingOpenXRExtension>()
```

<a id="sym-917136"></a>

## FVirtualScoutingOpenXRModule::ShutdownModule

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Private/VirtualScoutingOpenXR.cpp, строка 36 · function

```
void FVirtualScoutingOpenXRModule::ShutdownModule()
```

Передаёт управление OpenXRExt.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает OpenXRExt.Reset()
```

<a id="sym-917137"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Private/VirtualScoutingOpenXR.cpp, строка 42 · prototype

```
IMPLEMENT_MODULE(FVirtualScoutingOpenXRModule,VirtualScoutingOpenXR)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-917138"></a>

## FVirtualScoutingOpenXRExtension::FVirtualScoutingOpenXRExtension

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Private/VirtualScoutingOpenXR.cpp, строка 45 · function

```
FVirtualScoutingOpenXRExtension::FVirtualScoutingOpenXRExtension()
```

AST · строки 45–60

```
47 Вызывает RegisterOpenXRExtensionModularFeature()
49 Записывает в InitCompleteDelegate значение FCoreDelegates::OnFEngineLoopInitComplete.AddLambda( [this]() { IVREditorModule& VrEditor = IVREditorModule::Get(); VrEditor.OnVREditingModeEnter().AddRaw(this, &FVirtualScoutingOpenXRExtension::OnVREditingModeEnter); VrEditor.OnVREditingModeExit().AddRaw(this, &FVirtualScoutingOpenXRExtension::OnVREditingModeExit); // Must happen last; this implicitly deallocates this lambda's captures. FCoreDelegates::OnFEngineLoopInitComplete.Remove(InitCompleteDelegate); } )
```

<a id="sym-917139"></a>

## FVirtualScoutingOpenXRExtension::FVirtualScoutingOpenXRExtension::__anona2aba5bd0102

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Private/VirtualScoutingOpenXR.cpp, строка 51 · function

```
FVirtualScoutingOpenXRExtension::FVirtualScoutingOpenXRExtension::__anona2aba5bd0102()
```

Лямбда AST · строки 51–58

```
50 Захват лямбды — [this]
52 Объявляет — IVREditorModule& VrEditor = IVREditorModule::Get();
53 Вызывает VrEditor.OnVREditingModeEnter().AddRaw(this, &FVirtualScoutingOpenXRExtension::OnVREditingModeEnter)
54 Вызывает VrEditor.OnVREditingModeExit().AddRaw(this, &FVirtualScoutingOpenXRExtension::OnVREditingModeExit)
57 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.Remove(InitCompleteDelegate)
```

<a id="sym-917140"></a>

## FVirtualScoutingOpenXRExtension::~FVirtualScoutingOpenXRExtension

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Private/VirtualScoutingOpenXR.cpp, строка 63 · function

```
FVirtualScoutingOpenXRExtension::~FVirtualScoutingOpenXRExtension()
```

AST · строки 63–91

```
65 Если (!DeviceTypeFuture.IsReady())
67   Вызывает DeviceTypePromise.EmplaceValue(NAME_None)
70 Ветка препроцессора — #if 0 // FIXME?: Too late to use Instance here, and don't see any suitable extension interface methods.
72   Если (Messenger != XR_NULL_HANDLE)
74     Объявляет — PFN_xrDestroyDebugUtilsMessengerEXT PfnXrDestroyDebugUtilsMessengerEXT;
75     Если (XR_ENSURE(xrGetInstanceProcAddr(Instance, "xrDestroyDebugUtilsMessengerEXT", reinterpret_cast<PFN_xrVoidFunction*>(&PfnXrDestroyDebugUtilsMessengerEXT))))
78       Вызывает XR_ENSURE(PfnXrDestroyDebugUtilsMessengerEXT(Messenger))
79       Записывает в Messenger значение XR_NULL_HANDLE
84 Вызывает UnregisterOpenXRExtensionModularFeature()
86 Если (IVREditorModule::IsAvailable())
88   Вызывает IVREditorModule::Get().OnVREditingModeEnter().RemoveAll(this)
89   Вызывает IVREditorModule::Get().OnVREditingModeExit().RemoveAll(this)
```

<a id="sym-917141"></a>

## FVirtualScoutingOpenXRExtension::GetOptionalExtensions

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Private/VirtualScoutingOpenXR.cpp, строка 94 · function

```
bool FVirtualScoutingOpenXRExtension::GetOptionalExtensions(TArray<const ANSICHAR * > & OutExtensions)
```

AST · строки 94–102

```
96 Если (CVarOpenXRDebugLogging.GetValueOnAnyThread() != 0)
98   Вызывает OutExtensions.Add(XR_EXT_DEBUG_UTILS_EXTENSION_NAME)
101 Возвращает true
```

<a id="sym-917142"></a>

## FVirtualScoutingOpenXRExtension::OnEvent

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Private/VirtualScoutingOpenXR.cpp, строка 105 · function

```
void FVirtualScoutingOpenXRExtension::OnEvent(XrSession InSession,const XrEventDataBaseHeader * InHeader)
```

AST · строки 105–115

```
107 Выбор ветви — switch (InHeader->type)
109   Ветка XR_TYPE_EVENT_DATA_INTERACTION_PROFILE_CHANGED
111     Вызывает ensure(InSession == Session)
112     Вызывает TryFulfillDeviceTypePromise()
113     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-917143"></a>

## FVirtualScoutingOpenXRExtension::PostCreateInstance

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Private/VirtualScoutingOpenXR.cpp, строка 118 · function

```
void FVirtualScoutingOpenXRExtension::PostCreateInstance(XrInstance InInstance)
```

AST · строки 118–149

```
120 Записывает в Instance значение InInstance
122 Если (CVarOpenXRDebugLogging.GetValueOnAnyThread() != 0)
124   Объявляет — PFN_xrCreateDebugUtilsMessengerEXT PfnXrCreateDebugUtilsMessengerEXT;
125   Если (XR_ENSURE(xrGetInstanceProcAddr(Instance, "xrCreateDebugUtilsMessengerEXT", reinterpret_cast<PFN_xrVoidFunction*>(&PfnXrCreateDebugUtilsMessengerEXT))))
128     Объявляет — XrDebugUtilsMessengerCreateInfoEXT DebugMessengerCreateInfo;
129     Записывает в DebugMessengerCreateInfo.type значение XR_TYPE_DEBUG_UTILS_MESSENGER_CREATE_INFO_EXT
130     Записывает в DebugMessengerCreateInfo.next значение nullptr
131     Записывает в DebugMessengerCreateInfo.messageSeverities значение XR_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT | XR_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT | XR_DEBUG_UTILS_MESSAGE_SEVERITY_INFO_BIT_EXT | XR_DEBUG_UTILS_MESSAGE_SEVERITY_VERBOSE_BIT_EXT
134     Записывает в DebugMessengerCreateInfo.messageTypes значение XR_DEBUG_UTILS_MESSAGE_TYPE_GENERAL_BIT_EXT | XR_DEBUG_UTILS_MESSAGE_TYPE_VALIDATION_BIT_EXT | XR_DEBUG_UTILS_MESSAGE_TYPE_PERFORMANCE_BIT_EXT | XR_DEBUG_UTILS_MESSAGE_TYPE_CONFORMANCE_BIT_EXT
137     Записывает в DebugMessengerCreateInfo.userCallback значение &FVirtualScoutingOpenXRExtension::XrDebugUtilsMessengerCallback_Trampoline
138     Записывает в DebugMessengerCreateInfo.userData значение this
140     Если (XR_ENSURE(PfnXrCreateDebugUtilsMessengerEXT(Instance, &DebugMessengerCreateInfo, &Messenger)))
142       Вызывает UE_LOGF(LogVirtualScoutingOpenXRDebug, Log, "XR_EXT_debug_utils messenger ACTIVE")
143       Завершает вызов без значения
148 Вызывает UE_LOGF(LogVirtualScoutingOpenXRDebug, Log, "XR_EXT_debug_utils messenger DISABLED")
```

<a id="sym-917144"></a>

## FVirtualScoutingOpenXRExtension::PostCreateSession

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Private/VirtualScoutingOpenXR.cpp, строка 152 · function

```
void FVirtualScoutingOpenXRExtension::PostCreateSession(XrSession InSession)
```

AST · строки 152–158

```
154 Записывает в Session значение InSession
156 Записывает в DeviceTypePromise значение {}
157 Записывает в DeviceTypeFuture значение DeviceTypePromise.GetFuture()
```

<a id="sym-917145"></a>

## FVirtualScoutingOpenXRExtension::PostSyncActions

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Private/VirtualScoutingOpenXR.cpp, строка 161 · function

```
void FVirtualScoutingOpenXRExtension::PostSyncActions(XrSession InSession)
```

Передаёт управление TryFulfillDeviceTypePromise без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает TryFulfillDeviceTypePromise()
```

<a id="sym-917146"></a>

## FVirtualScoutingOpenXRExtension::TryFulfillDeviceTypePromise

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Private/VirtualScoutingOpenXR.cpp, строка 167 · function

```
void FVirtualScoutingOpenXRExtension::TryFulfillDeviceTypePromise()
```

AST · строки 167–178

```
169 Если (DeviceTypeFuture.IsValid() && !DeviceTypeFuture.IsReady())
171   Объявляет — TOptional<FName> MaybeType = TryGetHmdDeviceType();
172   Если (MaybeType)
174     Вызывает DeviceTypePromise.EmplaceValue(MaybeType.GetValue())
175     Завершает вызов без значения
```

<a id="sym-917147"></a>

## FVirtualScoutingOpenXRExtension::TryGetHmdDeviceType

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Private/VirtualScoutingOpenXR.cpp, строка 181 · function

```
TOptional<FName> FVirtualScoutingOpenXRExtension::TryGetHmdDeviceType()
```

AST · строки 181–229

```
183 Если (Instance == XR_NULL_HANDLE || Session == XR_NULL_HANDLE)
185   Возвращает FName()
188 Объявляет — XrPath LeftHand = XR_NULL_PATH, RightHand = XR_NULL_PATH;
189 Вызывает check(XR_SUCCEEDED(xrStringToPath(Instance, "/user/hand/left", &LeftHand)))
190 Вызывает check(XR_SUCCEEDED(xrStringToPath(Instance, "/user/hand/right", &RightHand)))
192 Объявляет — XrInteractionProfileState LeftHandState{ XR_TYPE_INTERACTION_PROFILE_STATE }, RightHandState{ XR_TYPE_INTERACTION_PROFILE_STATE };
195 Вызывает XR_ENSURE(xrGetCurrentInteractionProfile(Session, LeftHand, &LeftHandState))
196 Вызывает XR_ENSURE(xrGetCurrentInteractionProfile(Session, RightHand, &RightHandState))
199 Объявляет — XrPath InteractionProfile = LeftHandState.interactionProfile != XR_NULL_PATH ? LeftHandState.interactionProfile : RightHandState.interactionProfile;
203 Если (InteractionProfile == XR_NULL_PATH)
206   Возвращает TOptional<FName>()
209 Объявляет — uint32 PathLen;
210 Объявляет — char PathBuf[XR_MAX_PATH_LENGTH] = { 0 };
211 Если (!XR_ENSURE(xrPathToString(Instance, InteractionProfile, XR_MAX_PATH_LENGTH, &PathLen, PathBuf)))
213   Возвращает FName()
216 Объявляет — const FAnsiStringView PathView(PathBuf, PathLen - 1);
217 Если (PathView.StartsWith(ANSITEXTVIEW("/interaction_profiles/oculus/")))
219   Возвращает FName("OculusHMD")
221 Иначе
221   Если (PathView.StartsWith(ANSITEXTVIEW("/interaction_profiles/htc/")) || PathView.StartsWith(ANSITEXTVIEW("/interaction_profiles/valve/")))
224     Возвращает FName("SteamVR")
227 Вызывает UE_LOGF(LogVirtualScoutingOpenXR, Error, "Unsupported interaction profile: '%s'", PathBuf)
228 Возвращает FName()
```

<a id="sym-917148"></a>

## FVirtualScoutingOpenXRExtension::OnVREditingModeEnter

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Private/VirtualScoutingOpenXR.cpp, строка 232 · function

```
void FVirtualScoutingOpenXRExtension::OnVREditingModeEnter()
```

Выполняет присваивание bIsVrEditingModeActive из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 232–235

```
234 Записывает в bIsVrEditingModeActive значение true
```

<a id="sym-917149"></a>

## FVirtualScoutingOpenXRExtension::OnVREditingModeExit

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Private/VirtualScoutingOpenXR.cpp, строка 238 · function

```
void FVirtualScoutingOpenXRExtension::OnVREditingModeExit()
```

Выполняет присваивание bIsVrEditingModeActive из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 238–241

```
240 Записывает в bIsVrEditingModeActive значение false
```

<a id="sym-917150"></a>

## FVirtualScoutingOpenXRExtension::XrDebugUtilsMessengerCallback_Trampoline

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Private/VirtualScoutingOpenXR.cpp, строка 245 · function

```
XrBool32 XRAPI_CALL FVirtualScoutingOpenXRExtension::XrDebugUtilsMessengerCallback_Trampoline(XrDebugUtilsMessageSeverityFlagsEXT InMessageSeverity,XrDebugUtilsMessageTypeFlagsEXT InMessageTypes,const XrDebugUtilsMessengerCallbackDataEXT * InCallbackData,void * InUserData)
```

AST · строки 245–281

```
254 Объявляет — ELogVerbosity::Type Verbosity;
255 Выбор ветви — switch (InMessageSeverity)
257   Ветка XR_DEBUG_UTILS_MESSAGE_SEVERITY_VERBOSE_BIT_EXT
257     Записывает в Verbosity значение ELogVerbosity::Verbose
257     Выходит из ближайшего цикла или switch — break;
258   Ветка XR_DEBUG_UTILS_MESSAGE_SEVERITY_INFO_BIT_EXT
258     Записывает в Verbosity значение ELogVerbosity::Display
258     Выходит из ближайшего цикла или switch — break;
259   Ветка XR_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT
259     Записывает в Verbosity значение ELogVerbosity::Warning
259     Выходит из ближайшего цикла или switch — break;
260   Ветка XR_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT
260     Записывает в Verbosity значение ELogVerbosity::Error
260     Выходит из ближайшего цикла или switch — break;
261   Ветка default
262     Вызывает ensureMsgf(false, TEXT("Unhandled XrDebugUtilsMessageSeverityFlagsEXT: %llX"), InMessageSeverity)
263     Записывает в Verbosity значение ELogVerbosity::Error
264     Выходит из ближайшего цикла или switch — break;
268 Объявляет — FString Types = TEXT("####");
269 Записывает в Types[0] значение (InMessageTypes & XR_DEBUG_UTILS_MESSAGE_TYPE_GENERAL_BIT_EXT) ? TEXT('G') : TEXT('_')
270 Записывает в Types[1] значение (InMessageTypes & XR_DEBUG_UTILS_MESSAGE_TYPE_VALIDATION_BIT_EXT) ? TEXT('V') : TEXT('_')
271 Записывает в Types[2] значение (InMessageTypes & XR_DEBUG_UTILS_MESSAGE_TYPE_PERFORMANCE_BIT_EXT) ? TEXT('P') : TEXT('_')
272 Записывает в Types[3] значение (InMessageTypes & XR_DEBUG_UTILS_MESSAGE_TYPE_CONFORMANCE_BIT_EXT) ? TEXT('C') : TEXT('_')
274 Вызывает FMsg::Logf(__FILE__, __LINE__, LogVirtualScoutingOpenXRDebug.GetCategoryName(), Verbosity, TEXT("[%s]: %S(): %S"), *Types, InCallbackData->functionName, InCallbackData->message)
280 Возвращает XR_FALSE
```

<a id="sym-917151"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/VirtualScouting/Source/VirtualScoutingOpenXR/Private/VirtualScoutingOpenXR.cpp, строка 288 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,VirtualScoutingOpenXR)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-917152"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Internal/HttpRequestProxyObject.h, строка 10 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FOnRequestComplete,FString,Response,bool,bSuccessful,FHttpHeader,OutHeader)
```

Явное объявление · строки 10–10

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRequestComplete,FString,Response,bool,bSuccessful,FHttpHeader,OutHeader). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-917153"></a>

## UHttpRequestProxyObject::CreateHttpRequestProxyObject

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Internal/HttpRequestProxyObject.h, строка 22 · prototype

```
UHttpRequestProxyObject * UHttpRequestProxyObject::CreateHttpRequestProxyObject(const FString & InUrl,const FString & InVerb,FHttpHeader InHeader,const FString & InBody)
```

[Разбор связанной реализации](symbols-0918.md#sym-917168)

<a id="sym-917154"></a>

## UHttpRequestProxyObject::ProcessRequest

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Internal/HttpRequestProxyObject.h, строка 29 · prototype

```
void UHttpRequestProxyObject::ProcessRequest(const FString & InUrl,const FString & InVerb,FHttpHeader && InHeader,const FString & InBody)
```

[Разбор связанной реализации](symbols-0918.md#sym-917169)

<a id="sym-917155"></a>

## UHttpRequestProxyObject::ProcessComplete

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Internal/HttpRequestProxyObject.h, строка 30 · prototype

```
void UHttpRequestProxyObject::ProcessComplete(FHttpRequestPtr InRequest,FHttpResponsePtr InResponse,bool bInSuccessful)
```

[Разбор связанной реализации](symbols-0918.md#sym-917170)

<a id="sym-917156"></a>

## UHttpBlueprintFunctionLibrary::MakeRequestHeader

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Private/HttpBlueprintFunctionLibrary.cpp, строка 6 · function

```
void UHttpBlueprintFunctionLibrary::MakeRequestHeader(const TMap<FString,FString> & Headers,FHttpHeader & OutHeader)
```

AST · строки 6–9

```
8 Записывает в OutHeader значение FHttpHeader{}.SetHeaders(Headers)
```

<a id="sym-917157"></a>

## UHttpBlueprintFunctionLibrary::GetHeaderValue

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Private/HttpBlueprintFunctionLibrary.cpp, строка 11 · function

```
bool UHttpBlueprintFunctionLibrary::GetHeaderValue(const FHttpHeader & HeaderObject,FString HeaderName,FString & OutHeaderValue)
```

AST · строки 11–27

```
13 Если (!HeaderObject.IsValid())
15   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("HeaderObject can not be invalid")), ELogVerbosity::Error)
16   Возвращает false
19 Если (HeaderName.IsEmpty())
21   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Header Name can not be empty")), ELogVerbosity::Error)
22   Возвращает false
25 Записывает в OutHeaderValue значение HeaderObject.GetHeader(MoveTemp(HeaderName))
26 Возвращает !OutHeaderValue.IsEmpty()
```

<a id="sym-917158"></a>

## UHttpBlueprintFunctionLibrary::GetAllHeaders

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Private/HttpBlueprintFunctionLibrary.cpp, строка 29 · function

```
TArray<FString> UHttpBlueprintFunctionLibrary::GetAllHeaders(const FHttpHeader & HeaderObject)
```

Возвращает результат HeaderObject.GetAllHeaders без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает HeaderObject.GetAllHeaders()
```

<a id="sym-917159"></a>

## UHttpBlueprintFunctionLibrary::GetAllHeaders_Map

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Private/HttpBlueprintFunctionLibrary.cpp, строка 34 · function

```
TMap<FString,FString> UHttpBlueprintFunctionLibrary::GetAllHeaders_Map(const FHttpHeader & HeaderObject)
```

Возвращает результат HeaderObject.GetAllHeadersAsMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает HeaderObject.GetAllHeadersAsMap()
```

<a id="sym-917160"></a>

## UHttpBlueprintFunctionLibrary::AddHeader

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Private/HttpBlueprintFunctionLibrary.cpp, строка 39 · function

```
void UHttpBlueprintFunctionLibrary::AddHeader(FHttpHeader & HeaderObject,FString NewHeader,FString NewHeaderValue)
```

AST · строки 39–55

```
41 Если (NewHeader.IsEmpty())
43   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("NewHeader can not be empty")), ELogVerbosity::Error)
44   Завершает вызов без значения
47 Если (NewHeaderValue.IsEmpty())
49   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("NewHeaderValue can not be empty")), ELogVerbosity::Error)
50   Завершает вызов без значения
53 Объявляет — TPair<FString, FString> NewPair(MoveTemp(NewHeader), MoveTemp(NewHeaderValue));
54 Вызывает HeaderObject.AddHeader(MoveTemp(NewPair))
```

<a id="sym-917161"></a>

## UHttpBlueprintFunctionLibrary::RemoveHeader

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Private/HttpBlueprintFunctionLibrary.cpp, строка 57 · function

```
bool UHttpBlueprintFunctionLibrary::RemoveHeader(FHttpHeader & HeaderObject,FString HeaderToRemove)
```

AST · строки 57–66

```
59 Если (HeaderToRemove.IsEmpty())
61   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("HeaderToRemove can not be empty")), ELogVerbosity::Error)
62   Возвращает false
65 Возвращает HeaderObject.RemoveHeader(MoveTemp(HeaderToRemove))
```

<a id="sym-917162"></a>

## FHttpHeader::SetHeaders

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Private/HttpHeader.cpp, строка 9 · function

```
FHttpHeader FHttpHeader::SetHeaders(const TMap<FString,FString> & NewHeaders)
```

AST · строки 9–13

```
11 Записывает в Headers значение NewHeaders
12 Возвращает *this
```

<a id="sym-917163"></a>

## FHttpHeader::GetHeader

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Private/HttpHeader.cpp, строка 15 · function

```
FString FHttpHeader::GetHeader(FString && Key) const
```

AST · строки 15–19

```
17 Объявляет — const FString* FoundHeader = Headers.Find(MoveTemp(Key));
18 Возвращает FoundHeader ? *FoundHeader : TEXT("")
```

<a id="sym-917164"></a>

## FHttpHeader::AddHeader

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Private/HttpHeader.cpp, строка 21 · function

```
void FHttpHeader::AddHeader(TPair<FString,FString> && NewHeader)
```

AST · строки 21–24

```
23 Вызывает Headers.Add(MoveTemp(NewHeader))
```

<a id="sym-917165"></a>

## FHttpHeader::RemoveHeader

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Private/HttpHeader.cpp, строка 26 · function

```
bool FHttpHeader::RemoveHeader(FString && HeaderToRemove)
```

AST · строки 26–29

```
28 Возвращает !!Headers.Remove(HeaderToRemove)
```

<a id="sym-917166"></a>

## FHttpHeader::GetAllHeaders

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Private/HttpHeader.cpp, строка 31 · function

```
TArray<FString> FHttpHeader::GetAllHeaders() const
```

AST · строки 31–42

```
33 Объявляет — TArray<FString> OutArray;
34 Вызывает OutArray.Reserve(Headers.Num())
36 Перебор — for (const TPair<FString, FString>& Header : Headers)
38   Вызывает OutArray.Add(FString::Printf(TEXT("%s: %s"), *Header.Key, *Header.Value))
41 Возвращает OutArray
```

<a id="sym-917167"></a>

## FHttpHeader::AssignHeadersToRequest

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Private/HttpHeader.cpp, строка 44 · function

```
void FHttpHeader::AssignHeadersToRequest(const TSharedRef<IHttpRequest> & Request)
```

AST · строки 44–63

```
48 Объявляет — const FString RequestVerb = Request->GetVerb();
49 Если (RequestVerb.Equals(TEXT("POST"), ESearchCase::IgnoreCase) || RequestVerb.Equals(TEXT("PUT"), ESearchCase::IgnoreCase) || RequestVerb.Equals(TEXT("PATCH"), ESearchCase::IgnoreCase))
53   Объявляет — const FString InferredContentType = Request->GetURL().Contains(TEXT("?")) ? TEXT("application/x-www-form-urlencoded") // The presence of ? in a url probably means it's parameter based : TEXT("application/json");
56   Вызывает Request->SetHeader(TEXT("Content-Type"), InferredContentType)
59 Перебор — for (const TPair<FString, FString>& HeaderPair : Headers)
61   Вызывает Request->SetHeader(HeaderPair.Key, HeaderPair.Value)
```

<a id="sym-917168"></a>

## UHttpRequestProxyObject::CreateHttpRequestProxyObject

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Private/HttpRequestProxyObject.cpp, строка 8 · function

```
UHttpRequestProxyObject * UHttpRequestProxyObject::CreateHttpRequestProxyObject(const FString & InUrl,const FString & InVerb,FHttpHeader InHeader,const FString & InBody)
```

AST · строки 8–19

```
14 Объявляет — UHttpRequestProxyObject* const Proxy = NewObject<UHttpRequestProxyObject>();
15 Вызывает Proxy->SetFlags(RF_StrongRefOnFrame)
16 Записывает в Proxy->CachedHeader значение InHeader
17 Вызывает Proxy->ProcessRequest(InUrl, InVerb, MoveTemp(InHeader), InBody)
18 Возвращает Proxy
```

<a id="sym-917169"></a>

## UHttpRequestProxyObject::ProcessRequest

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Private/HttpRequestProxyObject.cpp, строка 21 · function

```
void UHttpRequestProxyObject::ProcessRequest(const FString & InUrl,const FString & InVerb,FHttpHeader && InHeader,const FString & InBody)
```

AST · строки 21–36

```
27 Объявляет — FHttpModule& HttpModule = FHttpModule::Get();
28 Объявляет — const TSharedRef<IHttpRequest> Request = HttpModule.CreateRequest();
29 Вызывает Request->SetURL(InUrl)
30 Вызывает Request->SetVerb(InVerb)
31 Вызывает Request->SetContentAsString(InBody)
32 Вызывает InHeader.AssignHeadersToRequest(Request)
33 Вызывает Request->ProcessRequest()
35 Вызывает Request->OnProcessRequestComplete().BindUObject(this, &ThisClass::ProcessComplete)
```

<a id="sym-917170"></a>

## UHttpRequestProxyObject::ProcessComplete

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Private/HttpRequestProxyObject.cpp, строка 38 · function

```
void UHttpRequestProxyObject::ProcessComplete(FHttpRequestPtr InRequest,FHttpResponsePtr InResponse,bool bInSuccessful)
```

AST · строки 38–44

```
40 Если (ensure(InRequest))
42   Вызывает OnRequestComplete.Broadcast(InResponse ? InResponse->GetContentAsString() : LexToString(InRequest->GetFailureReason()), InResponse && bInSuccessful, MoveTemp(CachedHeader))
```

<a id="sym-917171"></a>

## UHttpBlueprintFunctionLibrary::MakeRequestHeader

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Public/HttpBlueprintFunctionLibrary.h, строка 18 · prototype

```
void UHttpBlueprintFunctionLibrary::MakeRequestHeader(const TMap<FString,FString> & Headers,FHttpHeader & OutHeader)
```

[Разбор связанной реализации](symbols-0918.md#sym-917156)

<a id="sym-917172"></a>

## UHttpBlueprintFunctionLibrary::GetHeaderValue

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Public/HttpBlueprintFunctionLibrary.h, строка 29 · prototype

```
bool UHttpBlueprintFunctionLibrary::GetHeaderValue(const FHttpHeader & HeaderObject,FString HeaderName,FString & OutHeaderValue)
```

[Разбор связанной реализации](symbols-0918.md#sym-917157)

Комментарий исходника

```
Get the value associated with a Header name

@Param HeaderObject: The structure that contains all of the headers
@Param HeaderName: The name of the Header
@Param OutHeaderValue: The value of the Header. Empty if the Header could not be found
@Return Whether the operation was successful
```

<a id="sym-917173"></a>

## UHttpBlueprintFunctionLibrary::GetAllHeaders

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Public/HttpBlueprintFunctionLibrary.h, строка 33 · prototype

```
TArray<FString> UHttpBlueprintFunctionLibrary::GetAllHeaders(const FHttpHeader & HeaderObject)
```

[Разбор связанной реализации](symbols-0918.md#sym-917158)

Комментарий исходника

```
Returns all of the headers and their values by value
```

<a id="sym-917174"></a>

## UHttpBlueprintFunctionLibrary::GetAllHeaders_Map

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Public/HttpBlueprintFunctionLibrary.h, строка 37 · prototype

```
TMap<FString,FString> UHttpBlueprintFunctionLibrary::GetAllHeaders_Map(const FHttpHeader & HeaderObject)
```

[Разбор связанной реализации](symbols-0918.md#sym-917159)

Комментарий исходника

```
Returns all of the headers and their values as a map by value
```

<a id="sym-917175"></a>

## UHttpBlueprintFunctionLibrary::AddHeader

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Public/HttpBlueprintFunctionLibrary.h, строка 47 · prototype

```
void UHttpBlueprintFunctionLibrary::AddHeader(FHttpHeader & HeaderObject,FString NewHeader,FString NewHeaderValue)
```

[Разбор связанной реализации](symbols-0918.md#sym-917160)

Комментарий исходника

```
Adds a new Header

@Param HeaderObject: The structure that contains all of the headers
@Param NewHeader: The name of the header
@Param NewHeaderValue: The value of the new header
```

<a id="sym-917176"></a>

## UHttpBlueprintFunctionLibrary::RemoveHeader

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Public/HttpBlueprintFunctionLibrary.h, строка 57 · prototype

```
bool UHttpBlueprintFunctionLibrary::RemoveHeader(FHttpHeader & HeaderObject,FString HeaderToRemove)
```

[Разбор связанной реализации](symbols-0918.md#sym-917161)

Комментарий исходника

```
Removes a header from the HeaderObject

@Param HeaderObject: The structure that contains all of the headers
@Param HeaderToRemove: The Key of the header to remove
@Return Whether or not the operation was successful. A value of false most likely means the Key did not exist on the HeaderObject
```

<a id="sym-917177"></a>

## ENUM_CLASS_FLAGS

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Public/HttpBlueprintTypes.h, строка 22 · prototype

```
ENUM_CLASS_FLAGS(EHttpVerbs)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-917178"></a>

## FHttpHeader::SetHeaders

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Public/HttpHeader.h, строка 21 · prototype

```
FHttpHeader FHttpHeader::SetHeaders(const TMap<FString,FString> & NewHeaders)
```

[Разбор связанной реализации](symbols-0918.md#sym-917162)

Комментарий исходника

```
Sets the internal headers.
Will overwrite any headers already in the map
```

<a id="sym-917179"></a>

## FHttpHeader::GetHeader

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Public/HttpHeader.h, строка 26 · prototype

```
FString FHttpHeader::GetHeader(FString && Key) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917163)

Комментарий исходника

```
Returns the header value associated with the Key
```

<a id="sym-917180"></a>

## FHttpHeader::AddHeader

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Public/HttpHeader.h, строка 31 · prototype

```
void FHttpHeader::AddHeader(TPair<FString,FString> && NewHeader)
```

[Разбор связанной реализации](symbols-0918.md#sym-917164)

Комментарий исходника

```
Adds a new header key/value pair to the internal header map
```

<a id="sym-917181"></a>

## FHttpHeader::RemoveHeader

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Public/HttpHeader.h, строка 36 · prototype

```
bool FHttpHeader::RemoveHeader(FString && HeaderToRemove)
```

[Разбор связанной реализации](symbols-0918.md#sym-917165)

Комментарий исходника

```
Removes a header from the internal header map
```

<a id="sym-917182"></a>

## FHttpHeader::GetAllHeaders

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Public/HttpHeader.h, строка 41 · prototype

```
TArray<FString> FHttpHeader::GetAllHeaders() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917166)

Комментарий исходника

```
Returns the internal header map as an array
```

<a id="sym-917183"></a>

## FHttpHeader::GetAllHeadersAsMap

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Public/HttpHeader.h, строка 46 · function

```
const TMap<FString,FString> & FHttpHeader::GetAllHeadersAsMap() const
```

Границы Ctags · строки 46–49

```
48 Возвращает Headers
```

<a id="sym-917184"></a>

## FHttpHeader::IsValid

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Public/HttpHeader.h, строка 54 · function

```
bool FHttpHeader::IsValid() const
```

AST · строки 54–57

```
56 Возвращает Headers.Num() > 0
```

<a id="sym-917185"></a>

## FHttpHeader::AssignHeadersToRequest

Plugins/Web/HttpBlueprint/Source/HttpBlueprint/Public/HttpHeader.h, строка 62 · prototype

```
void FHttpHeader::AssignHeadersToRequest(const TSharedRef<class IHttpRequest> & Request)
```

[Разбор связанной реализации](symbols-0918.md#sym-917167)

Комментарий исходника

```
Convenience function to set all of the headers in the internal header map on the request object.
```

<a id="sym-917186"></a>

## DEFINE_LOG_CATEGORY

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/HttpBlueprintGraphLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogHttpBlueprintEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-917187"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/HttpBlueprintGraphLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHttpBlueprintEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-917188"></a>

## UE::HttpBlueprint::HeaderPresets::FBasePreset::FBasePreset

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/HttpRequestHeaderPresets.h, строка 11 · function

```
UE::HttpBlueprint::HeaderPresets::FBasePreset::FBasePreset()
```

AST · строки 11–18

```
13 Записывает в HeaderPresets значение { {TEXT("Accept-Encoding"), TEXT("identity")}, {TEXT("User-Agent"), TEXT("X-UnrealEngine-Agent")} }
```

<a id="sym-917189"></a>

## UE::HttpBlueprint::HeaderPresets::FBasePreset::SetDefaults

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/HttpRequestHeaderPresets.h, строка 20 · function

```
void UE::HttpBlueprint::HeaderPresets::FBasePreset::SetDefaults(const TMap<FString,FString> & AdditionalHeaders)
```

AST · строки 20–29

```
22 Записывает в HeaderPresets значение { {TEXT("Accept-Encoding"), TEXT("identity")}, {TEXT("User-Agent"), TEXT("X-UnrealEngine-Agent")} }
28 Вызывает HeaderPresets.Append(AdditionalHeaders)
```

<a id="sym-917190"></a>

## UE::HttpBlueprint::HeaderPresets::FJsonPreset::FJsonPreset

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/HttpRequestHeaderPresets.h, строка 36 · function

```
UE::HttpBlueprint::HeaderPresets::FJsonPreset::FJsonPreset()
```

AST · строки 36–42

```
38 Вызывает SetDefaults({ {TEXT("Accepts"), TEXT("application/json")}, {TEXT("Content-Type"), TEXT("application/json")} })
```

<a id="sym-917191"></a>

## UE::HttpBlueprint::HeaderPresets::FHtmlPreset::FHtmlPreset

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/HttpRequestHeaderPresets.h, строка 47 · function

```
UE::HttpBlueprint::HeaderPresets::FHtmlPreset::FHtmlPreset()
```

AST · строки 47–53

```
49 Вызывает SetDefaults({ {TEXT("Accepts"), TEXT("text/html")}, {TEXT("Content-Type"), TEXT("text/html")} })
```

<a id="sym-917192"></a>

## UE::HttpBlueprint::HeaderPresets::FUrlPreset::FUrlPreset

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/HttpRequestHeaderPresets.h, строка 58 · function

```
UE::HttpBlueprint::HeaderPresets::FUrlPreset::FUrlPreset()
```

AST · строки 58–64

```
60 Вызывает SetDefaults({ {TEXT("Accepts"), TEXT("application/x-www-form-urlencoded")}, {TEXT("Content-Type"), TEXT("application/x-www-form-urlencoded")} })
```

<a id="sym-917193"></a>

## UK2Node_AsyncMakeRequestHeader::UK2Node_AsyncMakeRequestHeader

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_AsyncMakeRequestHeader.cpp, строка 8 · function

```
UK2Node_AsyncMakeRequestHeader::UK2Node_AsyncMakeRequestHeader()
```

AST · строки 8–13

```
10 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(UHttpRequestProxyObject, CreateHttpRequestProxyObject)
11 Записывает в ProxyFactoryClass значение UHttpRequestProxyObject::StaticClass()
12 Записывает в ProxyClass значение UHttpRequestProxyObject::StaticClass()
```

<a id="sym-917194"></a>

## UK2Node_AsyncMakeRequestHeader::GetVerbPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_AsyncMakeRequestHeader.cpp, строка 15 · function

```
UEdGraphPin * UK2Node_AsyncMakeRequestHeader::GetVerbPin() const
```

AST · строки 15–20

```
17 Объявляет — UEdGraphPin* Pin = FindPinChecked(TEXT("InVerb"));
18 Вызывает check(Pin->Direction == EGPD_Input)
19 Возвращает Pin
```

<a id="sym-917195"></a>

## UK2Node_AsyncMakeRequestHeader::GetBodyPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_AsyncMakeRequestHeader.cpp, строка 22 · function

```
UEdGraphPin * UK2Node_AsyncMakeRequestHeader::GetBodyPin() const
```

AST · строки 22–27

```
24 Объявляет — UEdGraphPin* Pin = FindPinChecked(TEXT("InBody"));
25 Вызывает check(Pin->Direction == EGPD_Input)
26 Возвращает Pin
```

<a id="sym-917196"></a>

## UK2Node_AsyncMakeRequestHeader::GetHeaderPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_AsyncMakeRequestHeader.cpp, строка 29 · function

```
UEdGraphPin * UK2Node_AsyncMakeRequestHeader::GetHeaderPin() const
```

AST · строки 29–34

```
31 Объявляет — UEdGraphPin* Pin = FindPinChecked(TEXT("InHeader"));
32 Вызывает check(Pin->Direction == EGPD_Input)
33 Возвращает Pin
```

<a id="sym-917197"></a>

## UK2Node_AsyncMakeRequestHeader::GetUrlPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_AsyncMakeRequestHeader.cpp, строка 36 · function

```
UEdGraphPin * UK2Node_AsyncMakeRequestHeader::GetUrlPin() const
```

AST · строки 36–41

```
38 Объявляет — UEdGraphPin* Pin = FindPinChecked(TEXT("InUrl"));
39 Вызывает check(Pin->Direction == EGPD_Input)
40 Возвращает Pin
```

<a id="sym-917198"></a>

## UK2Node_AsyncMakeRequestHeader::GetMenuActions

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_AsyncMakeRequestHeader.cpp, строка 43 · function

```
void UK2Node_AsyncMakeRequestHeader::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 43–46

```
44 Пустое тело функции.
```

<a id="sym-917199"></a>

## UK2Node_AsyncMakeRequestHeader::UK2Node_AsyncMakeRequestHeader

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_AsyncMakeRequestHeader.h, строка 15 · prototype

```
UK2Node_AsyncMakeRequestHeader::UK2Node_AsyncMakeRequestHeader()
```

[Разбор связанной реализации](symbols-0918.md#sym-917193)

<a id="sym-917200"></a>

## UK2Node_AsyncMakeRequestHeader::GetVerbPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_AsyncMakeRequestHeader.h, строка 17 · prototype

```
UEdGraphPin * UK2Node_AsyncMakeRequestHeader::GetVerbPin() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917194)

<a id="sym-917201"></a>

## UK2Node_AsyncMakeRequestHeader::GetBodyPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_AsyncMakeRequestHeader.h, строка 18 · prototype

```
UEdGraphPin * UK2Node_AsyncMakeRequestHeader::GetBodyPin() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917195)

<a id="sym-917202"></a>

## UK2Node_AsyncMakeRequestHeader::GetHeaderPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_AsyncMakeRequestHeader.h, строка 19 · prototype

```
UEdGraphPin * UK2Node_AsyncMakeRequestHeader::GetHeaderPin() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917196)

<a id="sym-917203"></a>

## UK2Node_AsyncMakeRequestHeader::GetUrlPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_AsyncMakeRequestHeader.h, строка 20 · prototype

```
UEdGraphPin * UK2Node_AsyncMakeRequestHeader::GetUrlPin() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917197)

<a id="sym-917204"></a>

## UK2Node_AsyncMakeRequestHeader::GetMenuActions

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_AsyncMakeRequestHeader.h, строка 23 · prototype

```
void UK2Node_AsyncMakeRequestHeader::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917198)

<a id="sym-917205"></a>

## UK2Node_HttpRequest::UK2Node_HttpRequest

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.cpp, строка 30 · function

```
UK2Node_HttpRequest::UK2Node_HttpRequest(const FObjectInitializer & ObjectInitializer)
```

AST · строки 30–34

```
31 Инициализирует — : Super(ObjectInitializer) , VerbEnum(FindObject<UEnum>(nullptr, TEXT("/Script/HttpBlueprint.EHttpVerbs")))
33 Пустое тело функции.
```

<a id="sym-917206"></a>

## UK2Node_HttpRequest::AllocateDefaultPins

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.cpp, строка 36 · function

```
void UK2Node_HttpRequest::AllocateDefaultPins()
```

AST · строки 36–79

```
38 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
40 Вызывает Super::AllocateDefaultPins()
43 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
45 Объявляет — UEdGraphPin* const ThenPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Then);
46 Записывает в ThenPin->PinFriendlyName значение LOCTEXT("HttpRequest ThenPin", "Request Processing")
48 Записывает в CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, HttpRequestLiterals::SuccessPinName) ->PinFriendlyName значение LOCTEXT("HttpRequest SuccessPin", "Request Was Successful")
53 Записывает в CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, HttpRequestLiterals::ErrorPinName) ->PinFriendlyName значение LOCTEXT("HttpRequest FailurePin", "Request Was Not Successful")
59 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_String, HttpRequestLiterals::UrlPinName)
60 Объявляет — UEdGraphPin* EnumPin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Byte, VerbEnum.Get(), HttpRequestLiterals::VerbPinName);
61 Вызывает Schema->SetPinDefaultValueAtConstruction(EnumPin, VerbEnum->GetNameStringByIndex(0))
63 Объявляет — FCreatePinParams PinParams;
64 Записывает в PinParams.bIsConst значение true
65 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Struct, FHttpHeader::StaticStruct(), HttpRequestLiterals::HeaderPinName, PinParams)
68 Вызывает HandleBodyInputPin()
71 Записывает в CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Struct, FHttpHeader::StaticStruct(), HttpRequestLiterals::OutHeaderPinName) ->PinFriendlyName значение LOCTEXT("HttpRequest OutHeader", "Header")
77 Объявляет — UEdGraphPin* const OutBodyPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Wildcard, HttpRequestLiterals::OutputBodyPinName);
78 Вызывает SetPinToolTip(OutBodyPin, LOCTEXT("HttpRequest OutBodyPin", "The response from the request"))
```

<a id="sym-917207"></a>

## UK2Node_HttpRequest::GetTooltipText

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.cpp, строка 81 · function

```
FText UK2Node_HttpRequest::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "HttpRequest_Tooltip", "Processes a Http request ". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает LOCTEXT("HttpRequest_Tooltip", "Processes a Http request ")
```

<a id="sym-917208"></a>

## UK2Node_HttpRequest::GetNodeTitle

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.cpp, строка 86 · function

```
FText UK2Node_HttpRequest::GetNodeTitle(ENodeTitleType::Type Title) const
```

AST · строки 86–92

```
88 Объявляет — const UEdGraphPin* const VerbEnumPin = FindPin(HttpRequestLiterals::VerbPinName);
89 Возвращает FText::Format( LOCTEXT("HttpRequest_Title", "Http {0} Request"), FText::FromString(VerbEnumPin ? *VerbEnumPin->DefaultValue : TEXT("")))
```

<a id="sym-917209"></a>

## UK2Node_HttpRequest::IsCompatibleWithGraph

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.cpp, строка 95 · function

```
bool UK2Node_HttpRequest::IsCompatibleWithGraph(const UEdGraph * Graph) const
```

AST · строки 95–98

```
97 Возвращает Graph->GetSchema()->GetGraphType(Graph) == GT_Ubergraph && Super::IsCompatibleWithGraph(Graph)
```

<a id="sym-917210"></a>

## UK2Node_HttpRequest::PinConnectionListChanged

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.cpp, строка 100 · function

```
void UK2Node_HttpRequest::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 100–108

```
102 Вызывает Super::PinConnectionListChanged(Pin)
104 Вызывает Modify()
106 Вызывает SyncBodyPinType(GetBodyPin())
107 Вызывает SyncBodyPinType(GetOutBodyPin())
```

<a id="sym-917211"></a>

## UK2Node_HttpRequest::PinDefaultValueChanged

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.cpp, строка 110 · function

```
void UK2Node_HttpRequest::PinDefaultValueChanged(UEdGraphPin * Pin)
```

AST · строки 110–118

```
112 Вызывает Super::PinDefaultValueChanged(Pin)
114 Если (Pin->PinName == HttpRequestLiterals::VerbPinName)
116   Вызывает HandleBodyInputPin()
```

<a id="sym-917212"></a>

## UK2Node_HttpRequest::PinTypeChanged

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.cpp, строка 120 · function

```
void UK2Node_HttpRequest::PinTypeChanged(UEdGraphPin * Pin)
```

AST · строки 120–126

```
122 Вызывает SyncBodyPinType(GetBodyPin())
123 Вызывает SyncBodyPinType(GetOutBodyPin())
125 Вызывает Super::PinTypeChanged(Pin)
```

<a id="sym-917213"></a>

## UK2Node_HttpRequest::ExpandNode

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.cpp, строка 128 · function

```
void UK2Node_HttpRequest::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 128–263

```
130 Объявляет — UK2Node_AsyncMakeRequestHeader* AsyncRequestNode = CompilerContext.SpawnIntermediateNode<UK2Node_AsyncMakeRequestHeader>(this, SourceGraph);
131 Вызывает AsyncRequestNode->AllocateDefaultPins()
134 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetThenPin(), *AsyncRequestNode->FindPinChecked(UEdGraphSchema_K2::PN_Then))
135 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetVerbPin(), *AsyncRequestNode->GetVerbPin())
136 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetHeaderPin(), *AsyncRequestNode->GetHeaderPin())
137 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetUrlPin(), *AsyncRequestNode->GetUrlPin())
139 Если (GetBodyPin() && GetBodyPin()->PinType.PinCategory == UEdGraphSchema_K2::PC_String)
141   Вызывает CompilerContext.MovePinLinksToIntermediate(*GetExecPin(), *AsyncRequestNode->GetExecPin())
142   Вызывает CompilerContext.MovePinLinksToIntermediate(*GetBodyPin(), *AsyncRequestNode->GetBodyPin())
144 Иначе
144   Если (GetBodyPin() && GetBodyPin()->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct)
146     Объявляет — const FName& FromStructFunctionName = GET_FUNCTION_NAME_CHECKED(UJsonBlueprintFunctionLibrary, StructToJsonString);
147     Объявляет — UClass* JsonLibraryClass = UJsonBlueprintFunctionLibrary::StaticClass();
149     Объявляет — UK2Node_CallFunction* CallFromStructFunctionNode = SourceGraph->CreateIntermediateNode<UK2Node_CallFunction>();
150     Вызывает CallFromStructFunctionNode->FunctionReference.SetExternalMember(FromStructFunctionName, JsonLibraryClass)
151     Вызывает CallFromStructFunctionNode->AllocateDefaultPins()
152     Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(CallFromStructFunctionNode, this)
154     Объявляет — UEdGraphPin* InStructPin = CallFromStructFunctionNode->FindPinChecked(TEXT("Struct"));
155     Записывает в InStructPin->PinType значение GetBodyPin()->PinType
157     Объявляет — UEdGraphPin* OutJsonPin = CallFromStructFunctionNode->FindPinChecked(TEXT("OutJsonString"));
159     Вызывает CompilerContext.MovePinLinksToIntermediate(*GetExecPin(), *CallFromStructFunctionNode->GetExecPin())
160     Вызывает CompilerContext.MovePinLinksToIntermediate(*GetBodyPin(), *InStructPin)
161     Вызывает OutJsonPin->MakeLinkTo(AsyncRequestNode->GetBodyPin())
162     Вызывает CallFromStructFunctionNode->GetThenPin()->MakeLinkTo(AsyncRequestNode->GetExecPin())
164   Иначе
164     Если (!GetBodyPin())
166       Вызывает CompilerContext.MovePinLinksToIntermediate(*GetExecPin(), *AsyncRequestNode->GetExecPin())
168     Иначе
168       Если (GetBodyPin())
170         Вызывает CompilerContext.MessageLog.Error( *LOCTEXT("Error_InputPinNotStringOrStruct", "Node @@ Attempted to supply a input body pin that was not a string or struct."). ToString(), this)
173         Вызывает BreakAllNodeLinks()
176 Объявляет — UEdGraphPin* FuncExecPin = AsyncRequestNode->GetExecPin();
177 Вызывает FuncExecPin->MakeLinkTo(GetExecPin())
179 Объявляет — UEdGraphPin* FuncReturnValPin = AsyncRequestNode->FindPinChecked(TEXT("Response"));
180 Объявляет — UEdGraphPin* FuncConditionalPin = AsyncRequestNode->FindPinChecked(TEXT("bSuccessful"));
181 Объявляет — UEdGraphPin* FuncThenPin = AsyncRequestNode->FindPinChecked(TEXT("OnRequestComplete"));
182 Объявляет — UEdGraphPin* FuncOutHeaderPin = AsyncRequestNode->FindPinChecked(TEXT("OutHeader"));
184 Объявляет — UK2Node_IfThenElse* RequestBranchNode = CompilerContext.SpawnIntermediateNode<UK2Node_IfThenElse>(this, SourceGraph);
185 Вызывает RequestBranchNode->AllocateDefaultPins()
187 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetErrorPin(), *RequestBranchNode->GetElsePin())
188 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetOutHeaderPin(), *FuncOutHeaderPin)
190 Вызывает FuncThenPin->MakeLinkTo(RequestBranchNode->GetExecPin())
191 Вызывает FuncConditionalPin->MakeLinkTo(RequestBranchNode->GetConditionPin())
197 Объявляет — const FEdGraphPinType CachedOutputBodyPinType = GetOutBodyPin()->PinType;
198 Если (CachedOutputBodyPinType.PinCategory != UEdGraphSchema_K2::PC_String)
200   Вызывает GetOutBodyPin()->PinType.ResetToDefaults()
201   Записывает в GetOutBodyPin()->PinType.PinCategory значение UEdGraphSchema_K2::PC_String
205 Если (CachedOutputBodyPinType.PinCategory == UEdGraphSchema_K2::PC_String)
207   Вызывает CompilerContext.MovePinLinksToIntermediate(*GetSuccessPin(), *RequestBranchNode->GetThenPin())
208   Вызывает CompilerContext.MovePinLinksToIntermediate(*GetErrorPin(), *RequestBranchNode->GetElsePin())
209   Вызывает CompilerContext.MovePinLinksToIntermediate(*GetOutBodyPin(), *FuncReturnValPin)
211 Иначе
211   Если (CachedOutputBodyPinType.PinCategory == UEdGraphSchema_K2::PC_Struct)
213     Объявляет — const FName& FromStringFunctionName = GET_FUNCTION_NAME_CHECKED(UJsonBlueprintFunctionLibrary, FromString);
214     Объявляет — const FName& GetFieldFunctionName = GET_FUNCTION_NAME_CHECKED(UJsonBlueprintFunctionLibrary, GetField);
215     Объявляет — UClass* JsonLibraryClass = UJsonBlueprintFunctionLibrary::StaticClass();
217     Объявляет — UK2Node_CallFunction* CallFromStringFunctionNode = SourceGraph->CreateIntermediateNode<UK2Node_CallFunction>();
218     Вызывает CallFromStringFunctionNode->FunctionReference.SetExternalMember(FromStringFunctionName, JsonLibraryClass)
219     Вызывает CallFromStringFunctionNode->AllocateDefaultPins()
220     Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(CallFromStringFunctionNode, this)
222     Объявляет — UEdGraphPin* JsonStringPin = CallFromStringFunctionNode->FindPinChecked(TEXT("JsonString"));
223     Объявляет — UEdGraphPin* JsonObjectPin = CallFromStringFunctionNode->FindPinChecked(TEXT("OutJsonObject"));
225     Объявляет — UK2Node_CallFunction* CallGetFieldFunctionNode = SourceGraph->CreateIntermediateNode<UK2Node_CallFunction>();
226     Вызывает CallGetFieldFunctionNode->FunctionReference.SetExternalMember(GetFieldFunctionName, JsonLibraryClass)
227     Вызывает CallGetFieldFunctionNode->AllocateDefaultPins()
228     Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(CallGetFieldFunctionNode, this)
230     Объявляет — UEdGraphPin* ObjectWrapperPin = CallGetFieldFunctionNode->FindPinChecked(TEXT("JsonObject"));
231     Объявляет — UEdGraphPin* OutValuePin = CallGetFieldFunctionNode->FindPinChecked(TEXT("OutValue"));
232     Объявляет — UEdGraphPin* GetFieldConditionalPin = CallGetFieldFunctionNode->GetReturnValuePin();
234     Вызывает RequestBranchNode->GetThenPin()->MakeLinkTo(CallFromStringFunctionNode->GetExecPin())
235     Вызывает CompilerContext.MovePinLinksToIntermediate(*GetErrorPin(), *RequestBranchNode->GetElsePin())
237     Вызывает FuncReturnValPin->MakeLinkTo(JsonStringPin)
239     Вызывает CallFromStringFunctionNode->GetThenPin()->MakeLinkTo(CallGetFieldFunctionNode->GetExecPin())
240     Вызывает JsonObjectPin->MakeLinkTo(ObjectWrapperPin)
242     Объявляет — UK2Node_IfThenElse* JsonBranchNode = CompilerContext.SpawnIntermediateNode<UK2Node_IfThenElse>(this, SourceGraph);
243     Вызывает JsonBranchNode->AllocateDefaultPins()
245     Вызывает CallGetFieldFunctionNode->GetThenPin()->MakeLinkTo(JsonBranchNode->GetExecPin())
246     Вызывает GetFieldConditionalPin->MakeLinkTo(JsonBranchNode->GetConditionPin())
248     Записывает в OutValuePin->PinType значение CachedOutputBodyPinType
249     Записывает в GetOutBodyPin()->PinType значение CachedOutputBodyPinType
251     Вызывает CompilerContext.MovePinLinksToIntermediate(*GetOutBodyPin(), *OutValuePin)
252     Вызывает CompilerContext.MovePinLinksToIntermediate(*GetSuccessPin(), *JsonBranchNode->GetThenPin())
254   Иначе
256     Вызывает CompilerContext.MessageLog.Error( *LOCTEXT("Error_DeserializeIntoUnsupportedType", "Node @@ Attempted to deserialize the Result Body into a @@. The supported types are String and Struct"). ToString(), this, *CachedOutputBodyPinType.PinCategory.ToString())
259     Вызывает BreakAllNodeLinks()
262 Вызывает BreakAllNodeLinks()
```

<a id="sym-917214"></a>

## UK2Node_HttpRequest::ReconstructNode

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.cpp, строка 265 · function

```
void UK2Node_HttpRequest::ReconstructNode()
```

AST · строки 265–272

```
267 Вызывает Super::ReconstructNode()
269 Вызывает HandleBodyInputPin()
270 Вызывает SyncBodyPinType(GetBodyPin())
271 Вызывает SyncBodyPinType(GetOutBodyPin())
```

<a id="sym-917215"></a>

## UK2Node_HttpRequest::GetCornerIcon

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.cpp, строка 274 · function

```
FName UK2Node_HttpRequest::GetCornerIcon() const
```

Возвращает результат TEXT с аргументами "Graph.Latent.LatentIcon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает TEXT("Graph.Latent.LatentIcon")
```

<a id="sym-917216"></a>

## UK2Node_HttpRequest::GetMenuActions

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.cpp, строка 279 · function

```
void UK2Node_HttpRequest::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 279–289

```
281 Если (const UClass* ActionKey = GetClass(); ActionRegistrar.IsOpenForRegistration(ActionKey))
284   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
285   Вызывает checkf(NodeSpawner != nullptr, TEXT("Node spawner failed to create a valid Node"))
287   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-917217"></a>

## UK2Node_HttpRequest::GetMenuCategory

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.cpp, строка 291 · function

```
FText UK2Node_HttpRequest::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "HttpRequest_Category", "Http". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает LOCTEXT("HttpRequest_Category", "Http")
```

<a id="sym-917218"></a>

## UK2Node_HttpRequest::IsConnectionDisallowed

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.cpp, строка 296 · function

```
bool UK2Node_HttpRequest::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

AST · строки 296–330

```
301 Если (MyPin == GetOutBodyPin())
303   Если (OtherPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct || OtherPin->PinType.PinCategory == UEdGraphSchema_K2::PC_String)
305     Возвращает false
308   Записывает в OutReason значение LOCTEXT("HttpRequest_InvalidArgumentType_Output", "Output Body may only be a string or struct").ToString()
309   Возвращает true
312 Если (MyPin == GetBodyPin())
314   Объявляет — const FName& OtherPinCategory = OtherPin->PinType.PinCategory;
315   Объявляет — bool bIsValidType = false;
317   Если (OtherPinCategory == UEdGraphSchema_K2::PC_String || OtherPinCategory == UEdGraphSchema_K2::PC_Struct)
319     Записывает в bIsValidType значение true
322   Если (!bIsValidType)
324     Записывает в OutReason значение LOCTEXT("HttpRequest_InvalidArgumentType_Input", "Input Body may only be a string or struct").ToString()
325     Возвращает true
329 Возвращает Super::IsConnectionDisallowed(MyPin, OtherPin, OutReason)
```

<a id="sym-917219"></a>

## UK2Node_HttpRequest::SetPinToolTip

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.cpp, строка 332 · function

```
void UK2Node_HttpRequest::SetPinToolTip(UEdGraphPin * const & InPin,const FText & ToolTip) const
```

AST · строки 332–340

```
334 Записывает в InPin->PinToolTip значение UEdGraphSchema_K2::TypeToText(InPin->PinType).ToString()
336 Объявляет — const UEdGraphSchema_K2* const Schema = GetDefault<UEdGraphSchema_K2>();
337 Обновляет InPin->PinToolTip операцией += с TEXT("")
338 Обновляет InPin->PinToolTip операцией += с Schema->GetPinDisplayName(InPin).ToString()
339 Обновляет InPin->PinToolTip операцией += с LINE_TERMINATOR + ToolTip.ToString()
```

<a id="sym-917220"></a>

## UK2Node_HttpRequest::HandleBodyInputPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.cpp, строка 342 · function

```
void UK2Node_HttpRequest::HandleBodyInputPin()
```

AST · строки 342–365

```
344 Объявляет — const UEdGraphPin* const EnumPin = FindPinChecked(HttpRequestLiterals::VerbPinName);
346 Если (const int32 EnumIndex = GetVerbEnum()->GetIndexByName(*EnumPin->DefaultValue); EnumIndex != INDEX_NONE && GetVerbEnum()->GetValueByIndex(EnumIndex) <= StaticCast<int32>(EHttpVerbs::Patch))
350   Если (FindPin(HttpRequestLiterals::BodyPinName) == nullptr)
352     Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Wildcard, HttpRequestLiterals::BodyPinName)
355   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
356   Завершает вызов без значения
359 Если (UEdGraphPin* const BodyPin = FindPin(HttpRequestLiterals::BodyPinName); BodyPin != nullptr)
362   Вызывает RemovePin(BodyPin)
363   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
```

<a id="sym-917221"></a>

## UK2Node_HttpRequest::GetVerbEnum

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.cpp, строка 367 · function

```
UEnum * UK2Node_HttpRequest::GetVerbEnum() const
```

AST · строки 367–370

```
369 Возвращает VerbEnum ? VerbEnum.Get() : FindObjectChecked<UEnum>(nullptr, TEXT("/Script/HttpBlueprint.EHttpVerbs"))
```

<a id="sym-917222"></a>

## UK2Node_HttpRequest::SyncBodyPinType

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.cpp, строка 372 · function

```
void UK2Node_HttpRequest::SyncBodyPinType(UEdGraphPin * const Pin) const
```

AST · строки 372–416

```
375 Если (!Pin)
377   Завершает вызов без значения
380 Объявляет — bool bBodyTypeChanged = false;
382 Если (Pin->LinkedTo.Num() == 0)
384   Если (static const FEdGraphPinType WildcardType{ UEdGraphSchema_K2::PC_Wildcard, NAME_None, nullptr, EPinContainerType::None, false, {}}; Pin->PinType != WildcardType)
393     Записывает в Pin->PinType значение WildcardType
394     Записывает в bBodyTypeChanged значение true
397 Иначе
399   Если (const FEdGraphPinType SourcePinType = Pin->LinkedTo[0]->PinType; Pin->PinType != SourcePinType)
402     Записывает в Pin->PinType значение SourcePinType
403     Записывает в bBodyTypeChanged значение true
407 Если (bBodyTypeChanged)
409   Вызывает GetGraph()->NotifyNodeChanged(this)
410   Если (UBlueprint* const BP = GetBlueprint(); !BP->bBeingCompiled)
412     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(BP)
413     Вызывает BP->BroadcastChanged()
```

<a id="sym-917223"></a>

## UK2Node_HttpRequest::GetVerbPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.cpp, строка 418 · function

```
UEdGraphPin * UK2Node_HttpRequest::GetVerbPin() const
```

AST · строки 418–423

```
420 Объявляет — UEdGraphPin* Pin = FindPinChecked(HttpRequestLiterals::VerbPinName);
421 Вызывает check(Pin->Direction == EGPD_Input)
422 Возвращает Pin
```

<a id="sym-917224"></a>

## UK2Node_HttpRequest::GetOutBodyPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.cpp, строка 425 · function

```
UEdGraphPin * UK2Node_HttpRequest::GetOutBodyPin() const
```

AST · строки 425–430

```
427 Объявляет — UEdGraphPin* Pin = FindPinChecked(HttpRequestLiterals::OutputBodyPinName);
428 Вызывает check(Pin->Direction == EGPD_Output)
429 Возвращает Pin
```

<a id="sym-917225"></a>

## UK2Node_HttpRequest::GetBodyPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.cpp, строка 432 · function

```
UEdGraphPin * UK2Node_HttpRequest::GetBodyPin() const
```

AST · строки 432–438

```
435 Объявляет — UEdGraphPin* Pin = FindPin(HttpRequestLiterals::BodyPinName);
436 Вызывает check(Pin ? Pin->Direction == EGPD_Input : true)
437 Возвращает Pin
```

<a id="sym-917226"></a>

## UK2Node_HttpRequest::GetHeaderPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.cpp, строка 440 · function

```
UEdGraphPin * UK2Node_HttpRequest::GetHeaderPin() const
```

AST · строки 440–445

```
442 Объявляет — UEdGraphPin* Pin = FindPinChecked(HttpRequestLiterals::HeaderPinName);
443 Вызывает check(Pin->Direction == EGPD_Input)
444 Возвращает Pin
```

<a id="sym-917227"></a>

## UK2Node_HttpRequest::GetOutHeaderPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.cpp, строка 447 · function

```
UEdGraphPin * UK2Node_HttpRequest::GetOutHeaderPin() const
```

AST · строки 447–452

```
449 Объявляет — UEdGraphPin* Pin = FindPinChecked(HttpRequestLiterals::OutHeaderPinName);
450 Вызывает check(Pin->Direction == EGPD_Output)
451 Возвращает Pin
```

<a id="sym-917228"></a>

## UK2Node_HttpRequest::GetUrlPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.cpp, строка 454 · function

```
UEdGraphPin * UK2Node_HttpRequest::GetUrlPin() const
```

AST · строки 454–459

```
456 Объявляет — UEdGraphPin* Pin = FindPinChecked(HttpRequestLiterals::UrlPinName);
457 Вызывает check(Pin->Direction == EGPD_Input)
458 Возвращает Pin
```

<a id="sym-917229"></a>

## UK2Node_HttpRequest::GetSuccessPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.cpp, строка 461 · function

```
UEdGraphPin * UK2Node_HttpRequest::GetSuccessPin() const
```

AST · строки 461–466

```
463 Объявляет — UEdGraphPin* Pin = FindPinChecked(HttpRequestLiterals::SuccessPinName);
464 Вызывает check(Pin->Direction == EGPD_Output)
465 Возвращает Pin
```

<a id="sym-917230"></a>

## UK2Node_HttpRequest::GetErrorPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.cpp, строка 468 · function

```
UEdGraphPin * UK2Node_HttpRequest::GetErrorPin() const
```

AST · строки 468–473

```
470 Объявляет — UEdGraphPin* Pin = FindPinChecked(HttpRequestLiterals::ErrorPinName);
471 Вызывает check(Pin->Direction == EGPD_Output)
472 Возвращает Pin
```

<a id="sym-917231"></a>

## UK2Node_HttpRequest::UK2Node_HttpRequest

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 17 · prototype

```
UK2Node_HttpRequest::UK2Node_HttpRequest(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0918.md#sym-917205)

<a id="sym-917232"></a>

## UK2Node_HttpRequest::AllocateDefaultPins

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 20 · prototype

```
void UK2Node_HttpRequest::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0918.md#sym-917206)

Комментарий исходника

```
Begin UEdGraphNode Interface
```

<a id="sym-917233"></a>

## UK2Node_HttpRequest::GetTooltipText

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 21 · prototype

```
FText UK2Node_HttpRequest::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917207)

<a id="sym-917234"></a>

## UK2Node_HttpRequest::GetNodeTitle

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 22 · prototype

```
FText UK2Node_HttpRequest::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917208)

<a id="sym-917235"></a>

## UK2Node_HttpRequest::IsCompatibleWithGraph

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 23 · prototype

```
bool UK2Node_HttpRequest::IsCompatibleWithGraph(const UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917209)

<a id="sym-917236"></a>

## UK2Node_HttpRequest::PinConnectionListChanged

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 24 · prototype

```
void UK2Node_HttpRequest::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0918.md#sym-917210)

<a id="sym-917237"></a>

## UK2Node_HttpRequest::PinDefaultValueChanged

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 25 · prototype

```
void UK2Node_HttpRequest::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0918.md#sym-917211)

<a id="sym-917238"></a>

## UK2Node_HttpRequest::PinTypeChanged

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 26 · prototype

```
void UK2Node_HttpRequest::PinTypeChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0918.md#sym-917212)

<a id="sym-917239"></a>

## UK2Node_HttpRequest::ExpandNode

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 30 · prototype

```
void UK2Node_HttpRequest::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0918.md#sym-917213)

Комментарий исходника

```
Begin UK2Node Interface
```

<a id="sym-917240"></a>

## UK2Node_HttpRequest::ReconstructNode

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 31 · prototype

```
void UK2Node_HttpRequest::ReconstructNode()
```

[Разбор связанной реализации](symbols-0918.md#sym-917214)

<a id="sym-917241"></a>

## UK2Node_HttpRequest::GetCornerIcon

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 32 · prototype

```
FName UK2Node_HttpRequest::GetCornerIcon() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917215)

<a id="sym-917242"></a>

## UK2Node_HttpRequest::GetMenuActions

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 33 · prototype

```
void UK2Node_HttpRequest::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917216)

<a id="sym-917243"></a>

## UK2Node_HttpRequest::NodeCausesStructuralBlueprintChange

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 34 · function

```
bool UK2Node_HttpRequest::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-917244"></a>

## UK2Node_HttpRequest::GetMenuCategory

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 35 · prototype

```
FText UK2Node_HttpRequest::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917217)

<a id="sym-917245"></a>

## UK2Node_HttpRequest::IsConnectionDisallowed

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 36 · prototype

```
bool UK2Node_HttpRequest::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917218)

<a id="sym-917246"></a>

## UK2Node_HttpRequest::SetPinToolTip

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 40 · prototype

```
void UK2Node_HttpRequest::SetPinToolTip(UEdGraphPin * const & InPin,const FText & ToolTip) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917219)

<a id="sym-917247"></a>

## UK2Node_HttpRequest::HandleBodyInputPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 42 · prototype

```
void UK2Node_HttpRequest::HandleBodyInputPin()
```

[Разбор связанной реализации](symbols-0918.md#sym-917220)

<a id="sym-917248"></a>

## UK2Node_HttpRequest::GetVerbEnum

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 43 · prototype

```
UEnum * UK2Node_HttpRequest::GetVerbEnum() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917221)

<a id="sym-917249"></a>

## UK2Node_HttpRequest::SyncBodyPinType

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 45 · prototype

```
void UK2Node_HttpRequest::SyncBodyPinType(UEdGraphPin * const Pin) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917222)

<a id="sym-917250"></a>

## UK2Node_HttpRequest::GetVerbPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 47 · prototype

```
UEdGraphPin * UK2Node_HttpRequest::GetVerbPin() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917223)

<a id="sym-917251"></a>

## UK2Node_HttpRequest::GetOutBodyPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 48 · prototype

```
UEdGraphPin * UK2Node_HttpRequest::GetOutBodyPin() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917224)

<a id="sym-917252"></a>

## UK2Node_HttpRequest::GetBodyPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 49 · prototype

```
UEdGraphPin * UK2Node_HttpRequest::GetBodyPin() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917225)

<a id="sym-917253"></a>

## UK2Node_HttpRequest::GetHeaderPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 50 · prototype

```
UEdGraphPin * UK2Node_HttpRequest::GetHeaderPin() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917226)

<a id="sym-917254"></a>

## UK2Node_HttpRequest::GetOutHeaderPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 51 · prototype

```
UEdGraphPin * UK2Node_HttpRequest::GetOutHeaderPin() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917227)

<a id="sym-917255"></a>

## UK2Node_HttpRequest::GetUrlPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 52 · prototype

```
UEdGraphPin * UK2Node_HttpRequest::GetUrlPin() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917228)

<a id="sym-917256"></a>

## UK2Node_HttpRequest::GetSuccessPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 53 · prototype

```
UEdGraphPin * UK2Node_HttpRequest::GetSuccessPin() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917229)

<a id="sym-917257"></a>

## UK2Node_HttpRequest::GetErrorPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_HttpRequest.h, строка 54 · prototype

```
UEdGraphPin * UK2Node_HttpRequest::GetErrorPin() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917230)

<a id="sym-917258"></a>

## UE::HttpBlueprint::Private::Pin::MakePinName

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 36 · function

```
FString UE::HttpBlueprint::Private::Pin::MakePinName(int32 PinIndex)
```

AST · строки 36–45

```
38 Объявляет — const int32 PairIndex = PinIndex / 2;
39 Если (PinIndex % 2 == 0)
41   Возвращает *FString::Printf(TEXT("%s %d"), *UE::HttpBlueprint::Private::MakeRequestHeaderGlobals::InputKeyPrefix.ToString(), PairIndex)
44 Возвращает *FString::Printf(TEXT("%s %d"), *UE::HttpBlueprint::Private::MakeRequestHeaderGlobals::InputValuePrefix.ToString(), PairIndex)
```

<a id="sym-917259"></a>

## UE::HttpBlueprint::Private::Pin::IsValidInputPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 47 · function

```
bool UE::HttpBlueprint::Private::Pin::IsValidInputPin(const UEdGraphPin * InputPin)
```

AST · строки 47–53

```
49 Возвращает InputPin && InputPin->Direction == EGPD_Input && InputPin->PinName != UE::HttpBlueprint::Private::MakeRequestHeaderGlobals::PresetPinName && InputPin->PinType.PinCategory == UEdGraphSchema_K2::PC_String
```

<a id="sym-917260"></a>

## UE::HttpBlueprint::Private::Pin::PinHasConnectionOrValue

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 56 · function

```
bool UE::HttpBlueprint::Private::Pin::PinHasConnectionOrValue(const UEdGraphPin * Pin)
```

AST · строки 56–59

```
58 Возвращает Pin->HasAnyConnections() || !Pin->DefaultValue.IsEmpty()
```

<a id="sym-917261"></a>

## UE::HttpBlueprint::Private::Pin::CopyKeyPinsIf

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 62 · function

```
TArray<UEdGraphPin * > UE::HttpBlueprint::Private::Pin::CopyKeyPinsIf(TArrayView<UEdGraphPin * > From,TUniqueFunction<bool (const UEdGraphPin *)> && PredicateFunc)
```

AST · строки 62–80

```
66 Объявляет — TArray<UEdGraphPin*> To;
67 Вызывает To.Reserve(From.Num())
69 Цикл — for (int32 Index{0}; Index < From.Num(); Index += 2)
71   Объявляет — UEdGraphPin* Pin = From[Index];
72   Если (UE::HttpBlueprint::Private::Pin::IsValidInputPin(Pin) && PredicateFunc(Pin))
75     Вызывает To.Add(Pin)
79 Возвращает To
```

<a id="sym-917262"></a>

## UE::HttpBlueprint::Private::Pin::GetValidKeyPins

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 83 · function

```
TArray<UEdGraphPin * > UE::HttpBlueprint::Private::Pin::GetValidKeyPins(TArrayView<UEdGraphPin * > Pins)
```

AST · строки 83–92

```
85 Объявляет — TArray<UEdGraphPin*> EmptyKeyPins = CopyKeyPinsIf(Pins, [](const UEdGraphPin* KeyPin) { return PinHasConnectionOrValue(KeyPin); });
91 Возвращает EmptyKeyPins
```

<a id="sym-917263"></a>

## UE::HttpBlueprint::Private::Pin::GetValidKeyPins::__anon2eb418ea0102

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 87 · function

```
UE::HttpBlueprint::Private::Pin::GetValidKeyPins::__anon2eb418ea0102(const UEdGraphPin* KeyPin)
```

Лямбда AST · строки 87–89

```
86 Захват лямбды — []
88 Возвращает PinHasConnectionOrValue(KeyPin)
```

<a id="sym-917264"></a>

## UE::HttpBlueprint::Private::FPresetPair::Private::GetPresetValueFromEnum

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 102 · function

```
FString UE::HttpBlueprint::Private::FPresetPair::Private::GetPresetValueFromEnum(const ERequestPresets & InPresetEnum)
```

AST · строки 102–112

```
104 Выбор ветви — switch (InPresetEnum)
106   Ветка ERequestPresets::Json
106     Возвращает TEXT("application/json")
107   Ветка ERequestPresets::Http
107     Возвращает TEXT("text/html")
108   Ветка ERequestPresets::Url
108     Возвращает TEXT("application/x-www-form-urlencoded")
109   Ветка ERequestPresets::Custom
109     Возвращает TEXT("")
110   Ветка default
110     Возвращает TEXT("")
```

<a id="sym-917265"></a>

## UE::HttpBlueprint::Private::FPresetPair::Public::PresetArrayToString

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 117 · function

```
FString UE::HttpBlueprint::Private::FPresetPair::Public::PresetArrayToString()
```

AST · строки 117–128

```
119 Объявляет — FString OutString = TEXT("Preset String");
120 Цикл — for (int32 Index{0}; Index < MakeRequestHeaderGlobals::Presets.Num(); Index++)
122   Записывает в OutString значение FString::Printf(TEXT("%s%s: %s"), LINE_TERMINATOR, *MakeRequestHeaderGlobals::Presets[Index].Key, *MakeRequestHeaderGlobals::Presets[Index].Value)
127 Возвращает OutString
```

<a id="sym-917266"></a>

## UE::HttpBlueprint::Private::FPresetPair::Public::GetHeaderValueForIndex

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 130 · function

```
FString UE::HttpBlueprint::Private::FPresetPair::Public::GetHeaderValueForIndex(int32 InIndex,int32 InEnumIndex)
```

AST · строки 130–143

```
132 Если (!MakeRequestHeaderGlobals::Presets.IsValidIndex(InIndex))
134   Вызывает FFrame::KismetExecutionMessage(*FString::Printf( TEXT("Preset array was not properly initialized. Can not make a request header. Index: %i -- Presets: %s"), InIndex, *PresetArrayToString()), ELogVerbosity::Error)
137   Возвращает {}
140 Объявляет — const FString& HeaderValue = MakeRequestHeaderGlobals::Presets[InIndex].Value;
141 Возвращает HeaderValue.IsEmpty() ? Private::GetPresetValueFromEnum( StaticCast<ERequestPresets>(InEnumIndex)) : HeaderValue
```

<a id="sym-917267"></a>

## UE::HttpBlueprint::Private::FPresetPair::Public::GetHeaderKeyForIndex

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 145 · function

```
FString UE::HttpBlueprint::Private::FPresetPair::Public::GetHeaderKeyForIndex(int32 InIndex)
```

AST · строки 145–156

```
147 Если (!MakeRequestHeaderGlobals::Presets.IsValidIndex(InIndex))
149   Вызывает FFrame::KismetExecutionMessage(*FString::Printf( TEXT("Preset array was not properly initialized. Can not make a request header. Index: %i -- Presets: %s"), InIndex, *PresetArrayToString()), ELogVerbosity::Error)
152   Возвращает {}
155 Возвращает MakeRequestHeaderGlobals::Presets[InIndex].Key
```

<a id="sym-917268"></a>

## UE::HttpBlueprint::Private::FPresetPair::Public::NumPresetHeaders

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 158 · function

```
int32 UE::HttpBlueprint::Private::FPresetPair::Public::NumPresetHeaders()
```

Возвращает результат MakeRequestHeaderGlobals::Presets.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает MakeRequestHeaderGlobals::Presets.Num()
```

<a id="sym-917269"></a>

## UK2Node_MakeRequestHeader::UK2Node_MakeRequestHeader

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 166 · function

```
UK2Node_MakeRequestHeader::UK2Node_MakeRequestHeader(const FObjectInitializer & ObjectInitializer)
```

AST · строки 166–179

```
167 Инициализирует — : Super(ObjectInitializer)
169 Записывает в NumInputs значение 1
170 Записывает в PresetEnum значение FindObjectChecked<UEnum>(nullptr, TEXT("/Script/HttpBlueprint.ERequestPresets"))
172 Записывает в UE::HttpBlueprint::Private::MakeRequestHeaderGlobals::Presets значение { { TTuple<FString, FString>("Content-Type", "") }, { TTuple<FString, FString>("Accepts", "") }, { TTuple<FString, FString>("User-Agent", "X-UnrealEngine-Agent") }, { TTuple<FString, FString>("Accept-Encoding", "identity") }, }
```

<a id="sym-917270"></a>

## UK2Node_MakeRequestHeader::ReallocatePinsDuringReconstruction

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 181 · function

```
void UK2Node_MakeRequestHeader::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

AST · строки 181–187

```
184 Записывает в NumInputs значение FMath::Max(1, (OldPins.Num() - 2) / 2)
186 Вызывает Super::ReallocatePinsDuringReconstruction(OldPins)
```

<a id="sym-917271"></a>

## UK2Node_MakeRequestHeader::AllocateDefaultPins

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 189 · function

```
void UK2Node_MakeRequestHeader::AllocateDefaultPins()
```

AST · строки 189–214

```
191 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Struct, FHttpHeader::StaticStruct(), UE::HttpBlueprint::Private::MakeRequestHeaderGlobals::OutputPinName)
193 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
194 Объявляет — UEdGraphPin* PresetPin = CreatePin( EGPD_Input, UEdGraphSchema_K2::PC_Byte, PresetEnum.Get(), UE::HttpBlueprint::Private::MakeRequestHeaderGlobals::PresetPinName);
199 Вызывает Schema->SetPinDefaultValueAtConstruction(PresetPin, PresetEnum->GetNameStringByIndex(PresetEnumIndex))
202 Цикл — for (int32 InputIndex = 0; InputIndex < NumInputs; ++InputIndex)
204   Объявляет — FString KeyPinName = UE::HttpBlueprint::Private::Pin::MakePinName(InputIndex * 2);
205   Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_String,*KeyPinName)
207   Объявляет — FString ValuePinName = UE::HttpBlueprint::Private::Pin::MakePinName(InputIndex * 2 + 1);
208   Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_String, *ValuePinName)
211 Вызывает SyncPinNames()
213 Вызывает ConstructDefaultPinsForPreset()
```

<a id="sym-917272"></a>

## UK2Node_MakeRequestHeader::GetNodeTitle

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 216 · function

```
FText UK2Node_MakeRequestHeader::GetNodeTitle(ENodeTitleType::Type Title) const
```

Возвращает результат LOCTEXT с аргументами "MakeRequestHeader_Title", "Make Request Header". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает LOCTEXT("MakeRequestHeader_Title", "Make Request Header")
```

<a id="sym-917273"></a>

## UK2Node_MakeRequestHeader::GetTooltipText

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 221 · function

```
FText UK2Node_MakeRequestHeader::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "MakeRequestHeader_Tooltip", "Creates a Header object that can be used to send Http Requests". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает LOCTEXT("MakeRequestHeader_Tooltip", "Creates a Header object that can be used to send Http Requests")
```

<a id="sym-917274"></a>

## UK2Node_MakeRequestHeader::PinDefaultValueChanged

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 226 · function

```
void UK2Node_MakeRequestHeader::PinDefaultValueChanged(UEdGraphPin * Pin)
```

AST · строки 226–235

```
228 Вызывает Super::PinDefaultValueChanged(Pin)
230 Если (Pin->Direction == EGPD_Input && Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Byte)
233   Вызывает ConstructDefaultPinsForPreset()
```

<a id="sym-917275"></a>

## UK2Node_MakeRequestHeader::GetNodeContextMenuActions

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 237 · function

```
void UK2Node_MakeRequestHeader::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 237–268

```
239 Вызывает Super::GetNodeContextMenuActions(Menu, Context)
241 Если (!Context->bIsDebugging)
243   Объявляет — FToolMenuSection& Section = Menu->AddSection("K2Node_MakeRequestHeader", LOCTEXT("MakeRequestHeader_ContextMenu", "Make Request Header"));
245   Если (Context->Pin)
247     Если (Context->Pin->Direction == EGPD_Input && !Context->Pin->ParentPin)
249       Вызывает Section.AddMenuEntry("RemovePin", LOCTEXT("MakeRequestHeader_RemovePin", "Remove header pin"), LOCTEXT("MakeRequestHeader_RemovePin_Tooltip", "Remove this header element pin"), FSlateIcon(), FUIAction(FExecuteAction::CreateUObject( const_cast<UK2Node_MakeRequestHeader*>(this), &UK2Node_MakeRequestHeader::RemoveInputPin, const_cast<UEdGraphPin*>(Context->Pin))))
258   Иначе
260     Вызывает Section.AddMenuEntry("AddPin", LOCTEXT("MakeRequestHeader_AddPin", "Add header pin"), LOCTEXT("MakeRequestHeader_AddPin_Tooltip", "Add another header pin"), FSlateIcon(), FUIAction(FExecuteAction::CreateUObject( const_cast<UK2Node_MakeRequestHeader*>(this), &UK2Node_MakeRequestHeader::AddInputPin)))
```

<a id="sym-917276"></a>

## UK2Node_MakeRequestHeader::ExpandNode

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 270 · function

```
void UK2Node_MakeRequestHeader::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 270–353

```
272 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
274 Объявляет — const UEdGraphSchema_K2* Schema = CompilerContext.GetSchema();
276 Объявляет — const FName& FunctionName = GET_FUNCTION_NAME_CHECKED(UHttpBlueprintFunctionLibrary, MakeRequestHeader);
277 Объявляет — UClass* FunctionClass = UHttpBlueprintFunctionLibrary::StaticClass();
279 Объявляет — UK2Node_CallFunction* CallFunctionNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
280 Вызывает CallFunctionNode->FunctionReference.SetExternalMember(FunctionName, FunctionClass)
281 Вызывает CallFunctionNode->AllocateDefaultPins()
282 Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(CallFunctionNode, this)
284 Объявляет — UK2Node_MakeMap* MakeMapNode = CompilerContext.SpawnIntermediateNode<UK2Node_MakeMap>(this, SourceGraph);
285 Вызывает MakeMapNode->AllocateDefaultPins()
286 Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(MakeMapNode, this)
288 Объявляет — UEdGraphPin* MapOutPin = MakeMapNode->GetOutputPin();
290 Объявляет — UEdGraphPin* CallFunctionInputPin = CallFunctionNode->FindPinChecked(TEXT("Headers"));
291 Вызывает MapOutPin->MakeLinkTo(CallFunctionInputPin)
292 Вызывает MakeMapNode->PinConnectionListChanged(MapOutPin)
294 Объявляет — const bool bIsUserSpecifiedHeader = PresetEnumIndex == StaticCast<int32>(ERequestPresets::Custom);
295 Если (bIsUserSpecifiedHeader)
297   Объявляет — TArray<UEdGraphPin*> ValidKeyPins = UE::HttpBlueprint::Private::Pin::GetValidKeyPins(Pins);
301   Цикл — for (int32 Index{0}; Index < ValidKeyPins.Num(); ++Index)
303     Вызывает MakeMapNode->AddInputPin()
306   Цикл — for (int32 Index{0}; Index < ValidKeyPins.Num(); ++Index)
308     Объявляет — UEdGraphPin* KeyPin = ValidKeyPins[Index];
309     Объявляет — const int32 KeyPinIndex = GetPinIndex(KeyPin);
311     Объявляет — const int32 MapKeyPinIndex = Index * 2;
313     Объявляет — UEdGraphPin* MapKeyPin = MakeMapNode->FindPinChecked(MakeMapNode->GetPinName(MapKeyPinIndex));
314     Записывает в MapKeyPin->PinType значение KeyPin->PinType
315     Вызывает CompilerContext.MovePinLinksToIntermediate(*KeyPin, *MapKeyPin)
317     Объявляет — UEdGraphPin* ValuePin = GetPinAt(KeyPinIndex + 1);
319     Объявляет — UEdGraphPin* MapValuePin = MakeMapNode->FindPinChecked(MakeMapNode->GetPinName(MapKeyPinIndex + 1));
320     Записывает в MapValuePin->PinType значение ValuePin->PinType
321     Вызывает CompilerContext.MovePinLinksToIntermediate(*ValuePin, *MapValuePin)
324 Иначе
327   Цикл — for (int32 Index{0}; Index < UE::HttpBlueprint::Private::FPresetPair::NumPresetHeaders() - 1; Index++)
329     Вызывает MakeMapNode->AddInputPin()
332   Объявляет — TArray<UEdGraphPin*> KeyPins, ValuePins;
333   Вызывает MakeMapNode->GetKeyAndValuePins(KeyPins, ValuePins)
334   Цикл — for (int32 Index{0}; Index < KeyPins.Num(); Index++)
336     Объявляет — UEdGraphPin* KeyPin = KeyPins[Index];
337     Объявляет — UEdGraphPin* ValuePin = ValuePins[Index];
339     Вызывает Schema->TrySetDefaultValue(*KeyPin, UE::HttpBlueprint::Private::FPresetPair::GetHeaderKeyForIndex(Index))
340     Вызывает Schema->TrySetDefaultValue(*ValuePin, UE::HttpBlueprint::Private::FPresetPair::GetHeaderValueForIndex(Index, PresetEnumIndex))
344 Если (UEdGraphPin* OutputPin = FindPin(UE::HttpBlueprint::Private::MakeRequestHeaderGlobals::OutputPinName))
346   Если (UEdGraphPin* HeaderOutputPin = CallFunctionNode->FindPin(TEXT("OutHeader")))
348     Вызывает CompilerContext.MovePinLinksToIntermediate(*OutputPin, *HeaderOutputPin)
352 Вызывает BreakAllNodeLinks()
```

<a id="sym-917277"></a>

## UK2Node_MakeRequestHeader::GetMenuActions

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 355 · function

```
void UK2Node_MakeRequestHeader::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 355–365

```
357 Если (const UClass* ActionKey = GetClass(); ActionRegistrar.IsOpenForRegistration(ActionKey))
360   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
361   Вызывает checkf(NodeSpawner != nullptr, TEXT("Node spawner failed to create a valid Node"))
363   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-917278"></a>

## UK2Node_MakeRequestHeader::GetMenuCategory

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 367 · function

```
FText UK2Node_MakeRequestHeader::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "MakeRequestHeader_Category", "Http". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–370

```
369 Возвращает LOCTEXT("MakeRequestHeader_Category", "Http")
```

<a id="sym-917279"></a>

## UK2Node_MakeRequestHeader::NodeCausesStructuralBlueprintChange

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 372 · function

```
bool UK2Node_MakeRequestHeader::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 372–375

```
374 Возвращает true
```

<a id="sym-917280"></a>

## UK2Node_MakeRequestHeader::IsNodePure

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 377 · function

```
bool UK2Node_MakeRequestHeader::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 377–380

```
379 Возвращает true
```

<a id="sym-917281"></a>

## UK2Node_MakeRequestHeader::GetOutputPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 382 · function

```
UEdGraphPin * UK2Node_MakeRequestHeader::GetOutputPin() const
```

Возвращает результат FindPinChecked с аргументами UE::HttpBlueprint::Private::MakeRequestHeaderGlobals::OutputPinName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает FindPinChecked(UE::HttpBlueprint::Private::MakeRequestHeaderGlobals::OutputPinName)
```

<a id="sym-917282"></a>

## UK2Node_MakeRequestHeader::ConstructDefaultPinsForPreset

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 387 · function

```
void UK2Node_MakeRequestHeader::ConstructDefaultPinsForPreset()
```

AST · строки 387–463

```
389 Объявляет — const UEdGraphPin* PresetPin = FindPinChecked(UE::HttpBlueprint::Private::MakeRequestHeaderGlobals::PresetPinName);
390 Если (const int32 EnumIndex = PresetEnum->GetIndexByName(*PresetPin->DefaultValue); EnumIndex != INDEX_NONE)
393   Записывает в PresetEnumIndex значение EnumIndex
394   Если (PresetEnumIndex == StaticCast<int32>(ERequestPresets::Custom))
396     Если (OptionalPins.Num() > 0)
398       Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
399       Перебор — for (const FOptionalPin& OptionalPin : OptionalPins)
401         Объявляет — UEdGraphPin* ExistingOrNewPin = FindPin(OptionalPin.PinName);
402         Если (!ExistingOrNewPin)
404           Записывает в ExistingOrNewPin значение CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_String, OptionalPin.PinName)
407         Если (UEdGraphPin* LinkedToPin = OptionalPin.LinkedTo.Get())
409           Вызывает ExistingOrNewPin->MakeLinkTo(LinkedToPin)
412         Вызывает Schema->SetPinDefaultValueAtConstruction(ExistingOrNewPin, OptionalPin.PinDefaultValue)
414       Записывает в NumInputs значение (Pins.Num() - 2) / 2
415       Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
418   Иначе
422     Вызывает OptionalPins.Empty(Pins.Num() - 2)
423     Цикл — for (int32 Index{2}; Index < Pins.Num(); ++Index)
425       Объявляет — UEdGraphPin* PinToRemove = Pins.IsValidIndex(Index) ? Pins[Index] : nullptr;
426       Если (PinToRemove == nullptr)
428         Вызывает UE_LOGF(LogHttpBlueprintEditor, Warning, "Pin was invalid")
429         Выходит из ближайшего цикла или switch — break;
432       Объявляет — FScopedTransaction Transaction(LOCTEXT("RemovePinTx", "RemovePin"));
433       Вызывает Modify()
435       Объявляет — FOptionalPin NewOptionalPin = MakeOptionalPin(PinToRemove);
436       Вызывает OptionalPins.Add(NewOptionalPin)
438       Объявляет — TFunction<void(UEdGraphPin*)> RemovePinLambda = [this, &RemovePinLambda](UEdGraphPin* PinToRemove)->void { check(PinToRemove); for (int32 SubPinIndex = PinToRemove->SubPins.Num() - 1; SubPinIndex >= 0; --SubPinIndex) { RemovePinLambda(PinToRemove->SubPins[SubPinIndex]); } int32 PinRemovalIndex = INDEX_NONE; if (Pins.Find(PinToRemove, PinRemovalIndex)) { Pins.RemoveAt(PinRemovalIndex); PinToRemove->MarkAsGarbage(); } };
454       Вызывает RemovePinLambda(PinToRemove)
455       Вызывает PinConnectionListChanged(PinToRemove)
456       Операция — --Index
459     Записывает в NumInputs значение 0
460     Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
```

<a id="sym-917283"></a>

## UK2Node_MakeRequestHeader::ConstructDefaultPinsForPreset::__anon2eb418ea0202

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 439 · function

```
void UK2Node_MakeRequestHeader::ConstructDefaultPinsForPreset::__anon2eb418ea0202(UEdGraphPin* PinToRemove)
```

Лямбда AST · строки 439–452

```
438 Захват лямбды — [this, &RemovePinLambda]
440 Вызывает check(PinToRemove)
441 Цикл — for (int32 SubPinIndex = PinToRemove->SubPins.Num() - 1; SubPinIndex >= 0; --SubPinIndex)
443   Вызывает RemovePinLambda(PinToRemove->SubPins[SubPinIndex])
446 Объявляет — int32 PinRemovalIndex = INDEX_NONE;
447 Если (Pins.Find(PinToRemove, PinRemovalIndex))
449   Вызывает Pins.RemoveAt(PinRemovalIndex)
450   Вызывает PinToRemove->MarkAsGarbage()
```

<a id="sym-917284"></a>

## UK2Node_MakeRequestHeader::CanAddPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 465 · function

```
bool UK2Node_MakeRequestHeader::CanAddPin() const
```

AST · строки 465–468

```
467 Возвращает StaticCast<ERequestPresets>(PresetEnumIndex) == ERequestPresets::Custom
```

<a id="sym-917285"></a>

## UK2Node_MakeRequestHeader::CanRemovePin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 470 · function

```
bool UK2Node_MakeRequestHeader::CanRemovePin(const UEdGraphPin * Pin) const
```

AST · строки 470–475

```
472 Возвращает StaticCast<ERequestPresets>(PresetEnumIndex) == ERequestPresets::Custom && Pin->Direction == EGPD_Input && Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_String
```

<a id="sym-917286"></a>

## UK2Node_MakeRequestHeader::AddInputPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 477 · function

```
void UK2Node_MakeRequestHeader::AddInputPin()
```

AST · строки 477–496

```
479 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddPinTx", "Add Pin"));
480 Вызывает Modify()
482 Операция — ++NumInputs
483 Объявляет — const FString KeyPinName = UE::HttpBlueprint::Private::Pin::MakePinName((NumInputs - 1) * 2);
484 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_String, *FString::Printf(TEXT("%s"), *KeyPinName))
487 Объявляет — const FString ValuePinName = UE::HttpBlueprint::Private::Pin::MakePinName((NumInputs - 1) * 2 + 1);
488 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_String, *FString::Printf(TEXT("%s"), *ValuePinName))
491 Если (!GetBlueprint()->bBeingCompiled)
493   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
494   Вызывает GetGraph()->NotifyNodeChanged(this)
```

<a id="sym-917287"></a>

## UK2Node_MakeRequestHeader::RemoveInputPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 498 · function

```
void UK2Node_MakeRequestHeader::RemoveInputPin(UEdGraphPin * Pin)
```

AST · строки 498–512

```
500 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemovePinTx", "RemovePin"));
501 Вызывает Modify()
503 Вызывает ForEachInputPin(Pins, [this](UEdGraphPin* Pin, const int32& PinIndex) { Pins.RemoveAt(PinIndex); Pin->MarkAsGarbage(); --NumInputs; })
510 Вызывает SyncPinNames()
511 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
```

<a id="sym-917288"></a>

## UK2Node_MakeRequestHeader::RemoveInputPin::__anon2eb418ea0302

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 504 · function

```
UK2Node_MakeRequestHeader::RemoveInputPin::__anon2eb418ea0302(UEdGraphPin* Pin, const int32& PinIndex)
```

Лямбда AST · строки 504–508

```
503 Захват лямбды — [this]
505 Вызывает Pins.RemoveAt(PinIndex)
506 Вызывает Pin->MarkAsGarbage()
507 Операция — --NumInputs
```

<a id="sym-917289"></a>

## UK2Node_MakeRequestHeader::ForEachInputPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 514 · function

```
void UK2Node_MakeRequestHeader::ForEachInputPin(TArrayView<UEdGraphPin * > InPins,TUniqueFunction<void (UEdGraphPin *,int32)> && PinFunc)
```

AST · строки 514–583

```
518 Объявляет — TFunction<bool(UEdGraphPin*)> ForEachPinLambda = [this, &ForEachPinLambda, &PinFunc](UEdGraphPin* PinToAffect) { check(PinToAffect); for (int32 SubPinIndex = PinToAffect->SubPins.Num() - 1; SubPinIndex >= 0; --SubPinIndex) { ForEachPinLambda(PinToAffect->SubPins[SubPinIndex]); } int32 PinIndex = INDEX_NONE; if (Pins.Find(PinToAffect, PinIndex)) { PinFunc(PinToAffect, PinIndex); return true; } return false; };
537 Перебор — for (UEdGraphPin*& Pin : InPins)
539   Если (!Pin)
541     Переходит к следующей итерации — continue;
544   Если (Pin->Direction != EEdGraphPinDirection::EGPD_Input)
546     Переходит к следующей итерации — continue;
549   Если (!Pins.Contains(Pin))
551     Вызывает UE_LOGF(LogHttpBlueprintEditor, Warning, "Pin %ls wasn't valid.", *Pin->GetName())
552     Переходит к следующей итерации — continue;
555   Объявляет — TArray<UEdGraphPin*> KeyPins;
556   Объявляет — TArray<UEdGraphPin*> ValuePins;
557   Вызывает GetKeyAndValuePins(Pins, KeyPins, ValuePins)
559   Объявляет — int32 KVPPinIndex = INDEX_NONE;
562   Если (ValuePins.Find(Pin, KVPPinIndex))
564     Вызывает ForEachPinLambda(KeyPins[KVPPinIndex])
567   Иначе
569     Вызывает verify(KeyPins.Find(Pin, KVPPinIndex))
570     Вызывает ForEachPinLambda(ValuePins[KVPPinIndex])
574   Если (ForEachPinLambda(Pin))
576     Вызывает PinConnectionListChanged(Pin)
578   Иначе
580     Вызывает UE_LOGF(LogHttpBlueprintEditor, Warning, "Pin %ls wasn't affected.", *Pin->GetName())
```

<a id="sym-917290"></a>

## UK2Node_MakeRequestHeader::ForEachInputPin::__anon2eb418ea0402

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 519 · function

```
UK2Node_MakeRequestHeader::ForEachInputPin::__anon2eb418ea0402(UEdGraphPin* PinToAffect)
```

Лямбда AST · строки 519–535

```
518 Захват лямбды — [this, &ForEachPinLambda, &PinFunc]
520 Вызывает check(PinToAffect)
522 Цикл — for (int32 SubPinIndex = PinToAffect->SubPins.Num() - 1; SubPinIndex >= 0; --SubPinIndex)
524   Вызывает ForEachPinLambda(PinToAffect->SubPins[SubPinIndex])
527 Объявляет — int32 PinIndex = INDEX_NONE;
528 Если (Pins.Find(PinToAffect, PinIndex))
530   Вызывает PinFunc(PinToAffect, PinIndex)
531   Возвращает true
534 Возвращает false
```

<a id="sym-917291"></a>

## UK2Node_MakeRequestHeader::MakeOptionalPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 585 · function

```
FOptionalPin UK2Node_MakeRequestHeader::MakeOptionalPin(UEdGraphPin * InPinToCopy)
```

AST · строки 585–596

```
587 Объявляет — FOptionalPin NewOptionalPin;
588 Если (!InPinToCopy->LinkedTo.IsEmpty())
590   Записывает в NewOptionalPin.LinkedTo значение InPinToCopy->LinkedTo[0]
593 Записывает в NewOptionalPin.PinName значение InPinToCopy->PinName
594 Записывает в NewOptionalPin.PinDefaultValue значение InPinToCopy->DefaultValue
595 Возвращает NewOptionalPin
```

<a id="sym-917292"></a>

## UK2Node_MakeRequestHeader::SyncPinNames

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 598 · function

```
void UK2Node_MakeRequestHeader::SyncPinNames()
```

AST · строки 598–635

```
600 Объявляет — int32 CurrentNumParentPins = 0;
601 Цикл — for (int32 PinIndex = 0; PinIndex < Pins.Num(); ++PinIndex)
603   Объявляет — UEdGraphPin*& CurrentPin = Pins[PinIndex];
604   Если (CurrentPin->ParentPin == nullptr && UE::HttpBlueprint::Private::Pin::IsValidInputPin(Pins[PinIndex]))
607     Объявляет — const FName OldName = CurrentPin->PinName;
608     Объявляет — const FString ElementName = UE::HttpBlueprint::Private::Pin::MakePinName(CurrentNumParentPins++);
610     Вызывает CurrentPin->Modify()
611     Записывает в CurrentPin->PinName значение FName(ElementName)
613     Если (CurrentPin->SubPins.Num() > 0)
615       Объявляет — const FString OldNameStr = OldName.ToString();
616       Объявляет — const FString ElementNameStr = ElementName;
617       Объявляет — FString OldFriendlyName = OldNameStr;
618       Объявляет — FString ElementFriendlyName = ElementNameStr;
620       Вызывает OldFriendlyName.InsertAt(1, " ")
621       Вызывает ElementFriendlyName.InsertAt(1, " ")
623       Перебор — for (UEdGraphPin* SubPin : CurrentPin->SubPins)
625         Объявляет — FString SubPinFriendlyName = SubPin->PinFriendlyName.ToString();
626         Вызывает SubPinFriendlyName.ReplaceInline(*OldFriendlyName, *ElementFriendlyName)
628         Вызывает SubPin->Modify()
629         Записывает в SubPin->PinName значение *SubPin->PinName.ToString().Replace(*OldNameStr, *ElementNameStr)
630         Записывает в SubPin->PinFriendlyName значение FText::FromString(SubPinFriendlyName)
```

<a id="sym-917293"></a>

## UK2Node_MakeRequestHeader::GetKeyAndValuePins

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.cpp, строка 637 · function

```
void UK2Node_MakeRequestHeader::GetKeyAndValuePins(TArrayView<UEdGraphPin * > InPins,TArray<UEdGraphPin * > & KeyPins,TArray<UEdGraphPin * > & ValuePins) const
```

AST · строки 637–665

```
639 Вызывает KeyPins.Reserve(InPins.Num())
640 Вызывает ValuePins.Reserve(InPins.Num())
643 Объявляет — UEdGraphPin* LastPin = nullptr;
646 Цикл — for (int32 PinIndex = 2; PinIndex < InPins.Num(); ++PinIndex)
648   Объявляет — UEdGraphPin* CurrentPin = InPins[PinIndex];
649   Если (CurrentPin->Direction == EGPD_Input && CurrentPin->ParentPin == nullptr)
652     Если (PinIndex % 2 == 0)
654       Записывает в LastPin значение CurrentPin
656     Иначе
658       Вызывает KeyPins.Add(LastPin)
659       Вызывает ValuePins.Add(CurrentPin)
664 Вызывает check(KeyPins.Num() == ValuePins.Num())
```

<a id="sym-917294"></a>

## UK2Node_MakeRequestHeader::UK2Node_MakeRequestHeader

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.h, строка 44 · prototype

```
UK2Node_MakeRequestHeader::UK2Node_MakeRequestHeader(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0918.md#sym-917269)

<a id="sym-917295"></a>

## UK2Node_MakeRequestHeader::ReallocatePinsDuringReconstruction

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.h, строка 47 · prototype

```
void UK2Node_MakeRequestHeader::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-0918.md#sym-917270)

Комментарий исходника

```
Begin UEdGraphNode Interface
```

<a id="sym-917296"></a>

## UK2Node_MakeRequestHeader::AllocateDefaultPins

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.h, строка 48 · prototype

```
void UK2Node_MakeRequestHeader::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0918.md#sym-917271)

<a id="sym-917297"></a>

## UK2Node_MakeRequestHeader::GetNodeTitle

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.h, строка 49 · prototype

```
FText UK2Node_MakeRequestHeader::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917272)

<a id="sym-917298"></a>

## UK2Node_MakeRequestHeader::GetTooltipText

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.h, строка 50 · prototype

```
FText UK2Node_MakeRequestHeader::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917273)

<a id="sym-917299"></a>

## UK2Node_MakeRequestHeader::PinDefaultValueChanged

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.h, строка 51 · prototype

```
void UK2Node_MakeRequestHeader::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0918.md#sym-917274)

<a id="sym-917300"></a>

## UK2Node_MakeRequestHeader::GetNodeContextMenuActions

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.h, строка 55 · prototype

```
void UK2Node_MakeRequestHeader::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917275)

Комментарий исходника

```
Begin UK2Node Interface
```

<a id="sym-917301"></a>

## UK2Node_MakeRequestHeader::ExpandNode

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.h, строка 56 · prototype

```
void UK2Node_MakeRequestHeader::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0918.md#sym-917276)

<a id="sym-917302"></a>

## UK2Node_MakeRequestHeader::GetMenuActions

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.h, строка 57 · prototype

```
void UK2Node_MakeRequestHeader::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917277)

<a id="sym-917303"></a>

## UK2Node_MakeRequestHeader::GetMenuCategory

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.h, строка 58 · prototype

```
FText UK2Node_MakeRequestHeader::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917278)

<a id="sym-917304"></a>

## UK2Node_MakeRequestHeader::NodeCausesStructuralBlueprintChange

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.h, строка 59 · prototype

```
bool UK2Node_MakeRequestHeader::NodeCausesStructuralBlueprintChange() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917279)

<a id="sym-917305"></a>

## UK2Node_MakeRequestHeader::IsNodePure

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.h, строка 60 · prototype

```
bool UK2Node_MakeRequestHeader::IsNodePure() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917280)

<a id="sym-917306"></a>

## UK2Node_MakeRequestHeader::CanAddPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.h, строка 64 · prototype

```
bool UK2Node_MakeRequestHeader::CanAddPin() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917284)

Комментарий исходника

```
Begin IK2Node_AddPinInterface
```

<a id="sym-917307"></a>

## UK2Node_MakeRequestHeader::CanRemovePin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.h, строка 65 · prototype

```
bool UK2Node_MakeRequestHeader::CanRemovePin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917285)

<a id="sym-917308"></a>

## UK2Node_MakeRequestHeader::AddInputPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.h, строка 66 · prototype

```
void UK2Node_MakeRequestHeader::AddInputPin()
```

[Разбор связанной реализации](symbols-0918.md#sym-917286)

<a id="sym-917309"></a>

## UK2Node_MakeRequestHeader::RemoveInputPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.h, строка 67 · prototype

```
void UK2Node_MakeRequestHeader::RemoveInputPin(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0918.md#sym-917287)

<a id="sym-917310"></a>

## UK2Node_MakeRequestHeader::GetOutputPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.h, строка 71 · prototype

```
UEdGraphPin * UK2Node_MakeRequestHeader::GetOutputPin() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917281)

Комментарий исходника

```
Returns the singular output pin containing the created http header.
```

<a id="sym-917311"></a>

## UK2Node_MakeRequestHeader::ConstructDefaultPinsForPreset

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.h, строка 75 · prototype

```
void UK2Node_MakeRequestHeader::ConstructDefaultPinsForPreset()
```

[Разбор связанной реализации](symbols-0918.md#sym-917282)

Комментарий исходника

```
Creates the default pin layout for the currently selected preset.
```

<a id="sym-917312"></a>

## UK2Node_MakeRequestHeader::SyncPinNames

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.h, строка 78 · prototype

```
void UK2Node_MakeRequestHeader::SyncPinNames()
```

[Разбор связанной реализации](symbols-0918.md#sym-917292)

Комментарий исходника

```
Updates the pin names according to their type and input index.
```

<a id="sym-917313"></a>

## UK2Node_MakeRequestHeader::GetKeyAndValuePins

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.h, строка 81 · prototype

```
void UK2Node_MakeRequestHeader::GetKeyAndValuePins(TArrayView<UEdGraphPin * > InPins,TArray<UEdGraphPin * > & KeyPins,TArray<UEdGraphPin * > & ValuePins) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917293)

Комментарий исходника

```
Separates and returns the Key and Value pins corresponding to each input Key/Value pair.
```

<a id="sym-917314"></a>

## UK2Node_MakeRequestHeader::ForEachInputPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.h, строка 84 · prototype

```
void UK2Node_MakeRequestHeader::ForEachInputPin(TArrayView<UEdGraphPin * > InPins,TUniqueFunction<void (UEdGraphPin *,int32)> && PinFunc)
```

[Разбор связанной реализации](symbols-0918.md#sym-917289)

Комментарий исходника

```
Iterates over the provided Pins.
```

<a id="sym-917315"></a>

## UK2Node_MakeRequestHeader::MakeOptionalPin

Plugins/Web/HttpBlueprint/Source/HttpBlueprintGraph/Private/K2Node_MakeRequestHeader.h, строка 87 · prototype

```
FOptionalPin UK2Node_MakeRequestHeader::MakeOptionalPin(UEdGraphPin * InPinToCopy)
```

[Разбор связанной реализации](symbols-0918.md#sym-917291)

Комментарий исходника

```
Creates a copy of the input Pin as an Optional Pin.
```

<a id="sym-917316"></a>

## UCsvActorCountMetric::Initialize

Plugins/WorldMetrics/Source/CsvMetrics/Private/CsvActorCountMetric.cpp, строка 28 · function

```
void UCsvActorCountMetric::Initialize()
```

AST · строки 28–31

```
30 Вызывает GetOwner().AcquireExtension<UWorldMetricsActorTracker>(this)
```

<a id="sym-917317"></a>

## UCsvActorCountMetric::Deinitialize

Plugins/WorldMetrics/Source/CsvMetrics/Private/CsvActorCountMetric.cpp, строка 33 · function

```
void UCsvActorCountMetric::Deinitialize()
```

AST · строки 33–39

```
35 Вызывает GetOwner().ReleaseExtension<UWorldMetricsActorTracker>(this)
37 Вызывает ActorClassNameCounter.Reset()
38 Записывает в TotalActorCount значение 0
```

<a id="sym-917318"></a>

## UCsvActorCountMetric::GetAllocatedSize

Plugins/WorldMetrics/Source/CsvMetrics/Private/CsvActorCountMetric.cpp, строка 41 · function

```
SIZE_T UCsvActorCountMetric::GetAllocatedSize() const
```

Возвращает результат ActorClassNameCounter.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает ActorClassNameCounter.GetAllocatedSize()
```

<a id="sym-917319"></a>

## UCsvActorCountMetric::NumActors

Plugins/WorldMetrics/Source/CsvMetrics/Private/CsvActorCountMetric.cpp, строка 46 · function

```
int32 UCsvActorCountMetric::NumActors(const FName & NativeClassName) const
```

AST · строки 46–53

```
48 Если (const int32* ActorClassCount = ActorClassNameCounter.Find(NativeClassName))
50   Возвращает *ActorClassCount
52 Возвращает 0
```

<a id="sym-917320"></a>

## UCsvActorCountMetric::Update

Plugins/WorldMetrics/Source/CsvMetrics/Private/CsvActorCountMetric.cpp, строка 55 · function

```
void UCsvActorCountMetric::Update(float)
```

AST · строки 55–72

```
57 Ветка препроцессора — #if CSV_PROFILER_STATS
58   Если (FCsvProfiler::Get()->IsCapturing())
60     Объявляет — const int32 Threshold = UE::WorldMetrics::Private::CVarCsvRecordActorCountThreshold.GetValueOnAnyThread();
61     Перебор — for (const TPair<FName, int32>& ActorClassNameCount : ActorClassNameCounter)
63       Если (ActorClassNameCount.Value > Threshold)
65         Вызывает FCsvProfiler::Get()->RecordCustomStat( ActorClassNameCount.Key, CSV_CATEGORY_INDEX(ActorCount), ActorClassNameCount.Value, ECsvCustomStatOp::Set)
```

<a id="sym-917321"></a>

## UCsvActorCountMetric::OnActorAdded

Plugins/WorldMetrics/Source/CsvMetrics/Private/CsvActorCountMetric.cpp, строка 74 · function

```
void UCsvActorCountMetric::OnActorAdded(const AActor * Actor)
```

AST · строки 74–84

```
76 Если (!Actor->HasAnyFlags(RF_ArchetypeObject | RF_ClassDefaultObject))
78   Объявляет — const UClass* ParentNativeClass = GetParentNativeClass(Actor->GetClass());
79   Объявляет — const FName NativeClassName = ParentNativeClass ? ParentNativeClass->GetFName() : NAME_None;
80   Объявляет — int32& ActorClassCount = ActorClassNameCounter.FindOrAdd(NativeClassName);
81   Операция — ++ActorClassCount
82   Операция — ++TotalActorCount
```

<a id="sym-917322"></a>

## UCsvActorCountMetric::OnActorRemoved

Plugins/WorldMetrics/Source/CsvMetrics/Private/CsvActorCountMetric.cpp, строка 86 · function

```
void UCsvActorCountMetric::OnActorRemoved(const AActor * Actor)
```

AST · строки 86–98

```
88 Если (!Actor->HasAnyFlags(RF_ArchetypeObject | RF_ClassDefaultObject))
90   Объявляет — const UClass* ParentNativeClass = GetParentNativeClass(Actor->GetClass());
91   Объявляет — const FName NativeClassName = ParentNativeClass ? ParentNativeClass->GetFName() : NAME_None;
92   Если (int32* ActorClassCount = ActorClassNameCounter.Find(NativeClassName))
94     Операция — --(*ActorClassCount)
96   Операция — --TotalActorCount
```

<a id="sym-917323"></a>

## UE::CsvMetrics::Private::CanHaveCsvMetrics

Plugins/WorldMetrics/Source/CsvMetrics/Private/CsvMetricsSubsystem.cpp, строка 13 · function

```
bool UE::CsvMetrics::Private::CanHaveCsvMetrics(const UWorld * World)
```

AST · строки 13–20

```
15 Ветка препроцессора — #if CSV_PROFILER_STATS
16   Возвращает World && World->IsGameWorld()
17   Ветка препроцессора — #else
18     Возвращает false
```

<a id="sym-917324"></a>

## UCsvMetricsSubsystem::ShouldCreateSubsystem

Plugins/WorldMetrics/Source/CsvMetrics/Private/CsvMetricsSubsystem.cpp, строка 28 · function

```
bool UCsvMetricsSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–32

```
31 Возвращает false
```

<a id="sym-917325"></a>

## UCsvMetricsSubsystem::Initialize

Plugins/WorldMetrics/Source/CsvMetrics/Private/CsvMetricsSubsystem.cpp, строка 34 · function

```
void UCsvMetricsSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 34–39

```
36 Вызывает BindProfilerCallbacks()
38 Вызывает Super::Initialize(Collection)
```

<a id="sym-917326"></a>

## UCsvMetricsSubsystem::Deinitialize

Plugins/WorldMetrics/Source/CsvMetrics/Private/CsvMetricsSubsystem.cpp, строка 41 · function

```
void UCsvMetricsSubsystem::Deinitialize()
```

AST · строки 41–48

```
43 Вызывает UnbindProfilerCallbacks()
45 Вызывает Metrics.Reset()
47 Вызывает Super::Deinitialize()
```

<a id="sym-917327"></a>

## UCsvMetricsSubsystem::BindProfilerCallbacks

Plugins/WorldMetrics/Source/CsvMetrics/Private/CsvMetricsSubsystem.cpp, строка 50 · function

```
void UCsvMetricsSubsystem::BindProfilerCallbacks()
```

AST · строки 50–61

```
52 Ветка препроцессора — #if CSV_PROFILER_STATS
53   Объявляет — FCsvProfiler* CsvProfiler = FCsvProfiler::Get();
54   Если (ensure(CsvProfiler))
56     Записывает в ProfileStartHandle значение CsvProfiler->OnCSVProfileStart().AddUObject(this, &UCsvMetricsSubsystem::AddMetrics)
58     Записывает в ProfileEndHandle значение CsvProfiler->OnCSVProfileEnd().AddUObject(this, &UCsvMetricsSubsystem::RemoveMetrics)
```

<a id="sym-917328"></a>

## UCsvMetricsSubsystem::UnbindProfilerCallbacks

Plugins/WorldMetrics/Source/CsvMetrics/Private/CsvMetricsSubsystem.cpp, строка 63 · function

```
void UCsvMetricsSubsystem::UnbindProfilerCallbacks()
```

AST · строки 63–73

```
65 Ветка препроцессора — #if CSV_PROFILER_STATS
66   Объявляет — FCsvProfiler* CsvProfiler = FCsvProfiler::Get();
67   Если (ensure(CsvProfiler))
69     Вызывает CsvProfiler->OnCSVProfileStart().Remove(ProfileStartHandle)
70     Вызывает CsvProfiler->OnCSVProfileEnd().Remove(ProfileEndHandle)
```

<a id="sym-917329"></a>

## UCsvMetricsSubsystem::AddMetrics

Plugins/WorldMetrics/Source/CsvMetrics/Private/CsvMetricsSubsystem.cpp, строка 75 · function

```
void UCsvMetricsSubsystem::AddMetrics()
```

AST · строки 75–86

```
77 Объявляет — UWorldMetricsSubsystem* WorldMetricsSubsystem = UWorldMetricsSubsystem::Get(GetWorld());
78 Если (ensure(WorldMetricsSubsystem))
80   Вызывает check(Metrics.IsEmpty())
81   Перебор — for (const TSubclassOf<UWorldMetricInterface>& MetricClass : MetricClasses)
83     Вызывает Metrics.Emplace(WorldMetricsSubsystem->AddMetric(MetricClass))
```

<a id="sym-917330"></a>

## UCsvMetricsSubsystem::RemoveMetrics

Plugins/WorldMetrics/Source/CsvMetrics/Private/CsvMetricsSubsystem.cpp, строка 88 · function

```
void UCsvMetricsSubsystem::RemoveMetrics()
```

AST · строки 88–99

```
90 Объявляет — UWorldMetricsSubsystem* WorldMetricsSubsystem = UWorldMetricsSubsystem::Get(GetWorld());
91 Если (ensure(WorldMetricsSubsystem))
93   Перебор — for (UWorldMetricInterface* Metric : Metrics)
95     Вызывает WorldMetricsSubsystem->RemoveMetric(Metric)
97   Вызывает Metrics.Reset()
```

<a id="sym-917331"></a>

## UCsvActorCountMetric::GetAllocatedSize

Plugins/WorldMetrics/Source/CsvMetrics/Public/CsvActorCountMetric.h, строка 22 · prototype

```
SIZE_T UCsvActorCountMetric::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917318)

Комментарий исходника

```
UWorldMetricInterface interface.
```

<a id="sym-917332"></a>

## UCsvActorCountMetric::NumActors

Plugins/WorldMetrics/Source/CsvMetrics/Public/CsvActorCountMetric.h, строка 24 · function

```
int32 UCsvActorCountMetric::NumActors() const
```

AST · строки 24–27

```
26 Возвращает TotalActorCount
```

<a id="sym-917333"></a>

## UCsvActorCountMetric::NumActors

Plugins/WorldMetrics/Source/CsvMetrics/Public/CsvActorCountMetric.h, строка 29 · prototype

```
int32 UCsvActorCountMetric::NumActors(const FName & NativeClassName) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917319)

<a id="sym-917334"></a>

## UCsvActorCountMetric::Initialize

Plugins/WorldMetrics/Source/CsvMetrics/Public/CsvActorCountMetric.h, строка 39 · prototype

```
void UCsvActorCountMetric::Initialize()
```

[Разбор связанной реализации](symbols-0918.md#sym-917316)

Комментарий исходника

```
UWorldMetricInterface interface.
```

<a id="sym-917335"></a>

## UCsvActorCountMetric::Deinitialize

Plugins/WorldMetrics/Source/CsvMetrics/Public/CsvActorCountMetric.h, строка 40 · prototype

```
void UCsvActorCountMetric::Deinitialize()
```

[Разбор связанной реализации](symbols-0918.md#sym-917317)

<a id="sym-917336"></a>

## UCsvActorCountMetric::Update

Plugins/WorldMetrics/Source/CsvMetrics/Public/CsvActorCountMetric.h, строка 41 · prototype

```
void UCsvActorCountMetric::Update(float DeltaTimeInSeconds)
```

[Разбор связанной реализации](symbols-0918.md#sym-917320)

<a id="sym-917337"></a>

## UCsvActorCountMetric::OnActorRemoved

Plugins/WorldMetrics/Source/CsvMetrics/Public/CsvActorCountMetric.h, строка 44 · prototype

```
void UCsvActorCountMetric::OnActorRemoved(const AActor * Actor)
```

[Разбор связанной реализации](symbols-0918.md#sym-917322)

Комментарий исходника

```
IWorldMetricsActorTrackerSubscriber interface.
```

<a id="sym-917338"></a>

## UCsvActorCountMetric::OnActorAdded

Plugins/WorldMetrics/Source/CsvMetrics/Public/CsvActorCountMetric.h, строка 45 · prototype

```
void UCsvActorCountMetric::OnActorAdded(const AActor * Actor)
```

[Разбор связанной реализации](symbols-0918.md#sym-917321)

<a id="sym-917339"></a>

## UCsvMetricsSubsystem::ShouldCreateSubsystem

Plugins/WorldMetrics/Source/CsvMetrics/Public/CsvMetricsSubsystem.h, строка 23 · prototype

```
bool UCsvMetricsSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917324)

Комментарий исходника

```
~ Begin USubsystem Interface.
```

<a id="sym-917340"></a>

## UCsvMetricsSubsystem::Initialize

Plugins/WorldMetrics/Source/CsvMetrics/Public/CsvMetricsSubsystem.h, строка 24 · prototype

```
void UCsvMetricsSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0918.md#sym-917325)

<a id="sym-917341"></a>

## UCsvMetricsSubsystem::Deinitialize

Plugins/WorldMetrics/Source/CsvMetrics/Public/CsvMetricsSubsystem.h, строка 25 · prototype

```
void UCsvMetricsSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0918.md#sym-917326)

<a id="sym-917342"></a>

## UCsvMetricsSubsystem::BindProfilerCallbacks

Plugins/WorldMetrics/Source/CsvMetrics/Public/CsvMetricsSubsystem.h, строка 45 · prototype

```
void UCsvMetricsSubsystem::BindProfilerCallbacks()
```

[Разбор связанной реализации](symbols-0918.md#sym-917327)

Комментарий исходника

```
Binds/Unbinds handles to OnCSVProfileStart and OnCSVProfileEnd in order register/unregister this system's CSV
metric collection.
```

<a id="sym-917343"></a>

## UCsvMetricsSubsystem::UnbindProfilerCallbacks

Plugins/WorldMetrics/Source/CsvMetrics/Public/CsvMetricsSubsystem.h, строка 46 · prototype

```
void UCsvMetricsSubsystem::UnbindProfilerCallbacks()
```

[Разбор связанной реализации](symbols-0918.md#sym-917328)

<a id="sym-917344"></a>

## UCsvMetricsSubsystem::AddMetrics

Plugins/WorldMetrics/Source/CsvMetrics/Public/CsvMetricsSubsystem.h, строка 48 · prototype

```
void UCsvMetricsSubsystem::AddMetrics()
```

[Разбор связанной реализации](symbols-0918.md#sym-917329)

<a id="sym-917345"></a>

## UCsvMetricsSubsystem::RemoveMetrics

Plugins/WorldMetrics/Source/CsvMetrics/Public/CsvMetricsSubsystem.h, строка 49 · prototype

```
void UCsvMetricsSubsystem::RemoveMetrics()
```

[Разбор связанной реализации](symbols-0918.md#sym-917330)

<a id="sym-917346"></a>

## UE::WorldMetrics::Private::GetSubsystem

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricCollection.cpp, строка 17 · function

```
UWorldMetricsSubsystem * UE::WorldMetrics::Private::GetSubsystem(const UObject * WorldContextObject)
```

AST · строки 17–31

```
19 Если (UNLIKELY(!WorldContextObject))
21   Возвращает nullptr
24 Объявляет — UWorld* World = WorldContextObject->GetWorld();
25 Если (UNLIKELY(!World))
27   Возвращает nullptr
30 Возвращает UWorldMetricsSubsystem::Get(World)
```

<a id="sym-917347"></a>

## FWorldMetricCollection::~FWorldMetricCollection

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricCollection.cpp, строка 35 · function

```
FWorldMetricCollection::~FWorldMetricCollection()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает Reset()
```

<a id="sym-917348"></a>

## FWorldMetricCollection::Initialize

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricCollection.cpp, строка 40 · function

```
void FWorldMetricCollection::Initialize(UObject * InOuter)
```

AST · строки 40–50

```
42 Вызывает Reset()
43 Записывает в Subsystem значение UE::WorldMetrics::Private::GetSubsystem(InOuter)
44 Если (!Subsystem.IsValid())
46   Вызывает UE_LOGFMT( LogWorldMetrics, Warning, "[{Function}] Collections require the outer to provide a valid World Metrics Subsystem.", __FUNCTION__)
```

<a id="sym-917349"></a>

## FWorldMetricCollection::Reset

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricCollection.cpp, строка 52 · function

```
void FWorldMetricCollection::Reset()
```

AST · строки 52–59

```
54 Если (IsEnabled())
56   Вызывает Enable(false)
58 Вызывает Metrics.Reset()
```

<a id="sym-917350"></a>

## FWorldMetricCollection::Enable

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricCollection.cpp, строка 61 · function

```
bool FWorldMetricCollection::Enable(bool bEnable)
```

AST · строки 61–94

```
63 Если (bEnable == IsEnabled())
65   Возвращает false
68 Объявляет — UWorldMetricsSubsystem* SubsystemPtr = Subsystem.Get();
69 Если (!ensure(ValidateSubsystem(SubsystemPtr, __FUNCTION__)))
71   Возвращает false
74 Если (bEnable)
76   Если (Metrics.IsEmpty())
78     Возвращает false
80   Перебор — for (UWorldMetricInterface* Metric : Metrics)
82     Вызывает SubsystemPtr->AddMetric(Metric)
85 Иначе
87   Перебор — for (UWorldMetricInterface* Metric : Metrics)
89     Вызывает SubsystemPtr->RemoveMetric(Metric)
92 Записывает в bIsEnabled значение bEnable
93 Возвращает true
```

<a id="sym-917351"></a>

## FWorldMetricCollection::Get

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricCollection.cpp, строка 96 · function

```
UWorldMetricInterface * FWorldMetricCollection::Get(const TSubclassOf<UWorldMetricInterface> & InMetricClass) const
```

AST · строки 96–111

```
98 Объявляет — UClass* ClassPtr = InMetricClass.Get();
99 Если (UNLIKELY(!ValidateClass(ClassPtr, __FUNCTION__)))
101   Возвращает nullptr
104 Объявляет — const int32 Index = GetMetricIndex(ClassPtr);
105 Если (Index == INDEX_NONE)
107   Возвращает nullptr
110 Возвращает Metrics[Index]
```

<a id="sym-917352"></a>

## FWorldMetricCollection::Contains

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricCollection.cpp, строка 113 · function

```
bool FWorldMetricCollection::Contains(const TSubclassOf<UWorldMetricInterface> & InMetricClass) const
```

AST · строки 113–122

```
115 Объявляет — UClass* ClassPtr = InMetricClass.Get();
116 Если (UNLIKELY(!ValidateClass(ClassPtr, __FUNCTION__)))
118   Возвращает false
121 Возвращает GetMetricIndex(ClassPtr) != INDEX_NONE
```

<a id="sym-917353"></a>

## FWorldMetricCollection::Add

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricCollection.cpp, строка 124 · function

```
bool FWorldMetricCollection::Add(const TSubclassOf<UWorldMetricInterface> & InMetricClass)
```

AST · строки 124–157

```
126 Объявляет — UWorldMetricsSubsystem* SubsystemPtr = Subsystem.Get();
127 Если (!ensure(ValidateSubsystem(SubsystemPtr, __FUNCTION__)))
129   Возвращает false
132 Объявляет — UClass* ClassPtr = InMetricClass.Get();
133 Если (UNLIKELY(!ValidateClass(ClassPtr, __FUNCTION__)))
135   Возвращает false
138 Объявляет — const int32 Index = GetMetricIndex(ClassPtr);
139 Если (Index != INDEX_NONE)
141   Возвращает false
144 Объявляет — UWorldMetricInterface* Metric = SubsystemPtr->CreateMetric(ClassPtr);
145 Если (UNLIKELY(!Metric))
147   Вызывает UE_LOGFMT(LogWorldMetrics, Log, "[{Function}] Unexpected null metric.", __FUNCTION__)
148   Возвращает false
151 Вызывает Metrics.Emplace(Metric)
152 Если (IsEnabled())
154   Вызывает SubsystemPtr->AddMetric(Metric)
156 Возвращает true
```

<a id="sym-917354"></a>

## FWorldMetricCollection::GetOrAdd

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricCollection.cpp, строка 159 · function

```
UWorldMetricInterface * FWorldMetricCollection::GetOrAdd(const TSubclassOf<UWorldMetricInterface> & InMetricClass)
```

AST · строки 159–192

```
161 Объявляет — UWorldMetricsSubsystem* SubsystemPtr = Subsystem.Get();
162 Если (!ensure(ValidateSubsystem(SubsystemPtr, __FUNCTION__)))
164   Возвращает nullptr
167 Объявляет — UClass* ClassPtr = InMetricClass.Get();
168 Если (UNLIKELY(!ValidateClass(ClassPtr, __FUNCTION__)))
170   Возвращает nullptr
173 Объявляет — const int32 Index = GetMetricIndex(ClassPtr);
174 Если (Index != INDEX_NONE)
176   Возвращает Metrics[Index]
179 Объявляет — UWorldMetricInterface* Metric = SubsystemPtr->CreateMetric(ClassPtr);
180 Если (UNLIKELY(!Metric))
182   Вызывает UE_LOGFMT(LogWorldMetrics, Log, "[{Function}] Unexpected null metric.", __FUNCTION__)
183   Возвращает nullptr
186 Вызывает Metrics.Emplace(Metric)
187 Если (IsEnabled())
189   Вызывает SubsystemPtr->AddMetric(Metric)
191 Возвращает Metric
```

<a id="sym-917355"></a>

## FWorldMetricCollection::Remove

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricCollection.cpp, строка 194 · function

```
bool FWorldMetricCollection::Remove(const TSubclassOf<UWorldMetricInterface> & InMetricClass)
```

AST · строки 194–221

```
196 Объявляет — UWorldMetricsSubsystem* SubsystemPtr = Subsystem.Get();
197 Если (!ensure(ValidateSubsystem(SubsystemPtr, __FUNCTION__)))
199   Возвращает false
202 Объявляет — UClass* ClassPtr = InMetricClass.Get();
203 Если (UNLIKELY(!ValidateClass(ClassPtr, __FUNCTION__)))
205   Возвращает false
208 Объявляет — const int32 Index = GetMetricIndex(ClassPtr);
209 Если (Index == INDEX_NONE)
211   Возвращает false
214 Вызывает SubsystemPtr->RemoveMetric(Metrics[Index])
215 Вызывает Metrics.RemoveAt(Index)
216 Если (Metrics.IsEmpty())
218   Вызывает Enable(false)
220 Возвращает true
```

<a id="sym-917356"></a>

## FWorldMetricCollection::Num

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricCollection.cpp, строка 223 · function

```
int32 FWorldMetricCollection::Num() const
```

Возвращает результат Metrics.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает Metrics.Num()
```

<a id="sym-917357"></a>

## FWorldMetricCollection::IsEmpty

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricCollection.cpp, строка 228 · function

```
bool FWorldMetricCollection::IsEmpty() const
```

Возвращает результат Metrics.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает Metrics.IsEmpty()
```

<a id="sym-917358"></a>

## FWorldMetricCollection::AddReferencedObjects

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricCollection.cpp, строка 233 · function

```
void FWorldMetricCollection::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddStableReferenceArray с аргументами &Metrics. Сам вызов записан как отдельная инструкция.

AST · строки 233–236

```
235 Вызывает Collector.AddStableReferenceArray(&Metrics)
```

<a id="sym-917359"></a>

## FWorldMetricCollection::ValidateSubsystem

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricCollection.cpp, строка 238 · function

```
bool FWorldMetricCollection::ValidateSubsystem(const UWorldMetricsSubsystem * InSubsystem,const ANSICHAR * CallingFunctionName) const
```

AST · строки 238–249

```
242 Если (!InSubsystem)
244   Вызывает UE_LOGFMT( LogWorldMetrics, Warning, "[{Function}] requires a valid World Metric's Subsystem.", CallingFunctionName)
246   Возвращает false
248 Возвращает true
```

<a id="sym-917360"></a>

## FWorldMetricCollection::ValidateClass

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricCollection.cpp, строка 251 · function

```
bool FWorldMetricCollection::ValidateClass(const UClass * InClass,const ANSICHAR * CallingFunctionName) const
```

AST · строки 251–268

```
253 Если (!InClass)
255   Вызывает UE_LOGFMT( LogWorldMetrics, Warning, "[{Function}] Unexpected invalid metric class (class was null).", CallingFunctionName)
258   Возвращает false
260 Если (InClass->HasAnyClassFlags(CLASS_Abstract))
262   Вызывает UE_LOGFMT( LogWorldMetrics, Warning, "[{Function}] Unexpected invalid metric class ('{Class}' is abstract).", CallingFunctionName, InClass->GetPathName())
265   Возвращает false
267 Возвращает true
```

<a id="sym-917361"></a>

## FWorldMetricCollection::GetMetricIndex

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricCollection.cpp, строка 270 · function

```
int32 FWorldMetricCollection::GetMetricIndex(const UClass * InMetricClass) const
```

AST · строки 270–274

```
272 Возвращает Algo::IndexOfByPredicate( Metrics, [InMetricClass](const UWorldMetricInterface* Metric) { return Metric->GetClass() == InMetricClass; })
```

<a id="sym-917362"></a>

## FWorldMetricCollection::GetMetricIndex::__anon585e0e2e0102

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricCollection.cpp, строка 273 · function

```
FWorldMetricCollection::GetMetricIndex::__anon585e0e2e0102(const UWorldMetricInterface* Metric)
```

Лямбда AST · строки 273–273

```
273 Захват лямбды — [InMetricClass]
273 Возвращает Metric->GetClass() == InMetricClass
```

<a id="sym-917363"></a>

## UWorldMetricsActorTracker::Initialize

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsActorTracker.cpp, строка 16 · function

```
void UWorldMetricsActorTracker::Initialize()
```

AST · строки 16–21

```
18 Вызывает UE_LOGF(LogWorldMetrics, Log, "[%s]", __FUNCTION__)
20 Вызывает BindWorldCallbacks()
```

<a id="sym-917364"></a>

## UWorldMetricsActorTracker::Deinitialize

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsActorTracker.cpp, строка 23 · function

```
void UWorldMetricsActorTracker::Deinitialize()
```

AST · строки 23–30

```
25 Вызывает UE_LOGF(LogWorldMetrics, Log, "[%s]", __FUNCTION__)
27 Вызывает UnbindWorldCallbacks()
29 Вызывает Subscribers.Reset()
```

<a id="sym-917365"></a>

## UWorldMetricsActorTracker::BindWorldCallbacks

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsActorTracker.cpp, строка 32 · function

```
void UWorldMetricsActorTracker::BindWorldCallbacks()
```

AST · строки 32–43

```
34 Вызывает check(GetWorld())
36 Записывает в ActorAddedToWorldHandle значение GetWorld()->AddOnPostRegisterAllActorComponentsHandler( FOnPostRegisterAllActorComponents::FDelegate::CreateLambda([this](AActor* Actor) { NotifyOnActorAdded(Actor); }))
40 Записывает в ActorRemovedFromWorldHandle значение GetWorld()->AddOnPreUnregisterAllActorComponentsHandler( FOnPreUnregisterAllActorComponents::FDelegate::CreateLambda([this](AActor* Actor) { NotifyOnActorRemoved(Actor); }))
```

<a id="sym-917366"></a>

## UWorldMetricsActorTracker::BindWorldCallbacks::__anona69c7fba0102

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsActorTracker.cpp, строка 38 · function

```
UWorldMetricsActorTracker::BindWorldCallbacks::__anona69c7fba0102(AActor* Actor)
```

Лямбда AST · строки 38–38

```
37 Захват лямбды — [this]
38 Вызывает NotifyOnActorAdded(Actor)
```

<a id="sym-917367"></a>

## UWorldMetricsActorTracker::BindWorldCallbacks::__anona69c7fba0202

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsActorTracker.cpp, строка 42 · function

```
UWorldMetricsActorTracker::BindWorldCallbacks::__anona69c7fba0202(AActor* Actor)
```

Лямбда AST · строки 42–42

```
41 Захват лямбды — [this]
42 Вызывает NotifyOnActorRemoved(Actor)
```

<a id="sym-917368"></a>

## UWorldMetricsActorTracker::UnbindWorldCallbacks

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsActorTracker.cpp, строка 45 · function

```
void UWorldMetricsActorTracker::UnbindWorldCallbacks()
```

AST · строки 45–54

```
47 Вызывает check(GetWorld())
49 Вызывает GetWorld()->RemoveOnPostRegisterAllActorComponentsHandler(ActorAddedToWorldHandle)
50 Вызывает ActorAddedToWorldHandle.Reset()
52 Вызывает GetWorld()->RemoveOnPreUnregisterAllActorComponentsHandler(ActorRemovedFromWorldHandle)
53 Вызывает ActorRemovedFromWorldHandle.Reset()
```

<a id="sym-917369"></a>

## UWorldMetricsActorTracker::GetAllocatedSize

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsActorTracker.cpp, строка 56 · function

```
SIZE_T UWorldMetricsActorTracker::GetAllocatedSize() const
```

AST · строки 56–60

```
58 Объявляет — SIZE_T Result = Subscribers.GetAllocatedSize();
59 Возвращает Result
```

<a id="sym-917370"></a>

## UWorldMetricsActorTracker::OnAcquire

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsActorTracker.cpp, строка 62 · function

```
void UWorldMetricsActorTracker::OnAcquire(UObject * InOwner)
```

AST · строки 62–69

```
64 Если (IWorldMetricsActorTrackerSubscriber* Subscriber = Cast<IWorldMetricsActorTrackerSubscriber>(InOwner))
66   Вызывает Subscribers.Emplace(Subscriber)
67   Вызывает NotifyExistingActors(Subscriber)
```

<a id="sym-917371"></a>

## UWorldMetricsActorTracker::OnRelease

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsActorTracker.cpp, строка 71 · function

```
void UWorldMetricsActorTracker::OnRelease(UObject * InOwner)
```

AST · строки 71–77

```
73 Если (IWorldMetricsActorTrackerSubscriber* Subscriber = Cast<IWorldMetricsActorTrackerSubscriber>(InOwner))
75   Вызывает Subscribers.RemoveSwap(Subscriber)
```

<a id="sym-917372"></a>

## UWorldMetricsActorTracker::NotifyExistingActors

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsActorTracker.cpp, строка 79 · function

```
void UWorldMetricsActorTracker::NotifyExistingActors(IWorldMetricsActorTrackerSubscriber * Subscriber)
```

AST · строки 79–98

```
81 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldMetricsActorTracker::NotifyExistingActors)
83 Вызывает check(Subscriber)
85 Объявляет — UWorld* World = GetWorld();
86 Вызывает check(World)
88 Перебор — for (ULevel* Level : World->GetLevels())
90   Перебор — for (const AActor* Actor : Level->Actors)
92     Если (Actor && Actor->HasActorRegisteredAllComponents())
94       Вызывает Subscriber->OnActorAdded(Actor)
```

<a id="sym-917373"></a>

## UWorldMetricsActorTracker::NotifyOnActorAdded

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsActorTracker.cpp, строка 100 · function

```
void UWorldMetricsActorTracker::NotifyOnActorAdded(const AActor * Actor)
```

AST · строки 100–108

```
102 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldMetricsActorTracker::NotifyOnActorAdded)
104 Перебор — for (IWorldMetricsActorTrackerSubscriber* Subscriber : Subscribers)
106   Вызывает Subscriber->OnActorAdded(Actor)
```

<a id="sym-917374"></a>

## UWorldMetricsActorTracker::NotifyOnActorRemoved

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsActorTracker.cpp, строка 110 · function

```
void UWorldMetricsActorTracker::NotifyOnActorRemoved(const AActor * Actor)
```

AST · строки 110–118

```
112 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldMetricsActorTracker::NotifyOnActorRemoved)
114 Перебор — for (IWorldMetricsActorTrackerSubscriber* Subscriber : Subscribers)
116   Вызывает Subscriber->OnActorRemoved(Actor)
```

<a id="sym-917375"></a>

## DEFINE_LOG_CATEGORY

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogWorldMetrics)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-917376"></a>

## UWorldMetricsSubsystem::CanHaveWorldMetrics

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 19 · function

```
bool UWorldMetricsSubsystem::CanHaveWorldMetrics(const UWorld * World)
```

AST · строки 19–22

```
21 Возвращает World && (World->IsGameWorld() || World->WorldType == EWorldType::Editor)
```

<a id="sym-917377"></a>

## UWorldMetricsSubsystem::Get

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 24 · function

```
UWorldMetricsSubsystem * UWorldMetricsSubsystem::Get(const UWorld * World)
```

AST · строки 24–31

```
26 Если (LIKELY(World))
28   Возвращает World->GetSubsystem<UWorldMetricsSubsystem>()
30 Возвращает nullptr
```

<a id="sym-917378"></a>

## UWorldMetricsSubsystem::ShouldCreateSubsystem

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 33 · function

```
bool UWorldMetricsSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 33–36

```
35 Возвращает CanHaveWorldMetrics(Cast<UWorld>(Outer))
```

<a id="sym-917379"></a>

## UWorldMetricsSubsystem::Initialize

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 38 · function

```
void UWorldMetricsSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 38–43

```
40 Вызывает UE_LOGF(LogWorldMetrics, Verbose, "[%s]", __FUNCTION__)
42 Вызывает Super::Initialize(Collection)
```

<a id="sym-917380"></a>

## UWorldMetricsSubsystem::Deinitialize

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 45 · function

```
void UWorldMetricsSubsystem::Deinitialize()
```

AST · строки 45–52

```
47 Вызывает UE_LOGF(LogWorldMetrics, Verbose, "[%s]", __FUNCTION__)
49 Вызывает Clear()
51 Вызывает Super::Deinitialize()
```

<a id="sym-917381"></a>

## UWorldMetricsSubsystem::AddReferencedObjects

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 54 · function

```
void UWorldMetricsSubsystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 54–65

```
56 Вызывает Super::AddReferencedObjects(InThis, Collector)
58 Объявляет — UWorldMetricsSubsystem* This = CastChecked<UWorldMetricsSubsystem>(InThis);
60 Перебор — for (TPair<TSubclassOf<UWorldMetricsExtension>, FExtension>& ExtensionPair : This->Extensions)
62   Вызывает Collector.AddReferencedObject(ExtensionPair.Key.GetGCPtr())
63   Вызывает Collector.AddReferencedObject(ExtensionPair.Value.Instance)
```

<a id="sym-917382"></a>

## UWorldMetricsSubsystem::BeginDestroy

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 67 · function

```
void UWorldMetricsSubsystem::BeginDestroy()
```

AST · строки 67–75

```
69 Если (!ensure(!IsEnabled()))
71   Вызывает UE_LOGF(LogWorldMetrics, Error, "[%s] Unexpected subsystem state: IsEnabled", __FUNCTION__)
72   Вызывает Clear()
74 Вызывает Super::BeginDestroy()
```

<a id="sym-917383"></a>

## UWorldMetricsSubsystem::InitializeMetrics

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 77 · function

```
void UWorldMetricsSubsystem::InitializeMetrics()
```

AST · строки 77–92

```
79 Перебор — for (UWorldMetricInterface* Metric : Metrics)
81   Вызывает check(Metric)
82   Вызывает Metric->Initialize()
84 Записывает в PendingWarmUpFrames значение WarmUpFrames
85 Если (!ensure(PendingWarmUpFrames >= 0))
87   Вызывает UE_LOGF( LogWorldMetrics, Warning, "[%s] Invalid warm-up frames value: %d, reset to zero.", __FUNCTION__, PendingWarmUpFrames)
90   Записывает в PendingWarmUpFrames значение 0
```

<a id="sym-917384"></a>

## UWorldMetricsSubsystem::DeinitializeMetrics

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 94 · function

```
void UWorldMetricsSubsystem::DeinitializeMetrics()
```

AST · строки 94–101

```
96 Перебор — for (UWorldMetricInterface* Metric : Metrics)
98   Вызывает check(Metric)
99   Вызывает Metric->Deinitialize()
```

<a id="sym-917385"></a>

## UWorldMetricsSubsystem::Clear

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 103 · function

```
void UWorldMetricsSubsystem::Clear()
```

AST · строки 103–110

```
105 Вызывает RemoveAllMetrics()
107 Вызывает Extensions.Reset()
109 Вызывает UE_LOGF(LogWorldMetrics, Verbose, "[%s]", __FUNCTION__)
```

<a id="sym-917386"></a>

## UWorldMetricsSubsystem::Enable

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 112 · function

```
void UWorldMetricsSubsystem::Enable(bool bEnable)
```

AST · строки 112–172

```
114 Если (bEnable)
116   Если (IsEnabled())
118     Завершает вызов без значения
121   Если (!CanHaveWorldMetrics(GetWorld()))
123     Завершает вызов без значения
126   Если (Metrics.IsEmpty())
128     Завершает вызов без значения
131   Вызывает InitializeMetrics()
133   Если (!ensure(UpdateRateInSeconds >= 0.f))
135     Вызывает UE_LOGF( LogWorldMetrics, Warning, "[%s] Invalid update rate value: %.02fs, reset to zero.", __FUNCTION__, UpdateRateInSeconds)
138     Записывает в UpdateRateInSeconds значение 0.f
156   Записывает в UpdateTickerHandle значение FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda( [this](float DeltaTimeInSeconds) { OnUpdate(DeltaTimeInSeconds); return true; }), UpdateRateInSeconds)
165 Иначе
165   Если (IsEnabled())
167     Вызывает FTSTicker::RemoveTicker(UpdateTickerHandle)
168     Вызывает UpdateTickerHandle.Reset()
170     Вызывает DeinitializeMetrics()
```

<a id="sym-917387"></a>

## UWorldMetricsSubsystem::Enable::__anoncf51c4a40102

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 159 · function

```
UWorldMetricsSubsystem::Enable::__anoncf51c4a40102(float DeltaTimeInSeconds)
```

Лямбда AST · строки 159–162

```
158 Захват лямбды — [this]
160 Вызывает OnUpdate(DeltaTimeInSeconds)
161 Возвращает true
```

<a id="sym-917388"></a>

## UWorldMetricsSubsystem::SetUpdateRateInSeconds

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 174 · function

```
void UWorldMetricsSubsystem::SetUpdateRateInSeconds(float InSeconds)
```

AST · строки 174–194

```
176 Если (!ensure(InSeconds >= 0.f))
178   Вызывает UE_LOGF( LogWorldMetrics, Warning, "[%s] Invalid UpdateRateInSeconds input value %.04f: ignored.", __FUNCTION__, InSeconds)
181   Завершает вызов без значения
184 Если (UpdateRateInSeconds != InSeconds)
186   Записывает в UpdateRateInSeconds значение InSeconds
188   Если (IsEnabled())
190     Вызывает Enable(false)
191     Вызывает Enable(true)
```

<a id="sym-917389"></a>

## UWorldMetricsSubsystem::NumExtensions

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 196 · function

```
int32 UWorldMetricsSubsystem::NumExtensions() const
```

Возвращает результат Extensions.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает Extensions.Num()
```

<a id="sym-917390"></a>

## UWorldMetricsSubsystem::HasAnyExtension

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 201 · function

```
bool UWorldMetricsSubsystem::HasAnyExtension() const
```

AST · строки 201–204

```
203 Возвращает !Extensions.IsEmpty()
```

<a id="sym-917391"></a>

## UWorldMetricsSubsystem::NumMetrics

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 206 · function

```
int32 UWorldMetricsSubsystem::NumMetrics() const
```

Возвращает результат Metrics.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает Metrics.Num()
```

<a id="sym-917392"></a>

## UWorldMetricsSubsystem::HasAnyMetric

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 211 · function

```
bool UWorldMetricsSubsystem::HasAnyMetric() const
```

AST · строки 211–214

```
213 Возвращает !Metrics.IsEmpty()
```

<a id="sym-917393"></a>

## UWorldMetricsSubsystem::CreateMetric

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 216 · function

```
UWorldMetricInterface * UWorldMetricsSubsystem::CreateMetric(const TSubclassOf<UWorldMetricInterface> & InMetricClass)
```

AST · строки 216–240

```
218 Если (UNLIKELY(!InMetricClass))
220   Вызывает UE_LOGF(LogWorldMetrics, Warning, "[%s] Unexpected null metric class", __FUNCTION__)
221   Возвращает nullptr
224 Если (InMetricClass->HasAnyClassFlags(CLASS_Abstract))
226   Вызывает UE_LOGF( LogWorldMetrics, Warning, "[%s] Parameter metric class is abstract: %ls", __FUNCTION__, *InMetricClass->GetFName().ToString())
229   Возвращает nullptr
232 Объявляет — UWorldMetricInterface* Metric = NewObject<UWorldMetricInterface>(this, InMetricClass, NAME_None, RF_Transient);
233 Если (UNLIKELY(!Metric))
235   Вызывает UE_LOGF( LogWorldMetrics, Error, "[%s] Failed to create metric of class: %ls", __FUNCTION__, *InMetricClass->GetFName().ToString())
239 Возвращает Metric
```

<a id="sym-917394"></a>

## UWorldMetricsSubsystem::ContainsMetric

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 242 · function

```
bool UWorldMetricsSubsystem::ContainsMetric(UWorldMetricInterface * InMetric) const
```

AST · строки 242–250

```
244 Если (UNLIKELY(!InMetric))
246   Вызывает UE_LOGF(LogWorldMetrics, Warning, "[%s] Unexpected null metric instance", __FUNCTION__)
247   Возвращает false
249 Возвращает Algo::IndexOf(Metrics, InMetric) != INDEX_NONE
```

<a id="sym-917395"></a>

## UWorldMetricsSubsystem::AddMetric

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 252 · function

```
UWorldMetricInterface * UWorldMetricsSubsystem::AddMetric(const TSubclassOf<UWorldMetricInterface> & InMetricClass)
```

AST · строки 252–257

```
254 Объявляет — UWorldMetricInterface* Metric = CreateMetric(InMetricClass);
255 Вызывает AddMetric(Metric)
256 Возвращает Metric
```

<a id="sym-917396"></a>

## UWorldMetricsSubsystem::AddMetric

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 259 · function

```
bool UWorldMetricsSubsystem::AddMetric(UWorldMetricInterface * InMetric)
```

AST · строки 259–288

```
261 Если (UNLIKELY(!InMetric))
263   Вызывает UE_LOGF(LogWorldMetrics, Warning, "[%s] Unexpected null metric instance", __FUNCTION__)
264   Возвращает false
267 Объявляет — const int32 MetricIndex = Algo::IndexOf(Metrics, InMetric);
268 Если (MetricIndex != INDEX_NONE)
270   Возвращает false
273 Вызывает Metrics.Emplace(InMetric)
274 Если (IsEnabled())
276   Вызывает InMetric->Initialize()
278 Иначе
280   Вызывает Enable(true)
283 Вызывает UE_LOGF( LogWorldMetrics, Verbose, "[%s] Added metric of class %ls.", __FUNCTION__, *InMetric->GetClass()->GetFName().ToString())
287 Возвращает true
```

<a id="sym-917397"></a>

## UWorldMetricsSubsystem::RemoveMetric

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 290 · function

```
bool UWorldMetricsSubsystem::RemoveMetric(UWorldMetricInterface * InMetric)
```

AST · строки 290–321

```
292 Если (UNLIKELY(!InMetric))
294   Вызывает UE_LOGF(LogWorldMetrics, Warning, "[%s] Unexpected null metric instance", __FUNCTION__)
295   Возвращает false
298 Объявляет — const int32 MetricIndex = Algo::IndexOf(Metrics, InMetric);
299 Если (MetricIndex == INDEX_NONE)
301   Возвращает false
304 Если (IsEnabled())
306   Вызывает InMetric->Deinitialize()
307   Вызывает VerifyMetricReleasedAllExtensions(InMetric)
309 Вызывает Metrics.RemoveAt(MetricIndex)
310 Если (Metrics.IsEmpty())
312   Вызывает VerifyRemoveOrphanExtensions()
313   Вызывает Enable(false)
316 Вызывает UE_LOGF( LogWorldMetrics, Verbose, "[%s] Removed metric of class %ls", __FUNCTION__, *InMetric->GetClass()->GetFName().ToString())
320 Возвращает true
```

<a id="sym-917398"></a>

## UWorldMetricsSubsystem::RemoveAllMetrics

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 323 · function

```
void UWorldMetricsSubsystem::RemoveAllMetrics()
```

AST · строки 323–338

```
325 Цикл — for (int32 MetricIndex = 0; MetricIndex < Metrics.Num(); ++MetricIndex)
327   Объявляет — UWorldMetricInterface* Metric = Metrics[MetricIndex];
328   Если (IsEnabled())
330     Вызывает Metric->Deinitialize()
331     Вызывает VerifyMetricReleasedAllExtensions(Metric)
332     Вызывает Metric->MarkAsGarbage()
335 Вызывает Metrics.Reset()
336 Вызывает VerifyRemoveOrphanExtensions()
337 Вызывает Enable(false)
```

<a id="sym-917399"></a>

## UWorldMetricsSubsystem::ForEachMetric

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 340 · function

```
void UWorldMetricsSubsystem::ForEachMetric(const TFunctionRef<bool (const UWorldMetricInterface *)> & Func) const
```

AST · строки 340–349

```
342 Перебор — for (const UWorldMetricInterface* Metric : Metrics)
344   Если (!Func(Metric))
346     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-917400"></a>

## UWorldMetricsSubsystem::OnUpdate

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 351 · function

```
void UWorldMetricsSubsystem::OnUpdate(float DeltaTimeInSeconds)
```

AST · строки 351–366

```
353 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldMetricsSubsystem::OnUpdate)
355 Если (PendingWarmUpFrames > 0)
357   Операция — --PendingWarmUpFrames
358   Завершает вызов без значения
361 Перебор — for (UWorldMetricInterface* Metric : Metrics)
363   Вызывает check(Metric)
364   Вызывает Metric->Update(DeltaTimeInSeconds)
```

<a id="sym-917401"></a>

## UWorldMetricsSubsystem::AcquireExtension

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 368 · function

```
UWorldMetricsExtension * UWorldMetricsSubsystem::AcquireExtension(UWorldMetricInterface * InMetricOwner,const TSubclassOf<UWorldMetricsExtension> & InExtensionClass)
```

Возвращает результат AcquireExtensionInternal с аргументами InMetricOwner, InExtensionClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–373

```
372 Возвращает AcquireExtensionInternal(InMetricOwner, InExtensionClass)
```

<a id="sym-917402"></a>

## UWorldMetricsSubsystem::AcquireExtension

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 375 · function

```
UWorldMetricsExtension * UWorldMetricsSubsystem::AcquireExtension(UWorldMetricsExtension * InExtensionOwner,const TSubclassOf<UWorldMetricsExtension> & InExtensionClass)
```

Возвращает результат AcquireExtensionInternal с аргументами InExtensionOwner, InExtensionClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–380

```
379 Возвращает AcquireExtensionInternal(InExtensionOwner, InExtensionClass)
```

<a id="sym-917403"></a>

## UWorldMetricsSubsystem::ReleaseExtension

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 382 · function

```
bool UWorldMetricsSubsystem::ReleaseExtension(UWorldMetricInterface * InMetricOwner,const TSubclassOf<UWorldMetricsExtension> & InExtensionClass)
```

Возвращает результат ReleaseExtensionInternal с аргументами InMetricOwner, InExtensionClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–387

```
386 Возвращает ReleaseExtensionInternal(InMetricOwner, InExtensionClass)
```

<a id="sym-917404"></a>

## UWorldMetricsSubsystem::ReleaseExtension

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 389 · function

```
bool UWorldMetricsSubsystem::ReleaseExtension(UWorldMetricsExtension * InExtensionOwner,const TSubclassOf<UWorldMetricsExtension> & InExtensionClass)
```

Возвращает результат ReleaseExtensionInternal с аргументами InExtensionOwner, InExtensionClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–394

```
393 Возвращает ReleaseExtensionInternal(InExtensionOwner, InExtensionClass)
```

<a id="sym-917405"></a>

## UWorldMetricsSubsystem::AcquireExtensionInternal

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 396 · function

```
UWorldMetricsExtension * UWorldMetricsSubsystem::AcquireExtensionInternal(UObject * InOwner,const TSubclassOf<UWorldMetricsExtension> & InExtensionClass)
```

AST · строки 396–431

```
400 Если (UNLIKELY(!InOwner))
402   Вызывает UE_LOGF(LogWorldMetrics, Warning, "[%s] Unexpected invalid owner", __FUNCTION__)
403   Возвращает nullptr
406 Если (UNLIKELY(!InExtensionClass))
408   Вызывает UE_LOGF(LogWorldMetrics, Warning, "[%s] Unexpected null extension class", __FUNCTION__)
409   Возвращает nullptr
412 Если (InExtensionClass->HasAnyClassFlags(CLASS_Abstract))
414   Вызывает UE_LOGF( LogWorldMetrics, Warning, "[%s] Parameter extension class is abstract: %ls", __FUNCTION__, *InExtensionClass->GetFName().ToString())
417   Возвращает nullptr
420 Объявляет — UWorldMetricsExtension* Extension = AcquireExistingExtension(InOwner, InExtensionClass);
421 Если (!Extension)
423   Записывает в Extension значение AddExtension(InOwner, InExtensionClass)
426 Если (LIKELY(Extension))
428   Вызывает Extension->OnAcquire(InOwner)
430 Возвращает Extension
```

<a id="sym-917406"></a>

## UWorldMetricsSubsystem::AcquireExistingExtension

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 433 · function

```
UWorldMetricsExtension * UWorldMetricsSubsystem::AcquireExistingExtension(UObject * InOwner,const TSubclassOf<UWorldMetricsExtension> & InExtensionClass)
```

AST · строки 433–446

```
437 Объявляет — FExtension* Extension = Extensions.Find(InExtensionClass);
438 Если (!Extension)
440   Возвращает nullptr
443 Вызывает Extension->Owners.Emplace(InOwner)
445 Возвращает Extension->Instance
```

<a id="sym-917407"></a>

## UWorldMetricsSubsystem::AddExtension

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 448 · function

```
UWorldMetricsExtension * UWorldMetricsSubsystem::AddExtension(UObject * InOwner,const TSubclassOf<UWorldMetricsExtension> & InExtensionClass)
```

AST · строки 448–472

```
452 Объявляет — UWorldMetricsExtension* ExtensionInstance = NewObject<UWorldMetricsExtension>(this, InExtensionClass, NAME_None, RF_Transient);
454 Если (UNLIKELY(!ExtensionInstance))
456   Вызывает UE_LOGF( LogWorldMetrics, Error, "[%s] Failed to create extension of class: %ls", __FUNCTION__, *InExtensionClass->GetFName().ToString())
459   Возвращает nullptr
462 Объявляет — FExtension& Extension = Extensions.Add(InExtensionClass);
463 Записывает в Extension.Instance значение ExtensionInstance
464 Вызывает Extension.Owners.Emplace(InOwner)
465 Вызывает ExtensionInstance->Initialize()
467 Вызывает UE_LOGF( LogWorldMetrics, Verbose, "[%s] Added extension of class: %ls", __FUNCTION__, *InExtensionClass->GetFName().ToString())
471 Возвращает ExtensionInstance
```

<a id="sym-917408"></a>

## UWorldMetricsSubsystem::ReleaseExtensionInternal

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 474 · function

```
bool UWorldMetricsSubsystem::ReleaseExtensionInternal(UObject * InOwner,const TSubclassOf<UWorldMetricsExtension> & InExtensionClass)
```

AST · строки 474–506

```
478 Если (UNLIKELY(!InOwner))
480   Возвращает false
483 Если (UNLIKELY(!InExtensionClass))
485   Вызывает UE_LOGF(LogWorldMetrics, Warning, "[%s] Unexpected null extension class", __FUNCTION__)
486   Возвращает false
489 Объявляет — FExtension* Extension = Extensions.Find(InExtensionClass);
490 Если (!Extension)
492   Возвращает false
495 Вызывает Extension->Instance->OnRelease(InOwner)
496 Если (UNLIKELY(!Extension->Owners.Remove(InOwner)))
498   Вызывает UE_LOGF( LogWorldMetrics, Error, "[%s] Parameter object doesn't own this extension: %ls", __FUNCTION__, *InExtensionClass->GetFName().ToString())
503 Вызывает TryRemoveExtension(InExtensionClass)
505 Возвращает true
```

<a id="sym-917409"></a>

## UWorldMetricsSubsystem::TryRemoveExtension

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 508 · function

```
bool UWorldMetricsSubsystem::TryRemoveExtension(const TSubclassOf<UWorldMetricsExtension> & InExtensionClass)
```

AST · строки 508–525

```
510 Объявляет — FExtension* Extension = Extensions.Find(InExtensionClass);
511 Если (Extension && Extension->Owners.IsEmpty())
513   Объявляет — UWorldMetricsExtension* ExtensionInstance = Extension->Instance;
514   Вызывает ExtensionInstance->Deinitialize()
515   Вызывает ExtensionInstance->MarkAsGarbage()
517   Вызывает Extensions.Remove(InExtensionClass)
518   Вызывает UE_LOGF( LogWorldMetrics, Verbose, "[%s] Removed extension of class %ls", __FUNCTION__, *ExtensionInstance->GetClass()->GetFName().ToString())
522   Возвращает true
524 Возвращает false
```

<a id="sym-917410"></a>

## UWorldMetricsSubsystem::VerifyMetricReleasedAllExtensions

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 527 · function

```
void UWorldMetricsSubsystem::VerifyMetricReleasedAllExtensions(UWorldMetricInterface * InMetric)
```

AST · строки 527–546

```
529 Объявляет — TArray<TSubclassOf<UWorldMetricsExtension>, TInlineAllocator<DefaultExtensionCapacity>> StaleExtensionClasses;
530 Перебор — for (TPair<TSubclassOf<UWorldMetricsExtension>, FExtension>& ExtensionPair : Extensions)
532   Если (UNLIKELY(ExtensionPair.Value.Owners.Remove(InMetric)))
534     Вызывает StaleExtensionClasses.Emplace(ExtensionPair.Key)
535     Объявляет — UWorldMetricsExtension* Extension = ExtensionPair.Value.Instance;
536     Вызывает UE_LOGF( LogWorldMetrics, Warning, "[%s] World metric %ls did not release extension %ls in Deinitialize", __FUNCTION__, *InMetric->GetFName().ToString(), *Extension->GetName())
542 Перебор — for (const TSubclassOf<UWorldMetricsExtension>& ExtensionClass : StaleExtensionClasses)
544   Вызывает TryRemoveExtension(ExtensionClass)
```

<a id="sym-917411"></a>

## UWorldMetricsSubsystem::VerifyRemoveOrphanExtensions

Plugins/WorldMetrics/Source/WorldMetricsCore/Private/WorldMetricsSubsystem.cpp, строка 548 · function

```
void UWorldMetricsSubsystem::VerifyRemoveOrphanExtensions()
```

AST · строки 548–576

```
550 Если (Metrics.IsEmpty())
552   Если (UNLIKELY(!Extensions.IsEmpty()))
554     Объявляет — TArray<TSubclassOf<UWorldMetricsExtension>, TInlineAllocator<DefaultExtensionCapacity>> ExtensionsToRemove;
555     Вызывает Extensions.GenerateKeyArray(ExtensionsToRemove)
556     Перебор — for (const TSubclassOf<UWorldMetricsExtension>& ExtensionClass : ExtensionsToRemove)
558       Если (const FExtension* Extension = Extensions.Find(ExtensionClass))
560         Объявляет — UWorldMetricsExtension* ExtensionInstance = Extension->Instance;
561         Вызывает check(ExtensionInstance)
563         Вызывает UE_LOGF( LogWorldMetrics, Warning, "[%s] World extension %ls was acquired by another extension but never released.", __FUNCTION__, *ExtensionInstance->GetName())
568         Вызывает ExtensionInstance->Deinitialize()
569         Вызывает ExtensionInstance->MarkAsGarbage()
570         Вызывает Extensions.Remove(ExtensionClass)
573     Вызывает Extensions.Reset()
```

<a id="sym-917412"></a>

## FWorldMetricCollection::FWorldMetricCollection

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 32 · prototype

```
FWorldMetricCollection::FWorldMetricCollection()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-917413"></a>

## FWorldMetricCollection::~FWorldMetricCollection

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 33 · prototype

```
FWorldMetricCollection::~FWorldMetricCollection()
```

[Разбор связанной реализации](symbols-0918.md#sym-917347)

<a id="sym-917414"></a>

## FWorldMetricCollection::operator []

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 35 · function

```
const UWorldMetricInterface * FWorldMetricCollection::operator [](int32 Index) const
```

AST · строки 35–38

```
37 Возвращает Metrics[Index].Get()
```

<a id="sym-917415"></a>

## FWorldMetricCollection::operator []

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 40 · function

```
UWorldMetricInterface * FWorldMetricCollection::operator [](int32 Index)
```

AST · строки 40–43

```
42 Возвращает Metrics[Index].Get()
```

<a id="sym-917416"></a>

## FWorldMetricCollection::Initialize

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 49 · prototype

```
void FWorldMetricCollection::Initialize(UObject * InOuter)
```

[Разбор связанной реализации](symbols-0918.md#sym-917348)

Комментарий исходника

```
Initializes the collection. Initializing a container with a valid object resets the current collection.
@param InOuter: the object that must provide a valid World Metrics Subsystem through its world object.
```

<a id="sym-917417"></a>

## FWorldMetricCollection::Enable

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 58 · prototype

```
bool FWorldMetricCollection::Enable(bool bEnable)
```

[Разбор связанной реализации](symbols-0918.md#sym-917350)

Комментарий исходника

```
Enables or disables the collection. When enabled, the collection adds all contained metrics to the World Metric
Subsystem. When disabled, all contained metrics are removed from it.

@param bEnable True for enabling the collection and false otherwise.
@return True if the enable state was changed to reflect the desired state.
```

<a id="sym-917418"></a>

## FWorldMetricCollection::IsEnabled

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 63 · function

```
bool FWorldMetricCollection::IsEnabled() const
```

AST · строки 63–66

```
65 Возвращает bIsEnabled
```

<a id="sym-917419"></a>

## FWorldMetricCollection::Get

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 74 · prototype

```
UWorldMetricInterface * FWorldMetricCollection::Get(const TSubclassOf<UWorldMetricInterface> & InMetricClass) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917351)

Комментарий исходника

```
Gets the metric instance from the parameter class if it has been previously added.

@param InMetricClass The class of the metric to be retrieved.
@return A valid pointer to the metric if found, and nullptr otherwise.
```

<a id="sym-917420"></a>

## FWorldMetricCollection::Get

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 86 · function

```
requires (std::is_base_of_v<UWorldMetricInterface,MetricType>)MetricType * FWorldMetricCollection::Get() const
```

AST · строки 86–89

```
88 Возвращает static_cast<MetricType*>(Get(MetricType::StaticClass()))
```

<a id="sym-917421"></a>

## FWorldMetricCollection::Contains

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 97 · prototype

```
bool FWorldMetricCollection::Contains(const TSubclassOf<UWorldMetricInterface> & InMetricClass) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917352)

Комментарий исходника

```
Checks if the parameter metric class has been added.

@param InMetricClass The class of the metric to be retrieved.
@return True if the parameter metric class is registered and false otherwise.
```

<a id="sym-917422"></a>

## FWorldMetricCollection::Contains

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 107 · function

```
requires (std::is_base_of_v<UWorldMetricInterface,MetricType>)bool FWorldMetricCollection::Contains() const
```

AST · строки 107–110

```
109 Возвращает Contains(MetricType::StaticClass())
```

<a id="sym-917423"></a>

## FWorldMetricCollection::Add

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 118 · prototype

```
bool FWorldMetricCollection::Add(const TSubclassOf<UWorldMetricInterface> & InMetricClass)
```

[Разбор связанной реализации](symbols-0918.md#sym-917353)

Комментарий исходника

```
Adds a metric instance of the parameter class unless a metric of the same class already exists.

@param InMetricClass The class of the metric to add.
@return True if a metric of the parameter metric class is added and false otherwise.
```

<a id="sym-917424"></a>

## FWorldMetricCollection::Add

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 122 · function

```
requires (std::is_base_of_v<UWorldMetricInterface,MetricType>)bool FWorldMetricCollection::Add()
```

AST · строки 122–125

```
124 Возвращает Add(MetricType::StaticClass())
```

<a id="sym-917425"></a>

## FWorldMetricCollection::GetOrAdd

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 133 · prototype

```
UWorldMetricInterface * FWorldMetricCollection::GetOrAdd(const TSubclassOf<UWorldMetricInterface> & InMetricClass)
```

[Разбор связанной реализации](symbols-0918.md#sym-917354)

Комментарий исходника

```
Gets the metric instance of the parameter class or adds a new one if missing.

@param InMetricClass The class of the metric to add or get.
@return The added or previously existing instance of the parameter class.
```

<a id="sym-917426"></a>

## FWorldMetricCollection::GetOrAdd

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 137 · function

```
requires (std::is_base_of_v<UWorldMetricInterface,MetricType>)MetricType * FWorldMetricCollection::GetOrAdd()
```

AST · строки 137–140

```
139 Возвращает static_cast<MetricType*>(GetOrAdd(MetricType::StaticClass()))
```

<a id="sym-917427"></a>

## FWorldMetricCollection::Remove

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 149 · prototype

```
bool FWorldMetricCollection::Remove(const TSubclassOf<UWorldMetricInterface> & InMetricClass)
```

[Разбор связанной реализации](symbols-0918.md#sym-917355)

Комментарий исходника

```
Removes the metric matching the parameter class from the collection.
The metric object gets automatically garbage-collected unless another system holds a hard-reference to it.

@param InMetricClass The class corresponding to the metric to remove.
@return True if a metric matching the parameter class is removed and false otherwise.
```

<a id="sym-917428"></a>

## FWorldMetricCollection::Remove

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 160 · function

```
requires (std::is_base_of_v<UWorldMetricInterface,MetricType>)bool FWorldMetricCollection::Remove()
```

AST · строки 160–163

```
162 Возвращает Remove(MetricType::StaticClass())
```

<a id="sym-917429"></a>

## FWorldMetricCollection::ForEach

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 172 · function

```
requires (std::is_invocable_r_v<bool,std::decay_t<FuncType>,const UWorldMetricInterface * >)void FWorldMetricCollection::ForEach(FuncType && Func) const
```

AST · строки 172–181

```
174 Перебор — for (const UWorldMetricInterface* Metric : Metrics)
176   Если (!Invoke(Func, Metric))
178     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-917430"></a>

## FWorldMetricCollection::ForEach

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 185 · function

```
requires (std::is_invocable_r_v<bool,std::decay_t<FuncType>,UWorldMetricInterface * >)void FWorldMetricCollection::ForEach(FuncType && Func)
```

AST · строки 185–194

```
187 Перебор — for (UWorldMetricInterface* Metric : Metrics)
189   Если (!Invoke(Func, Metric))
191     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-917431"></a>

## FWorldMetricCollection::ForEach

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 205 · function

```
requires (std::is_base_of_v<UWorldMetricInterface,MetricType> && std::is_invocable_r_v<bool,std::decay_t<FuncType>,const MetricType * >)void FWorldMetricCollection::ForEach(FuncType && Func) const
```

AST · строки 205–217

```
207 Перебор — for (UWorldMetricInterface* Metric : Metrics)
209   Если (const MetricType* Derived = Cast<MetricType>(Metric))
211     Если (!Invoke(Func, Derived))
213       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-917432"></a>

## FWorldMetricCollection::ForEach

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 223 · function

```
requires (std::is_base_of_v<UWorldMetricInterface,MetricType> && std::is_invocable_r_v<bool,std::decay_t<FuncType>,MetricType * >)void FWorldMetricCollection::ForEach(FuncType && Func)
```

AST · строки 223–235

```
225 Перебор — for (UWorldMetricInterface* Metric : Metrics)
227   Если (MetricType* Derived = Cast<MetricType>(Metric))
229     Если (!Invoke(Func, Derived))
231       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-917433"></a>

## FWorldMetricCollection::Reset

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 240 · prototype

```
void FWorldMetricCollection::Reset()
```

[Разбор связанной реализации](symbols-0918.md#sym-917349)

Комментарий исходника

```
Removes all contained metrics from the World Metric Subsystem, and removes it from the collection.
```

<a id="sym-917434"></a>

## FWorldMetricCollection::Num

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 245 · prototype

```
int32 FWorldMetricCollection::Num() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917356)

Комментарий исходника

```
@return The number of metrics currently contained by the collection.
```

<a id="sym-917435"></a>

## FWorldMetricCollection::IsEmpty

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 250 · prototype

```
bool FWorldMetricCollection::IsEmpty() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917357)

Комментарий исходника

```
@return True if the collection is empty and contains no metrics.
```

<a id="sym-917436"></a>

## FWorldMetricCollection::AddReferencedObjects

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 257 · prototype

```
void FWorldMetricCollection::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0918.md#sym-917358)

Комментарий исходника

```
Collects the references held by this collection. Use this method for non UPROPERTY collection instances to
prevent the metric objects from being GC.
@param Collector the destination reference collector.
```

<a id="sym-917437"></a>

## FWorldMetricCollection::ValidateSubsystem

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 275 · prototype

```
bool FWorldMetricCollection::ValidateSubsystem(const UWorldMetricsSubsystem * InSubsystem,const ANSICHAR * CallingFunctionName) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917359)

Комментарий исходника

```
@return True if the subsystem is valid.
```

<a id="sym-917438"></a>

## FWorldMetricCollection::ValidateClass

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 281 · prototype

```
bool FWorldMetricCollection::ValidateClass(const UClass * InClass,const ANSICHAR * CallingFunctionName) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917360)

Комментарий исходника

```
@return True if the class is valid and complete.
```

<a id="sym-917439"></a>

## FWorldMetricCollection::GetMetricIndex

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricCollection.h, строка 289 · prototype

```
int32 FWorldMetricCollection::GetMetricIndex(const UClass * InMetricClass) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917361)

Комментарий исходника

```
Returns the live world metric list index corresponding to the parameter metric class.

@param InMetricClass: the class type of the world metric.
@return a valid index value or INDEX_NONE if not matching metric exists.
```

<a id="sym-917440"></a>

## UWorldMetricInterface::GetAllocatedSize

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricInterface.h, строка 24 · prototype

```
SIZE_T UWorldMetricInterface::GetAllocatedSize() const
```

Явное объявление · строки 24–24

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-917441"></a>

## UWorldMetricInterface::GetOwner

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricInterface.h, строка 31 · function

```
UWorldMetricsSubsystem & UWorldMetricInterface::GetOwner() const
```

Границы Ctags · строки 31–34

```
33 Возвращает *GetOuterUWorldMetricsSubsystem()
```

<a id="sym-917442"></a>

## UWorldMetricInterface::Initialize

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricInterface.h, строка 40 · function

```
void UWorldMetricInterface::Initialize()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-917443"></a>

## UWorldMetricInterface::Deinitialize

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricInterface.h, строка 47 · function

```
void UWorldMetricInterface::Deinitialize()
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-917444"></a>

## UWorldMetricInterface::Update

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricInterface.h, строка 55 · prototype

```
void UWorldMetricInterface::Update(float DeltaTimeInSeconds)
```

Явное объявление · строки 55–55

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-917445"></a>

## UWorldMetricsActorTracker::GetAllocatedSize

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsActorTracker.h, строка 29 · prototype

```
SIZE_T UWorldMetricsActorTracker::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917369)

Комментарий исходника

```
UWorldMetricsExtension
```

<a id="sym-917446"></a>

## UWorldMetricsActorTracker::Initialize

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsActorTracker.h, строка 43 · prototype

```
void UWorldMetricsActorTracker::Initialize()
```

[Разбор связанной реализации](symbols-0918.md#sym-917363)

Комментарий исходника

```
UWorldMetricsExtension
```

<a id="sym-917447"></a>

## UWorldMetricsActorTracker::Deinitialize

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsActorTracker.h, строка 44 · prototype

```
void UWorldMetricsActorTracker::Deinitialize()
```

[Разбор связанной реализации](symbols-0918.md#sym-917364)

<a id="sym-917448"></a>

## UWorldMetricsActorTracker::OnAcquire

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsActorTracker.h, строка 45 · prototype

```
void UWorldMetricsActorTracker::OnAcquire(UObject * InOwner)
```

[Разбор связанной реализации](symbols-0918.md#sym-917370)

<a id="sym-917449"></a>

## UWorldMetricsActorTracker::OnRelease

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsActorTracker.h, строка 46 · prototype

```
void UWorldMetricsActorTracker::OnRelease(UObject * InOwner)
```

[Разбор связанной реализации](symbols-0918.md#sym-917371)

<a id="sym-917450"></a>

## UWorldMetricsActorTracker::BindWorldCallbacks

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsActorTracker.h, строка 52 · prototype

```
void UWorldMetricsActorTracker::BindWorldCallbacks()
```

[Разбор связанной реализации](symbols-0918.md#sym-917365)

Комментарий исходника

```
Binds/Unbinds handles to PostRegisterAllActorComponents and PreUnregisterAllActorComponents in order to account
for actors being added/removed to/from the world.
```

<a id="sym-917451"></a>

## UWorldMetricsActorTracker::UnbindWorldCallbacks

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsActorTracker.h, строка 53 · prototype

```
void UWorldMetricsActorTracker::UnbindWorldCallbacks()
```

[Разбор связанной реализации](symbols-0918.md#sym-917368)

<a id="sym-917452"></a>

## UWorldMetricsActorTracker::NotifyExistingActors

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsActorTracker.h, строка 59 · prototype

```
void UWorldMetricsActorTracker::NotifyExistingActors(IWorldMetricsActorTrackerSubscriber * Subscriber)
```

[Разбор связанной реализации](symbols-0918.md#sym-917372)

Комментарий исходника

```
Notifies the parameter subscriber the addition of all actors in the world with all their components registered.
@param Subscriber: the subscriber to notify.
```

<a id="sym-917453"></a>

## UWorldMetricsActorTracker::NotifyOnActorAdded

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsActorTracker.h, строка 65 · prototype

```
void UWorldMetricsActorTracker::NotifyOnActorAdded(const AActor * Actor)
```

[Разбор связанной реализации](symbols-0918.md#sym-917373)

Комментарий исходника

```
Fires an addition notification event to all subscribers implementing IWorldMetricsActorTrackerSubscriber.
@param the actor to notify.
```

<a id="sym-917454"></a>

## UWorldMetricsActorTracker::NotifyOnActorRemoved

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsActorTracker.h, строка 71 · prototype

```
void UWorldMetricsActorTracker::NotifyOnActorRemoved(const AActor * Actor)
```

[Разбор связанной реализации](symbols-0918.md#sym-917374)

Комментарий исходника

```
Fires a removal notification event to all subscribers implementing IWorldMetricsActorTrackerSubscriber.
@param the actor to notify.
```

<a id="sym-917455"></a>

## IWorldMetricsActorTrackerSubscriber::OnActorAdded

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsActorTrackerSubscriber.h, строка 30 · prototype

```
void IWorldMetricsActorTrackerSubscriber::OnActorAdded(const AActor * Actor)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917456"></a>

## IWorldMetricsActorTrackerSubscriber::OnActorRemoved

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsActorTrackerSubscriber.h, строка 36 · prototype

```
void IWorldMetricsActorTrackerSubscriber::OnActorRemoved(const AActor * Actor)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917457"></a>

## UWorldMetricsExtension::GetAllocatedSize

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsExtension.h, строка 29 · prototype

```
SIZE_T UWorldMetricsExtension::GetAllocatedSize() const
```

Явное объявление · строки 29–29

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-917458"></a>

## UWorldMetricsExtension::GetOwner

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsExtension.h, строка 36 · function

```
UWorldMetricsSubsystem & UWorldMetricsExtension::GetOwner() const
```

Границы Ctags · строки 36–39

```
38 Возвращает *GetOuterUWorldMetricsSubsystem()
```

<a id="sym-917459"></a>

## UWorldMetricsExtension::Initialize

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsExtension.h, строка 45 · function

```
void UWorldMetricsExtension::Initialize()
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-917460"></a>

## UWorldMetricsExtension::Deinitialize

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsExtension.h, строка 52 · function

```
void UWorldMetricsExtension::Deinitialize()
```

AST · строки 52–54

```
53 Пустое тело функции.
```

<a id="sym-917461"></a>

## UWorldMetricsExtension::OnAcquire

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsExtension.h, строка 57 · function

```
void UWorldMetricsExtension::OnAcquire(UObject * InOwner)
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-917462"></a>

## UWorldMetricsExtension::OnRelease

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsExtension.h, строка 62 · function

```
void UWorldMetricsExtension::OnRelease(UObject * InOwner)
```

AST · строки 62–64

```
63 Пустое тело функции.
```

<a id="sym-917463"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWorldMetrics,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-917464"></a>

## UWorldMetricsSubsystem::CanHaveWorldMetrics

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 34 · prototype

```
bool UWorldMetricsSubsystem::CanHaveWorldMetrics(const UWorld * World)
```

[Разбор связанной реализации](symbols-0918.md#sym-917376)

<a id="sym-917465"></a>

## UWorldMetricsSubsystem::Get

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 35 · prototype

```
UWorldMetricsSubsystem * UWorldMetricsSubsystem::Get(const UWorld * World)
```

[Разбор связанной реализации](symbols-0918.md#sym-917377)

<a id="sym-917466"></a>

## UWorldMetricsSubsystem::ShouldCreateSubsystem

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 38 · prototype

```
bool UWorldMetricsSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917378)

Комментарий исходника

```
~ Begin USubsystem
```

<a id="sym-917467"></a>

## UWorldMetricsSubsystem::Initialize

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 39 · prototype

```
void UWorldMetricsSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0918.md#sym-917379)

<a id="sym-917468"></a>

## UWorldMetricsSubsystem::Deinitialize

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 40 · prototype

```
void UWorldMetricsSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0918.md#sym-917380)

<a id="sym-917469"></a>

## UWorldMetricsSubsystem::AddReferencedObjects

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 44 · prototype

```
void UWorldMetricsSubsystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0918.md#sym-917381)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-917470"></a>

## UWorldMetricsSubsystem::BeginDestroy

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 45 · prototype

```
void UWorldMetricsSubsystem::BeginDestroy()
```

[Разбор связанной реализации](symbols-0918.md#sym-917382)

<a id="sym-917471"></a>

## UWorldMetricsSubsystem::IsEnabled

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 48 · function

```
bool UWorldMetricsSubsystem::IsEnabled() const
```

Возвращает результат UpdateTickerHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает UpdateTickerHandle.IsValid()
```

<a id="sym-917472"></a>

## UWorldMetricsSubsystem::SetUpdateRateInSeconds

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 60 · prototype

```
void UWorldMetricsSubsystem::SetUpdateRateInSeconds(float InSeconds)
```

[Разбор связанной реализации](symbols-0918.md#sym-917388)

Комментарий исходника

```
Sets the subsystem update ticker rate in seconds. This method automatically restarts the subsystem if it's
already enabled. Changing the update rate value on an enabled subsystem causes all metrics to be reinitialized.

@requirement: parameter InSeconds value must be equal or greater than zero.
@param InSeconds: the update rate value in seconds.
```

<a id="sym-917473"></a>

## UWorldMetricsSubsystem::NumMetrics

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 65 · prototype

```
int32 UWorldMetricsSubsystem::NumMetrics() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917391)

Комментарий исходника

```
@return the number of metrics currently contained by the subsystem.
```

<a id="sym-917474"></a>

## UWorldMetricsSubsystem::HasAnyMetric

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 70 · prototype

```
bool UWorldMetricsSubsystem::HasAnyMetric() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917392)

Комментарий исходника

```
@return true if the subsystem contains any metric.
```

<a id="sym-917475"></a>

## UWorldMetricsSubsystem::NumExtensions

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 75 · prototype

```
int32 UWorldMetricsSubsystem::NumExtensions() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917389)

Комментарий исходника

```
@return the number of extensions currently contained by the subsystem.
```

<a id="sym-917476"></a>

## UWorldMetricsSubsystem::HasAnyExtension

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 80 · prototype

```
bool UWorldMetricsSubsystem::HasAnyExtension() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917390)

Комментарий исходника

```
@return true if the subsystem contains any extension.
```

<a id="sym-917477"></a>

## UWorldMetricsSubsystem::CreateMetric

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 88 · prototype

```
UWorldMetricInterface * UWorldMetricsSubsystem::CreateMetric(const TSubclassOf<UWorldMetricInterface> & InMetricClass)
```

[Разбор связанной реализации](symbols-0918.md#sym-917393)

Комментарий исходника

```
Factory method to create world metric instances.

@param InMetricClass: the class of the world metric to be retrieved.
@return a valid pointer to a world metric if successfully created or nullptr otherwise.
```

<a id="sym-917478"></a>

## UWorldMetricsSubsystem::CreateMetric

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 92 · function

```
MetricClass * UWorldMetricsSubsystem::CreateMetric()
```

AST · строки 92–95

```
94 Возвращает static_cast<MetricClass*>(CreateMetric(MetricClass::StaticClass()))
```

<a id="sym-917479"></a>

## UWorldMetricsSubsystem::ContainsMetric

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 101 · prototype

```
bool UWorldMetricsSubsystem::ContainsMetric(UWorldMetricInterface * InMetric) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917394)

Комментарий исходника

```
@param InMetric: the metric instance to search.
@return true if the parameter metric has been added or false otherwise.
```

<a id="sym-917480"></a>

## UWorldMetricsSubsystem::AddMetric

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 109 · prototype

```
UWorldMetricInterface * UWorldMetricsSubsystem::AddMetric(const TSubclassOf<UWorldMetricInterface> & InMetricClass)
```

[Разбор связанной реализации](symbols-0918.md#sym-917395)

Комментарий исходника

```
Adds a new metric instance of the parameter class to the subsystem.

@param InMetricClass: the class of the metric to add.
@return true if a metric of the parameter metric class is added and false otherwise.
```

<a id="sym-917481"></a>

## UWorldMetricsSubsystem::AddMetric

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 113 · function

```
MetricClass * UWorldMetricsSubsystem::AddMetric()
```

AST · строки 113–116

```
115 Возвращает static_cast<MetricClass*>(AddMetric(MetricClass::StaticClass()))
```

<a id="sym-917482"></a>

## UWorldMetricsSubsystem::AddMetric

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 125 · prototype

```
bool UWorldMetricsSubsystem::AddMetric(UWorldMetricInterface * InMetric)
```

[Разбор связанной реализации](symbols-0918.md#sym-917396)

Комментарий исходника

```
Adds the parameter metric instance to the subsystem. The subsystem will hold a hard-reference to the added
metric. The user is responsible for removing it when no longer needed so it can be garbage collected.

@param InMetric: the metric instance to add.
@return true if the parameter metric is valid and it wasn't previously added or false otherwise.
```

<a id="sym-917483"></a>

## UWorldMetricsSubsystem::RemoveMetric

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 134 · prototype

```
bool UWorldMetricsSubsystem::RemoveMetric(UWorldMetricInterface * InMetric)
```

[Разбор связанной реализации](symbols-0918.md#sym-917397)

Комментарий исходника

```
Removes the parameter metric instance if it was previously added. The subsystem releases the hard-reference of
the metric removed so it can be garbage-collected.

@param InMetric: the metric instance to remove.
@return true if the parameter metric is removed or false otherwise.
```

<a id="sym-917484"></a>

## UWorldMetricsSubsystem::ForEachMetric

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 141 · prototype

```
void UWorldMetricsSubsystem::ForEachMetric(const TFunctionRef<bool (const UWorldMetricInterface *)> & Func) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917399)

Комментарий исходника

```
Const iteration method for each of the metrics added to the subsystem.
@param Func The function which will be invoked for each metric. The function should return true to continue
execution, or false otherwise.
```

<a id="sym-917485"></a>

## UWorldMetricsSubsystem::ForEachMetricOfClass

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 149 · function

```
void UWorldMetricsSubsystem::ForEachMetricOfClass(const TFunctionRef<bool (const MetricClass *)> & Func) const
```

AST · строки 149–161

```
151 Перебор — for (const UWorldMetricInterface* Metric : Metrics)
153   Если (const MetricClass* TypedMetric = Cast<MetricClass>(Metric))
155     Если (!Func(TypedMetric))
157       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-917486"></a>

## UWorldMetricsSubsystem::AcquireExtension

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 171 · prototype

```
UWorldMetricsExtension * UWorldMetricsSubsystem::AcquireExtension(UWorldMetricInterface * InOwner,const TSubclassOf<UWorldMetricsExtension> & InExtensionClass)
```

[Разбор связанной реализации](symbols-0918.md#sym-917401)

Комментарий исходника

```
Acquires an extension on behalf of a object. The extension will be created the first time it is acquired,
and conversely it will be disabled once released by all owners.

@param InOwner: The object acquiring the extension.
@param InExtensionClass: The class of the desired extension.
@return A pointer to the extension. The lifetime of the extension is managed by the subsystem.
```

<a id="sym-917487"></a>

## UWorldMetricsSubsystem::AcquireExtension

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 176 · function

```
ExtensionClass * UWorldMetricsSubsystem::AcquireExtension(UWorldMetricInterface * InMetricOwner)
```

AST · строки 176–179

```
178 Возвращает static_cast<ExtensionClass*>(AcquireExtension(InMetricOwner, ExtensionClass::StaticClass()))
```

<a id="sym-917488"></a>

## UWorldMetricsSubsystem::AcquireExtension

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 181 · prototype

```
UWorldMetricsExtension * UWorldMetricsSubsystem::AcquireExtension(UWorldMetricsExtension * InOwner,const TSubclassOf<UWorldMetricsExtension> & InExtensionClass)
```

[Разбор связанной реализации](symbols-0918.md#sym-917402)

<a id="sym-917489"></a>

## UWorldMetricsSubsystem::AcquireExtension

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 186 · function

```
ExtensionClass * UWorldMetricsSubsystem::AcquireExtension(UWorldMetricsExtension * InExtensionOwner)
```

AST · строки 186–189

```
188 Возвращает static_cast<ExtensionClass*>(AcquireExtension(InExtensionOwner, ExtensionClass::StaticClass()))
```

<a id="sym-917490"></a>

## UWorldMetricsSubsystem::ReleaseExtension

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 197 · prototype

```
bool UWorldMetricsSubsystem::ReleaseExtension(UWorldMetricInterface * InOwner,const TSubclassOf<UWorldMetricsExtension> & InExtensionClass)
```

[Разбор связанной реализации](symbols-0918.md#sym-917403)

Комментарий исходника

```
Releases a metric's ownership of an extension. If this was the last reference the extension will be disabled.

@param InOwner: The object whose ownership should be released.
@param InExtensionClass: The class type of the extension.
```

<a id="sym-917491"></a>

## UWorldMetricsSubsystem::ReleaseExtension

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 201 · prototype

```
bool UWorldMetricsSubsystem::ReleaseExtension(UWorldMetricsExtension * InOwner,const TSubclassOf<UWorldMetricsExtension> & InExtensionClass)
```

[Разбор связанной реализации](symbols-0918.md#sym-917404)

<a id="sym-917492"></a>

## UWorldMetricsSubsystem::ReleaseExtension

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 206 · function

```
bool UWorldMetricsSubsystem::ReleaseExtension(UWorldMetricInterface * InOwner)
```

AST · строки 206–209

```
208 Возвращает ReleaseExtension(InOwner, ExtensionClass::StaticClass())
```

<a id="sym-917493"></a>

## UWorldMetricsSubsystem::ReleaseExtension

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 212 · function

```
bool UWorldMetricsSubsystem::ReleaseExtension(UWorldMetricsExtension * InExtensionOwner)
```

AST · строки 212–215

```
214 Возвращает ReleaseExtension(InExtensionOwner, ExtensionClass::StaticClass())
```

<a id="sym-917494"></a>

## UWorldMetricsSubsystem::InitializeMetrics

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 248 · prototype

```
void UWorldMetricsSubsystem::InitializeMetrics()
```

[Разбор связанной реализации](symbols-0918.md#sym-917383)

<a id="sym-917495"></a>

## UWorldMetricsSubsystem::DeinitializeMetrics

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 249 · prototype

```
void UWorldMetricsSubsystem::DeinitializeMetrics()
```

[Разбор связанной реализации](symbols-0918.md#sym-917384)

<a id="sym-917496"></a>

## UWorldMetricsSubsystem::Enable

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 258 · prototype

```
void UWorldMetricsSubsystem::Enable(bool bEnable)
```

[Разбор связанной реализации](symbols-0918.md#sym-917386)

Комментарий исходника

```
Enables or disables the subsystem. When enabled the subsystem uses an update ticker to update each of the added
world metrics. All metrics are automatically initialized when the system is enabled and deinitialized when is
disabled. The subsystem is automatically disabled on deinitialization.

@param bEnable: true for enabling the system and false otherwise.
```

<a id="sym-917497"></a>

## UWorldMetricsSubsystem::OnUpdate

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 260 · prototype

```
void UWorldMetricsSubsystem::OnUpdate(float DeltaTimeInSeconds)
```

[Разбор связанной реализации](symbols-0918.md#sym-917400)

<a id="sym-917498"></a>

## UWorldMetricsSubsystem::RemoveAllMetrics

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 266 · prototype

```
void UWorldMetricsSubsystem::RemoveAllMetrics()
```

[Разбор связанной реализации](symbols-0918.md#sym-917398)

Комментарий исходника

```
Removes all added metrics. The subsystem releases the hard-reference of the  metrics removed so they can be
garbage-collected.
```

<a id="sym-917499"></a>

## UWorldMetricsSubsystem::Clear

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 271 · prototype

```
void UWorldMetricsSubsystem::Clear()
```

[Разбор связанной реализации](symbols-0918.md#sym-917385)

Комментарий исходника

```
Removes all existing metrics and extensions. Internal use only.
```

<a id="sym-917500"></a>

## UWorldMetricsSubsystem::AcquireExtensionInternal

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 273 · prototype

```
UWorldMetricsExtension * UWorldMetricsSubsystem::AcquireExtensionInternal(UObject * InOwner,const TSubclassOf<UWorldMetricsExtension> & InExtensionClass)
```

[Разбор связанной реализации](symbols-0918.md#sym-917405)

<a id="sym-917501"></a>

## UWorldMetricsSubsystem::AcquireExistingExtension

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 277 · prototype

```
UWorldMetricsExtension * UWorldMetricsSubsystem::AcquireExistingExtension(UObject * InOwner,const TSubclassOf<UWorldMetricsExtension> & InExtensionClass)
```

[Разбор связанной реализации](symbols-0918.md#sym-917406)

<a id="sym-917502"></a>

## UWorldMetricsSubsystem::AddExtension

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 281 · prototype

```
UWorldMetricsExtension * UWorldMetricsSubsystem::AddExtension(UObject * InOwner,const TSubclassOf<UWorldMetricsExtension> & InExtensionClass)
```

[Разбор связанной реализации](symbols-0918.md#sym-917407)

<a id="sym-917503"></a>

## UWorldMetricsSubsystem::ReleaseExtensionInternal

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 283 · prototype

```
bool UWorldMetricsSubsystem::ReleaseExtensionInternal(UObject * InOwner,const TSubclassOf<UWorldMetricsExtension> & InExtensionClass)
```

[Разбор связанной реализации](symbols-0918.md#sym-917408)

<a id="sym-917504"></a>

## UWorldMetricsSubsystem::TryRemoveExtension

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 285 · prototype

```
bool UWorldMetricsSubsystem::TryRemoveExtension(const TSubclassOf<UWorldMetricsExtension> & InExtensionClass)
```

[Разбор связанной реализации](symbols-0918.md#sym-917409)

<a id="sym-917505"></a>

## UWorldMetricsSubsystem::VerifyMetricReleasedAllExtensions

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 294 · prototype

```
void UWorldMetricsSubsystem::VerifyMetricReleasedAllExtensions(UWorldMetricInterface * InMetric)
```

[Разбор связанной реализации](symbols-0918.md#sym-917410)

Комментарий исходника

```
Verifies the parameter metric has released any acquired extensions, releasing any pending ones. It's the metric's
responsibility to release all previously acquired resources. This method logs all extensions owned by the
parameter metric that hasn't been released.

@param InMetric: the metric to verify.
```

<a id="sym-917506"></a>

## UWorldMetricsSubsystem::VerifyRemoveOrphanExtensions

Plugins/WorldMetrics/Source/WorldMetricsCore/Public/WorldMetricsSubsystem.h, строка 301 · prototype

```
void UWorldMetricsSubsystem::VerifyRemoveOrphanExtensions()
```

[Разбор связанной реализации](symbols-0918.md#sym-917411)

Комментарий исходника

```
Verifies there are no orphan extensions. These are extensions that are still alive without any live metric. This
method logs and removes all orphan extensions, addressing the scenario where extensions that acquired other
extensions didn't release them. Extensions, like metrics, are responsible for releasing acquired extensions.
```

<a id="sym-917507"></a>

## UE::WorldMetrics::Private::TestAll

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 22 · prototype

```
void UE::WorldMetrics::Private::TestAll(UWorld * World)
```

[Разбор связанной реализации](symbols-0918.md#sym-917533)

<a id="sym-917508"></a>

## UE::WorldMetrics::Private::__anon0fd8770c0102

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 29 · function

```
UE::WorldMetrics::Private::__anon0fd8770c0102(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST с фрагментами · строки 29–45

```
28 Захват лямбды — []
30 Объявляет — const UWorldMetricsSubsystem* Subsystem = UWorldMetricsSubsystem::Get(World);
31 Если (!ensure(Subsystem))
33   Вызывает UE_LOGF(LogWorldMetrics, Warning, "Cannot run SelfTest without a valid World Metrics subsystem.")
37 Если (Subsystem->HasAnyMetric())
39   Вызывает UE_LOGF( LogWorldMetrics, Warning, "Cannot run SelfTest in a World Metrics subsystem with pre-existing metrics.")
44 Вызывает TestAll(World)
```

<a id="sym-917509"></a>

## UE::WorldMetrics::Private::GetMockMetricClasses

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 64 · function

```
TArray<TSubclassOf<UMockWorldMetricBase>> UE::WorldMetrics::Private::GetMockMetricClasses(UWorld * World,int32 Count,bool bRandomized=false)
```

AST · строки 64–84

```
66 Объявляет — TArray<TSubclassOf<UMockWorldMetricBase>> Result;
68 Объявляет — UWorldMetricsSubsystem* Subsystem = UWorldMetricsSubsystem::Get(World);
69 Если (UNLIKELY(!Subsystem))
71   Возвращает Result
73 Записывает в Count значение FMath::Min(Count, NumMockMetricClasses)
74 Вызывает Result.Reserve(Count)
76 Объявляет — const TArray<int32> ClassIndices = bRandomized ? MakeRandomSubset<int32>(MakeIndexArray(NumMockMetricClasses), Count) : MakeIndexArray(Count);
79 Перебор — for (int32 ClassIndex : ClassIndices)
81   Вызывает Result.Emplace(MockMetricClasses[ClassIndex])
83 Возвращает Result
```

<a id="sym-917510"></a>

## UE::WorldMetrics::Private::AddMockMetrics

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 86 · function

```
TArray<UMockWorldMetricBase * > UE::WorldMetrics::Private::AddMockMetrics(UWorld * World,TArrayView<TSubclassOf<UMockWorldMetricBase>> InMockMetricClasses)
```

AST · строки 86–104

```
90 Объявляет — TArray<UMockWorldMetricBase*> Result;
92 Объявляет — UWorldMetricsSubsystem* Subsystem = UWorldMetricsSubsystem::Get(World);
93 Если (UNLIKELY(!Subsystem))
95   Возвращает Result
98 Вызывает Result.Reserve(InMockMetricClasses.Num())
99 Перебор — for (const TSubclassOf<UMockWorldMetricBase>& MetricClass : InMockMetricClasses)
101   Вызывает Result.Emplace(static_cast<UMockWorldMetricBase*>(Subsystem->AddMetric(MetricClass)))
103 Возвращает Result
```

<a id="sym-917511"></a>

## UE::WorldMetrics::Private::RemoveMockMetrics

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 106 · function

```
int32 UE::WorldMetrics::Private::RemoveMockMetrics(UWorld * World,TArrayView<UMockWorldMetricBase * > InMockMetrics,bool bRandomized=false)
```

AST · строки 106–129

```
108 Объявляет — UWorldMetricsSubsystem* Subsystem = UWorldMetricsSubsystem::Get(World);
109 Если (UNLIKELY(!Subsystem))
111   Возвращает 0
114 Объявляет — TArray<int32> Indices = MakeIndexArray(InMockMetrics.Num());
115 Если (bRandomized)
117   Вызывает Shuffle(Indices)
120 Объявляет — int32 Result = 0;
121 Перебор — for (int32 Index : Indices)
123   Если (Subsystem->RemoveMetric(InMockMetrics[Index]))
125     Операция — ++Result
128 Возвращает Result
```

<a id="sym-917512"></a>

## UE::WorldMetrics::Private::AcquireMockMetricExtensions

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 132 · function

```
TArray<TSubclassOf<UMockWorldMetricsExtensionBase>> UE::WorldMetrics::Private::AcquireMockMetricExtensions(UMockWorldMetricBase * Owner,int32 Count,bool bRandomized=false)
```

AST · строки 132–161

```
134 Объявляет — TArray<TSubclassOf<UMockWorldMetricsExtensionBase>> Result;
136 Если (UNLIKELY(!Owner))
138   Возвращает Result
141 Объявляет — UWorldMetricsSubsystem* Subsystem = UWorldMetricsSubsystem::Get(Owner->GetWorld());
142 Если (UNLIKELY(!Subsystem))
144   Возвращает Result
147 Записывает в Count значение FMath::Min(Count, NumMockExtensionClasses)
148 Вызывает Result.Reserve(Count)
150 Объявляет — const TArray<int32> ClassIndices = bRandomized ? MakeRandomSubset<int32>(MakeIndexArray(NumMockExtensionClasses), Count) : MakeIndexArray(Count);
153 Перебор — for (int32 ClassIndex : ClassIndices)
155   Если (Subsystem->AcquireExtension(Owner, MockExtensionClasses[ClassIndex]))
157     Вызывает Result.Emplace(MockExtensionClasses[ClassIndex])
160 Возвращает Result
```

<a id="sym-917513"></a>

## UE::WorldMetrics::Private::ReleaseMockMetricExtensions

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 163 · function

```
int32 UE::WorldMetrics::Private::ReleaseMockMetricExtensions(UMockWorldMetricBase * Owner,TArrayView<TSubclassOf<UMockWorldMetricsExtensionBase>> InMockExtensionClasses,bool bRandomized=false)
```

AST · строки 163–194

```
168 Если (UNLIKELY(!Owner))
170   Возвращает 0
173 Объявляет — UWorldMetricsSubsystem* Subsystem = UWorldMetricsSubsystem::Get(Owner->GetWorld());
174 Если (UNLIKELY(!Subsystem))
176   Возвращает 0
179 Объявляет — TArray<int32> ClassIndices = MakeIndexArray(InMockExtensionClasses.Num());
180 Если (bRandomized)
182   Вызывает Shuffle(ClassIndices)
185 Объявляет — int32 Result = 0;
186 Перебор — for (int32 ClassIndex : ClassIndices)
188   Если (Subsystem->ReleaseExtension(Owner, InMockExtensionClasses[ClassIndex]))
190     Операция — ++Result
193 Возвращает Result
```

<a id="sym-917514"></a>

## UE::WorldMetrics::Private::TestZeroState

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 196 · function

```
void UE::WorldMetrics::Private::TestZeroState(UWorld * World)
```

AST · строки 196–208

```
198 Объявляет — UWorldMetricsSubsystem* Subsystem = UWorldMetricsSubsystem::Get(World);
199 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem is valid after GetSubsystem."), Subsystem != nullptr)
201 Вызывает REQUIRE_MESSAGE( TEXT("WorldMetricsSubsystem shouldn't be enabled if there are no metrics."), !Subsystem->IsEnabled())
203 Вызывает REQUIRE_MESSAGE(TEXT("Unexpected existing metrics in WorldMetricsSubsystem"), !Subsystem->HasAnyMetric())
204 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem should zero metrics."), Subsystem->NumMetrics() == 0)
206 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem shouldn't be have any extension."), !Subsystem->HasAnyExtension())
207 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem should have zero extensions."), Subsystem->NumExtensions() == 0)
```

<a id="sym-917515"></a>

## UE::WorldMetrics::Private::TestSingleMetricAddRemove

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 210 · function

```
void UE::WorldMetrics::Private::TestSingleMetricAddRemove(UWorld * World)
```

AST · строки 210–246

```
212 Вызывает TestZeroState(World)
214 Объявляет — UWorldMetricsSubsystem* Subsystem = UWorldMetricsSubsystem::Get(World);
217 Вызывает REQUIRE_MESSAGE(TEXT("AddMetric should fail"), !Subsystem->AddMetric(UObject::StaticClass()))
219 Объявляет — UMockWorldMetricA* MetricA = Subsystem->AddMetric<UMockWorldMetricA>();
220 Вызывает REQUIRE_MESSAGE(TEXT("ContainsMetric failed"), Subsystem->ContainsMetric(MetricA))
221 Вызывает REQUIRE_MESSAGE(TEXT("Test Metric initialization failed"), MetricA->InitializeCount == 1)
223 Вызывает REQUIRE_MESSAGE( TEXT("WorldMetricsSubsystem should be enabled by default if there are metrics."), Subsystem->IsEnabled())
225 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem should have metrics."), Subsystem->HasAnyMetric())
226 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem should have one metric."), Subsystem->NumMetrics() == 1)
229 Вызывает REQUIRE_MESSAGE(TEXT("Unexpected AddMetric"), !Subsystem->AddMetric(MetricA))
232 Объявляет — UMockWorldMetricA* AnotherMetricA = Subsystem->AddMetric<UMockWorldMetricA>();
233 Вызывает REQUIRE_MESSAGE(TEXT("ContainsMetric failed"), Subsystem->ContainsMetric(AnotherMetricA))
234 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem should have one metric."), Subsystem->NumMetrics() == 2)
237 Вызывает REQUIRE_MESSAGE(TEXT("RemoveMetric failed."), Subsystem->RemoveMetric(MetricA))
238 Вызывает REQUIRE_MESSAGE(TEXT("Test Metric deinitialization failed after release."), MetricA->DeinitializeCount == 1)
239 Вызывает REQUIRE_MESSAGE(TEXT("Unexpected RemoveMetric."), !Subsystem->RemoveMetric(MetricA))
241 Вызывает REQUIRE_MESSAGE(TEXT("Unexpected RemoveMetric."), Subsystem->RemoveMetric(AnotherMetricA))
242 Вызывает REQUIRE_MESSAGE(TEXT("Test Metric deinitialization failed after release."), AnotherMetricA->DeinitializeCount == 1)
243 Вызывает REQUIRE_MESSAGE(TEXT("Unexpected RemoveMetric."), !Subsystem->RemoveMetric(AnotherMetricA))
245 Вызывает TestZeroState(World)
```

<a id="sym-917516"></a>

## UE::WorldMetrics::Private::TestMultipleMetricsAddRemove

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 248 · function

```
void UE::WorldMetrics::Private::TestMultipleMetricsAddRemove(UWorld * World,bool bRandomized)
```

AST · строки 248–278

```
250 Вызывает TestZeroState(World)
252 Объявляет — constexpr int32 NumMetrics = 5;
254 Объявляет — const UWorldMetricsSubsystem* Subsystem = UWorldMetricsSubsystem::Get(World);
256 Объявляет — auto MetricClasses = Private::GetMockMetricClasses(World, NumMetrics, bRandomized);
257 Объявляет — TArray<UMockWorldMetricBase*> MockMetrics = Private::AddMockMetrics(World, MetricClasses);
258 Вызывает REQUIRE_MESSAGE(TEXT("Unexpected empty metrics list."), !MockMetrics.IsEmpty())
260 Вызывает REQUIRE_MESSAGE( TEXT("WorldMetricsSubsystem should be enabled by default if there are metrics."), Subsystem->IsEnabled())
262 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem should have metrics."), Subsystem->HasAnyMetric())
263 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem should have one metric."), Subsystem->NumMetrics() == NumMetrics)
265 Перебор — for (const UMockWorldMetricBase* MockMetric : MockMetrics)
267   Вызывает REQUIRE_MESSAGE(TEXT("Test Metric initialization failed"), MockMetric->InitializeCount == 1)
270 Объявляет — const int32 NumMetricsRemoved = Private::RemoveMockMetrics(World, MockMetrics, bRandomized);
271 Вызывает REQUIRE_MESSAGE(TEXT("Unexpected metric remove count"), NumMetricsRemoved == NumMetrics)
272 Перебор — for (const UMockWorldMetricBase* Metric : MockMetrics)
274   Вызывает REQUIRE_MESSAGE(TEXT("Test Metric initialization failed"), Metric->DeinitializeCount == 1)
277 Вызывает TestZeroState(World)
```

<a id="sym-917517"></a>

## UE::WorldMetrics::Private::TestSingleMetricSingleExtensionAcquireRelease

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 280 · function

```
void UE::WorldMetrics::Private::TestSingleMetricSingleExtensionAcquireRelease(UWorld * World)
```

AST · строки 280–335

```
282 Вызывает TestZeroState(World)
284 Объявляет — UWorldMetricsSubsystem* Subsystem = UWorldMetricsSubsystem::Get(World);
285 Объявляет — UMockWorldMetricA* MetricA = Subsystem->AddMetric<UMockWorldMetricA>();
286 Вызывает REQUIRE_MESSAGE(TEXT("ContainsMetric failed"), Subsystem->ContainsMetric(MetricA))
291 Вызывает REQUIRE_MESSAGE( TEXT("AcquireExtension should fail"), !Subsystem->AcquireExtension(MetricA, UObject::StaticClass()))
294 Объявляет — UMockWorldMetricsExtensionA* ExtensionA = Subsystem->AcquireExtension<UMockWorldMetricsExtensionA>(MetricA);
295 Вызывает REQUIRE_MESSAGE(TEXT("Acquire Test Extension failed."), ExtensionA != nullptr)
296 Вызывает REQUIRE_MESSAGE(TEXT("Test Extension initialization failed"), ExtensionA->InitializeCount == 1)
298 Вызывает REQUIRE_MESSAGE( TEXT("WorldMetricsSubsystem should be enabled by default if there are metrics."), Subsystem->IsEnabled())
300 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem should have extensions."), Subsystem->HasAnyExtension())
301 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem should have one extension."), Subsystem->NumExtensions() == 1)
304 Вызывает REQUIRE_MESSAGE( TEXT("ReleaseExtension should fail"), !Subsystem->ReleaseExtension(MetricA, UObject::StaticClass()))
307 Вызывает REQUIRE_MESSAGE( TEXT("Test Extension release failed."), Subsystem->ReleaseExtension<UMockWorldMetricsExtensionA>(MetricA))
309 Вызывает REQUIRE_MESSAGE( TEXT("Test Extension deinitialization failed after release."), ExtensionA->DeinitializeCount == 1)
315 Объявляет — UMockWorldMetricsExtensionA* ExtensionA = MetricA->GetOwner().AcquireExtension<UMockWorldMetricsExtensionA>(MetricA);
317 Вызывает REQUIRE_MESSAGE(TEXT("Acquire Test Extension failed."), ExtensionA != nullptr)
318 Вызывает REQUIRE_MESSAGE(TEXT("Test Extension initialization failed"), ExtensionA->InitializeCount == 1)
320 Вызывает REQUIRE_MESSAGE( TEXT("WorldMetricsSubsystem should be enabled by default if there are metrics."), Subsystem->IsEnabled())
322 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem should have extensions."), Subsystem->HasAnyExtension())
323 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem should have one extension."), Subsystem->NumExtensions() == 1)
325 Вызывает REQUIRE_MESSAGE( TEXT("Test Extension release failed."), MetricA->GetOwner().ReleaseExtension<UMockWorldMetricsExtensionA>(MetricA))
328 Вызывает REQUIRE_MESSAGE( TEXT("Test Extension deinitialization failed after release."), ExtensionA->DeinitializeCount == 1)
332 Вызывает Subsystem->RemoveMetric(MetricA)
334 Вызывает TestZeroState(World)
```

<a id="sym-917518"></a>

## UE::WorldMetrics::Private::TestMultipleMetricsSingleExtensionAcquireReleaseChildExtension

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 337 · function

```
void UE::WorldMetrics::Private::TestMultipleMetricsSingleExtensionAcquireReleaseChildExtension(UWorld * World)
```

AST · строки 337–425

```
339 Вызывает TestZeroState(World)
341 Объявляет — UWorldMetricsSubsystem* Subsystem = UWorldMetricsSubsystem::Get(World);
343 Объявляет — UMockWorldMetricA* MetricA = Subsystem->AddMetric<UMockWorldMetricA>();
344 Вызывает REQUIRE_MESSAGE(TEXT("ContainsMetric failed"), Subsystem->ContainsMetric(MetricA))
346 Объявляет — UMockWorldMetricB* MetricB = Subsystem->AddMetric<UMockWorldMetricB>();
347 Вызывает REQUIRE_MESSAGE(TEXT("ContainsMetric failed"), Subsystem->ContainsMetric(MetricB))
349 Вызывает REQUIRE_MESSAGE( TEXT("WorldMetricsSubsystem should be enabled by default if there are metrics."), Subsystem->IsEnabled())
352 Объявляет — const UMockWorldMetricsExtensionBase* ExtensionA = nullptr;
353 Объявляет — const UMockWorldMetricsExtensionBase* ExtensionB = nullptr;
354 Объявляет — const UMockWorldMetricsExtensionBase* ExtensionC = nullptr;
357 Объявляет — auto ExtensionInitializeDeinitializeHandler = [&ExtensionC](UWorldMetricsExtension* Extension, bool bInitialize) { // B acquires C. if (Extension->IsA<UMockWorldMetricsExtensionB>()) { if (bInitialize) { ExtensionC = Extension->GetOwner().AcquireExtension<UMockWorldMetricsExtensionC>(Extension); } else { Extension->GetOwner().ReleaseExtension<UMockWorldMetricsExtensionC>(Extension); } } };
374 Объявляет — TGuardValue InitializeDeinitializeScope( UMockWorldMetricsExtensionBase::OnInitializeDeinitialize, UMockWorldMetricsExtensionBase::FInitializeDeinitializeDelegate::CreateLambda(ExtensionInitializeDeinitializeHandler));
380 Записывает в ExtensionA значение MetricA->GetOwner().AcquireExtension<UMockWorldMetricsExtensionA>(MetricA)
381 Вызывает REQUIRE_MESSAGE(TEXT("Acquire Test Extension A failed."), ExtensionA != nullptr)
382 Вызывает REQUIRE_MESSAGE(TEXT("Test Extension A initialization failed"), ExtensionA->InitializeCount == 1)
384 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem should have extensions."), Subsystem->HasAnyExtension())
385 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem should have 1 extension."), Subsystem->NumExtensions() == 1)
390 Записывает в ExtensionB значение MetricB->GetOwner().AcquireExtension<UMockWorldMetricsExtensionB>(MetricB)
391 Вызывает REQUIRE_MESSAGE(TEXT("Acquire Test Extension B failed."), ExtensionB != nullptr)
392 Вызывает REQUIRE_MESSAGE(TEXT("Test Extension B initialization failed"), ExtensionB->InitializeCount == 1)
394 Вызывает REQUIRE_MESSAGE(TEXT("Acquire Test Extension C failed."), ExtensionC != nullptr)
395 Вызывает REQUIRE_MESSAGE(TEXT("Test Extension C initialization failed"), ExtensionC->InitializeCount == 1)
397 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem should have extensions."), Subsystem->HasAnyExtension())
398 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem should have 3 extensions."), Subsystem->NumExtensions() == 3)
403 Вызывает REQUIRE_MESSAGE( TEXT("Test Extension release failed."), MetricA->GetOwner().ReleaseExtension<UMockWorldMetricsExtensionA>(MetricA))
406 Вызывает REQUIRE_MESSAGE( TEXT("Test Extension deinitialization failed after release."), ExtensionA->DeinitializeCount == 1)
412 Вызывает REQUIRE_MESSAGE( TEXT("Test Extension B release failed."), MetricB->GetOwner().ReleaseExtension<UMockWorldMetricsExtensionB>(MetricB))
415 Вызывает REQUIRE_MESSAGE( TEXT("Test Extension B deinitialization failed after release."), ExtensionB->DeinitializeCount == 1)
417 Вызывает REQUIRE_MESSAGE( TEXT("Test Extension C deinitialization failed after release."), ExtensionC->DeinitializeCount == 1)
421 Вызывает Subsystem->RemoveMetric(MetricB)
422 Вызывает Subsystem->RemoveMetric(MetricA)
424 Вызывает TestZeroState(World)
```

<a id="sym-917519"></a>

## UE::WorldMetrics::Private::TestMultipleMetricsSingleExtensionAcquireReleaseChildExtension::__anon0fd8770c0202

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 358 · function

```
UE::WorldMetrics::Private::TestMultipleMetricsSingleExtensionAcquireReleaseChildExtension::__anon0fd8770c0202(UWorldMetricsExtension* Extension, bool bInitialize)
```

Лямбда AST · строки 358–371

```
357 Захват лямбды — [&ExtensionC]
360 Если (Extension->IsA<UMockWorldMetricsExtensionB>())
362   Если (bInitialize)
364     Записывает в ExtensionC значение Extension->GetOwner().AcquireExtension<UMockWorldMetricsExtensionC>(Extension)
366   Иначе
368     Вызывает Extension->GetOwner().ReleaseExtension<UMockWorldMetricsExtensionC>(Extension)
```

<a id="sym-917520"></a>

## UE::WorldMetrics::Private::TestMultipleMetricsSingleExtensionAcquireRelease

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 427 · function

```
void UE::WorldMetrics::Private::TestMultipleMetricsSingleExtensionAcquireRelease(UWorld * World,bool bRandomized)
```

AST · строки 427–474

```
429 Вызывает TestZeroState(World)
431 Объявляет — constexpr int32 NumMetrics = 5;
433 Объявляет — auto MetricClasses = Private::GetMockMetricClasses(World, NumMetrics, bRandomized);
434 Объявляет — TArray<UMockWorldMetricBase*> MockMetrics = Private::AddMockMetrics(World, MetricClasses);
435 Вызывает REQUIRE_MESSAGE(TEXT("Unexpected empty metrics list."), !MockMetrics.IsEmpty())
437 Объявляет — UWorldMetricsSubsystem* Subsystem = UWorldMetricsSubsystem::Get(World);
438 Объявляет — UMockWorldMetricsExtensionA* ExtensionA = Subsystem->AcquireExtension<UMockWorldMetricsExtensionA>(MockMetrics[0]);
442 Объявляет — int32 CheckCount = 1;
443 Перебор — for (UMockWorldMetricBase* MockMetric : MockMetrics)
445   Вызывает Subsystem->AcquireExtension<UMockWorldMetricsExtensionA>(MockMetric)
446   Вызывает REQUIRE_MESSAGE(TEXT("Acquire Test Extension failed."), ExtensionA != nullptr)
447   Вызывает REQUIRE_MESSAGE(TEXT("Test Extension initialization failed"), ExtensionA->InitializeCount == 1)
448   Вызывает REQUIRE_MESSAGE(TEXT("Test Extension initialization failed"), ExtensionA->OnAcquireCount == ++CheckCount)
453 Если (bRandomized)
455   Вызывает Shuffle(MockMetrics)
458 Объявляет — int32 CheckCount = 0;
459 Перебор — for (UMockWorldMetricBase* MockMetric : MockMetrics)
461   Вызывает REQUIRE_MESSAGE(TEXT("Test Extension unexpected deinitialization"), ExtensionA->DeinitializeCount == 0)
462   Вызывает Subsystem->ReleaseExtension<UMockWorldMetricsExtensionA>(MockMetric)
464   Вызывает REQUIRE_MESSAGE(TEXT("Acquire Test Extension failed."), ExtensionA != nullptr)
465   Вызывает REQUIRE_MESSAGE(TEXT("Test Extension initialization failed"), ExtensionA->InitializeCount == 1)
466   Вызывает REQUIRE_MESSAGE(TEXT("Test Extension initialization failed"), ExtensionA->OnReleaseCount == ++CheckCount)
468 Вызывает REQUIRE_MESSAGE(TEXT("Test Extension initialization failed"), ExtensionA->DeinitializeCount == 1)
471 Вызывает Private::RemoveMockMetrics(World, MockMetrics, bRandomized)
473 Вызывает TestZeroState(World)
```

<a id="sym-917521"></a>

## UE::WorldMetrics::Private::TestMultipleMetricsMultipleExtensionAcquireRelease

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 476 · function

```
void UE::WorldMetrics::Private::TestMultipleMetricsMultipleExtensionAcquireRelease(UWorld * World,bool bRandomized)
```

AST · строки 476–513

```
478 Вызывает TestZeroState(World)
480 Объявляет — constexpr int32 NumMetrics = 5;
481 Объявляет — constexpr int32 NumExtension = 5;
483 Объявляет — auto MetricClasses = Private::GetMockMetricClasses(World, NumMetrics, bRandomized);
484 Объявляет — TArray<UMockWorldMetricBase*> MockMetrics = Private::AddMockMetrics(World, MetricClasses);
485 Вызывает REQUIRE_MESSAGE(TEXT("Unexpected empty metrics list."), !MockMetrics.IsEmpty())
487 Объявляет — TArray<TArray<TSubclassOf<UMockWorldMetricsExtensionBase>>> Extensions;
488 Вызывает Extensions.Reserve(NumMetrics)
491 Перебор — for (UMockWorldMetricBase* MockMetric : MockMetrics)
493   Вызывает Extensions.Emplace(Private::AcquireMockMetricExtensions(MockMetric, NumExtension, bRandomized))
496 Объявляет — const UWorldMetricsSubsystem* Subsystem = UWorldMetricsSubsystem::Get(World);
497 Вызывает REQUIRE_MESSAGE( TEXT("WorldMetricsSubsystem should be enabled by default if there are metrics."), Subsystem->IsEnabled())
499 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem should have extensions."), Subsystem->HasAnyExtension())
502 Цикл — for (int32 MetricIndex = 0; MetricIndex < NumMetrics; ++MetricIndex)
504   Вызывает Private::ReleaseMockMetricExtensions(MockMetrics[MetricIndex], Extensions[MetricIndex], bRandomized)
507 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem shouldn't be have any extension."), !Subsystem->HasAnyExtension())
508 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem should have zero extensions."), Subsystem->NumExtensions() == 0)
510 Вызывает Private::RemoveMockMetrics(World, MockMetrics, bRandomized)
512 Вызывает TestZeroState(World)
```

<a id="sym-917522"></a>

## UE::WorldMetrics::Private::TestSingleMetricSingleExtensionAutoReleaseOnRemoval

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 515 · function

```
void UE::WorldMetrics::Private::TestSingleMetricSingleExtensionAutoReleaseOnRemoval(UWorld * World)
```

AST · строки 515–538

```
517 Вызывает TestZeroState(World)
519 Объявляет — UWorldMetricsSubsystem* Subsystem = UWorldMetricsSubsystem::Get(World);
520 Объявляет — UMockWorldMetricA* MetricA = Subsystem->AddMetric<UMockWorldMetricA>();
521 Вызывает REQUIRE_MESSAGE(TEXT("ContainsMetric failed"), Subsystem->ContainsMetric(MetricA))
523 Объявляет — UMockWorldMetricsExtensionA* ExtensionA = Subsystem->AcquireExtension<UMockWorldMetricsExtensionA>(MetricA);
524 Вызывает REQUIRE_MESSAGE(TEXT("Acquire Test Extension failed."), ExtensionA != nullptr)
525 Вызывает REQUIRE_MESSAGE(TEXT("Test Extension initialization failed"), ExtensionA->InitializeCount == 1)
527 Вызывает REQUIRE_MESSAGE( TEXT("WorldMetricsSubsystem should be enabled by default if there are metrics."), Subsystem->IsEnabled())
529 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem should have extensions."), Subsystem->HasAnyExtension())
530 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem should have one extension."), Subsystem->NumExtensions() == 1)
532 Вызывает Subsystem->RemoveMetric(MetricA)
534 Вызывает REQUIRE_MESSAGE(TEXT("Test Extension deinitialization failed after release."), ExtensionA->DeinitializeCount == 1)
535 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem shouldn't have any extensions."), !Subsystem->HasAnyExtension())
537 Вызывает TestZeroState(World)
```

<a id="sym-917523"></a>

## UE::WorldMetrics::Private::TestMultipleMetricsMultipleExtensionAutoReleaseOnRemoval

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 540 · function

```
void UE::WorldMetrics::Private::TestMultipleMetricsMultipleExtensionAutoReleaseOnRemoval(UWorld * World,bool bRandomized)
```

AST · строки 540–565

```
542 Вызывает TestZeroState(World)
544 Объявляет — constexpr int32 NumMetrics = 5;
545 Объявляет — constexpr int32 NumExtension = 5;
547 Объявляет — auto MetricClasses = Private::GetMockMetricClasses(World, NumMetrics, bRandomized);
548 Объявляет — TArray<UMockWorldMetricBase*> MockMetrics = Private::AddMockMetrics(World, MetricClasses);
549 Вызывает REQUIRE_MESSAGE(TEXT("Unexpected empty metrics list."), !MockMetrics.IsEmpty())
552 Перебор — for (UMockWorldMetricBase* MockMetric : MockMetrics)
554   Вызывает Private::AcquireMockMetricExtensions(MockMetric, NumExtension, bRandomized)
557 Объявляет — const UWorldMetricsSubsystem* Subsystem = UWorldMetricsSubsystem::Get(World);
558 Вызывает REQUIRE_MESSAGE( TEXT("WorldMetricsSubsystem should be enabled by default if there are metrics."), Subsystem->IsEnabled())
560 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem should have extensions."), Subsystem->HasAnyExtension())
562 Вызывает Private::RemoveMockMetrics(World, MockMetrics, bRandomized)
564 Вызывает TestZeroState(World)
```

<a id="sym-917524"></a>

## UE::WorldMetrics::Private::TestSingleMetricOrphanExtensionAutoRemoval

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 567 · function

```
void UE::WorldMetrics::Private::TestSingleMetricOrphanExtensionAutoRemoval(UWorld * World)
```

AST · строки 567–596

```
569 Вызывает TestZeroState(World)
571 Объявляет — UWorldMetricsSubsystem* Subsystem = UWorldMetricsSubsystem::Get(World);
572 Объявляет — UMockWorldMetricA* MetricA = Subsystem->AddMetric<UMockWorldMetricA>();
573 Вызывает REQUIRE_MESSAGE(TEXT("ContainsMetric failed"), Subsystem->ContainsMetric(MetricA))
575 Объявляет — UMockWorldMetricsExtensionA* ExtensionA = Subsystem->AcquireExtension<UMockWorldMetricsExtensionA>(MetricA);
576 Вызывает REQUIRE_MESSAGE(TEXT("Acquire Test Extension failed."), ExtensionA != nullptr)
577 Вызывает REQUIRE_MESSAGE(TEXT("Test Extension initialization failed"), ExtensionA->InitializeCount == 1)
580 Объявляет — UMockWorldMetricsExtensionB* ExtensionB = Subsystem->AcquireExtension<UMockWorldMetricsExtensionB>(ExtensionA);
581 Вызывает REQUIRE_MESSAGE(TEXT("Acquire Test Extension failed."), ExtensionB != nullptr)
582 Вызывает REQUIRE_MESSAGE(TEXT("Test Extension initialization failed"), ExtensionB->InitializeCount == 1)
584 Вызывает REQUIRE_MESSAGE( TEXT("WorldMetricsSubsystem should be enabled by default if there are metrics."), Subsystem->IsEnabled())
586 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem should have extensions."), Subsystem->HasAnyExtension())
587 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem should have one extension."), Subsystem->NumExtensions() == 2)
589 Вызывает Subsystem->RemoveMetric(MetricA)
591 Вызывает REQUIRE_MESSAGE(TEXT("Test Extension deinitialization failed after release."), ExtensionA->DeinitializeCount == 1)
592 Вызывает REQUIRE_MESSAGE(TEXT("Test Extension deinitialization failed after release."), ExtensionB->DeinitializeCount == 1)
593 Вызывает REQUIRE_MESSAGE(TEXT("WorldMetricsSubsystem shouldn't have any extensions."), !Subsystem->HasAnyExtension())
595 Вызывает TestZeroState(World)
```

<a id="sym-917525"></a>

## UE::WorldMetrics::Private::TestMultipleMetricIteration

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 598 · function

```
void UE::WorldMetrics::Private::TestMultipleMetricIteration(UWorld * World,bool bRandomized)
```

AST · строки 598–652

```
600 Вызывает TestZeroState(World)
602 Объявляет — constexpr int32 NumMetrics = 8;
604 Объявляет — auto MetricClasses = Private::GetMockMetricClasses(World, NumMetrics, bRandomized);
605 Объявляет — TArray<UMockWorldMetricBase*> MockMetrics = Private::AddMockMetrics(World, MetricClasses);
606 Вызывает REQUIRE_MESSAGE(TEXT("Unexpected empty metrics list."), !MockMetrics.IsEmpty())
610 Объявляет — const UWorldMetricsSubsystem* Subsystem = UWorldMetricsSubsystem::Get(World);
611 Объявляет — int32 CheckCount = 0;
612 Объявляет — int32 FooClassCount = 0;
613 Объявляет — int32 BarClassCount = 0;
614 Вызывает Subsystem->ForEachMetric( [&](const UWorldMetricInterface* Metric) { ++CheckCount; if (Metric->IsA<UMockWorldMetricFooBase>()) { ++FooClassCount; } if (Metric->IsA<UMockWorldMetricBarBase>()) { ++BarClassCount; } return true; })
628 Вызывает REQUIRE_MESSAGE(TEXT("Check count failed"), CheckCount == NumMetrics)
630 Записывает в CheckCount значение 0
631 Вызывает Subsystem->ForEachMetricOfClass<UMockWorldMetricFooBase>( [&](const UMockWorldMetricFooBase* MockMetric) { ++CheckCount; return true; })
637 Вызывает REQUIRE_MESSAGE(TEXT("Check count failed"), CheckCount == FooClassCount)
639 Записывает в CheckCount значение 0
640 Вызывает Subsystem->ForEachMetricOfClass<UMockWorldMetricBarBase>( [&](const UMockWorldMetricBarBase* MockMetric) { ++CheckCount; return true; })
646 Вызывает REQUIRE_MESSAGE(TEXT("Check count failed"), CheckCount == BarClassCount)
649 Вызывает Private::RemoveMockMetrics(World, MockMetrics, bRandomized)
651 Вызывает TestZeroState(World)
```

<a id="sym-917526"></a>

## UE::WorldMetrics::Private::TestMultipleMetricIteration::__anon0fd8770c0302

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 616 · function

```
UE::WorldMetrics::Private::TestMultipleMetricIteration::__anon0fd8770c0302(const UWorldMetricInterface* Metric)
```

Лямбда AST · строки 616–627

```
615 Захват лямбды — [&]
617 Операция — ++CheckCount
618 Если (Metric->IsA<UMockWorldMetricFooBase>())
620   Операция — ++FooClassCount
622 Если (Metric->IsA<UMockWorldMetricBarBase>())
624   Операция — ++BarClassCount
626 Возвращает true
```

<a id="sym-917527"></a>

## UE::WorldMetrics::Private::TestMultipleMetricIteration::__anon0fd8770c0402

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 633 · function

```
UE::WorldMetrics::Private::TestMultipleMetricIteration::__anon0fd8770c0402(const UMockWorldMetricFooBase* MockMetric)
```

Лямбда AST · строки 633–636

```
632 Захват лямбды — [&]
634 Операция — ++CheckCount
635 Возвращает true
```

<a id="sym-917528"></a>

## UE::WorldMetrics::Private::TestMultipleMetricIteration::__anon0fd8770c0502

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 642 · function

```
UE::WorldMetrics::Private::TestMultipleMetricIteration::__anon0fd8770c0502(const UMockWorldMetricBarBase* MockMetric)
```

Лямбда AST · строки 642–645

```
641 Захват лямбды — [&]
643 Операция — ++CheckCount
644 Возвращает true
```

<a id="sym-917529"></a>

## UE::WorldMetrics::Private::TestMetricCollection

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 654 · function

```
void UE::WorldMetrics::Private::TestMetricCollection(UWorld * World,bool bRandomized)
```

AST · строки 654–761

```
656 Вызывает TestZeroState(World)
658 Объявляет — constexpr int32 NumMetrics = 8;
660 Объявляет — UWorldMetricsSubsystem* Subsystem = UWorldMetricsSubsystem::Get(World);
662 Объявляет — TArray<TSubclassOf<UMockWorldMetricBase>> MetricClasses = Private::GetMockMetricClasses(World, NumMetrics, bRandomized);
664 Объявляет — FWorldMetricCollection Collection;
665 Вызывает Collection.Initialize(World)
668 Перебор — for (const TSubclassOf<UMockWorldMetricBase>& MetricClass : MetricClasses)
670   Вызывает REQUIRE_MESSAGE(TEXT("Unexpected metric collection 'Add' failure."), Collection.Add(MetricClass))
673 Вызывает REQUIRE_MESSAGE(TEXT("Unexpected empty metrics list."), !Collection.IsEmpty())
674 Вызывает REQUIRE_MESSAGE(TEXT("Unexpected metrics count mismatch."), Collection.Num() == MetricClasses.Num())
677 Перебор — for (const TSubclassOf<UMockWorldMetricBase>& MetricClass : MetricClasses)
679   Вызывает REQUIRE_MESSAGE(TEXT("Unexpected metric collection 'Contains' failure."), Collection.Contains(MetricClass))
680   Вызывает REQUIRE_MESSAGE(TEXT("Unexpected metric collection 'Get' failure."), Collection.Get(MetricClass) != nullptr)
685 Объявляет — int32 CheckCount = 0;
686 Объявляет — int32 FooClassCount = 0;
687 Объявляет — int32 BarClassCount = 0;
688 Вызывает Collection.ForEach( [&](const UWorldMetricInterface* Metric) { ++CheckCount; if (Metric->IsA<UMockWorldMetricFooBase>()) { ++FooClassCount; } if (Metric->IsA<UMockWorldMetricBarBase>()) { ++BarClassCount; } return true; })
702 Вызывает REQUIRE_MESSAGE(TEXT("Check count failed"), CheckCount == NumMetrics)
704 Записывает в CheckCount значение 0
705 Вызывает Collection.ForEach<UMockWorldMetricFooBase>( [&](const UMockWorldMetricFooBase* MockMetric) { ++CheckCount; return true; })
711 Вызывает REQUIRE_MESSAGE(TEXT("Check count failed"), CheckCount == FooClassCount)
713 Записывает в CheckCount значение 0
714 Вызывает Collection.ForEach<UMockWorldMetricBarBase>( [&](const UMockWorldMetricBarBase* MockMetric) { ++CheckCount; return true; })
720 Вызывает REQUIRE_MESSAGE(TEXT("Check count failed"), CheckCount == BarClassCount)
724 Вызывает REQUIRE_MESSAGE(TEXT("Unexpected existing metrics in WorldMetricsSubsystem"), !Subsystem->HasAnyMetric())
725 Вызывает Collection.Enable(true)
726 Вызывает REQUIRE_MESSAGE(TEXT("Unexpected non-existing metrics in WorldMetricsSubsystem"), Subsystem->HasAnyMetric())
727 Вызывает REQUIRE_MESSAGE(TEXT("Unexpected number of metrics in WorldMetricsSubsystem."), Subsystem->NumMetrics() == NumMetrics)
728 Вызывает Collection.Enable(false)
729 Вызывает REQUIRE_MESSAGE(TEXT("Unexpected existing metrics in WorldMetricsSubsystem"), !Subsystem->HasAnyMetric())
732 Перебор — for (const TSubclassOf<UMockWorldMetricBase>& MetricClass : MetricClasses)
734   Вызывает REQUIRE_MESSAGE(TEXT("Unexpected metric collection 'Remove' failure."), Collection.Remove(MetricClass))
737 Вызывает REQUIRE_MESSAGE(TEXT("Unexpected populated metrics collection."), Collection.IsEmpty())
740 Вызывает REQUIRE_MESSAGE(TEXT("Unexpected metric collection 'Add<UMockWorldMetricA>' failure."), Collection.Add<UMockWorldMetricA>())
743 Вызывает REQUIRE_MESSAGE(TEXT("Unexpected metric collection 'Contains<UMockWorldMetricA>' failure."), Collection.Contains<UMockWorldMetricA>())
746 Вызывает REQUIRE_MESSAGE(TEXT("Unexpected metric collection 'Get<UMockWorldMetricA>' failure."), Collection.Get<UMockWorldMetricA>() != nullptr)
749 Вызывает REQUIRE_MESSAGE(TEXT("Unexpected metric collection 'Remove<UMockWorldMetricA>' failure."), Collection.Remove<UMockWorldMetricA>())
752 Объявляет — UMockWorldMetricA* MetricA = Collection.GetOrAdd<UMockWorldMetricA>();
753 Вызывает REQUIRE_MESSAGE(TEXT("Unexpected metric collection 'GetOrAdd<UMockWorldMetricA>' failure."), MetricA != nullptr)
754 Объявляет — UMockWorldMetricA* MetricB = Collection.GetOrAdd<UMockWorldMetricA>();
755 Вызывает REQUIRE_MESSAGE(TEXT("Unexpected metric collection 'GetOrAdd<UMockWorldMetricA>' failure."), MetricB != nullptr)
756 Вызывает REQUIRE_MESSAGE(TEXT("Unexpected different metric instances."), MetricA == MetricB)
758 Вызывает Collection.Reset()
760 Вызывает TestZeroState(World)
```

<a id="sym-917530"></a>

## UE::WorldMetrics::Private::TestMetricCollection::__anon0fd8770c0602

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 690 · function

```
UE::WorldMetrics::Private::TestMetricCollection::__anon0fd8770c0602(const UWorldMetricInterface* Metric)
```

Лямбда AST · строки 690–701

```
689 Захват лямбды — [&]
691 Операция — ++CheckCount
692 Если (Metric->IsA<UMockWorldMetricFooBase>())
694   Операция — ++FooClassCount
696 Если (Metric->IsA<UMockWorldMetricBarBase>())
698   Операция — ++BarClassCount
700 Возвращает true
```

<a id="sym-917531"></a>

## UE::WorldMetrics::Private::TestMetricCollection::__anon0fd8770c0702

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 707 · function

```
UE::WorldMetrics::Private::TestMetricCollection::__anon0fd8770c0702(const UMockWorldMetricFooBase* MockMetric)
```

Лямбда AST · строки 707–710

```
706 Захват лямбды — [&]
708 Операция — ++CheckCount
709 Возвращает true
```

<a id="sym-917532"></a>

## UE::WorldMetrics::Private::TestMetricCollection::__anon0fd8770c0802

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 716 · function

```
UE::WorldMetrics::Private::TestMetricCollection::__anon0fd8770c0802(const UMockWorldMetricBarBase* MockMetric)
```

Лямбда AST · строки 716–719

```
715 Захват лямбды — [&]
717 Операция — ++CheckCount
718 Возвращает true
```

<a id="sym-917533"></a>

## UE::WorldMetrics::Private::TestAll

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 763 · function

```
void UE::WorldMetrics::Private::TestAll(UWorld * World)
```

AST · строки 763–791

```
765 Вызывает TestZeroState(World)
768 Вызывает TestSingleMetricAddRemove(World)
769 Вызывает TestMultipleMetricsAddRemove(World, false)
770 Вызывает TestMultipleMetricsAddRemove(World, true)
771 Вызывает TestMultipleMetricIteration(World, false)
772 Вызывает TestMultipleMetricIteration(World, true)
775 Вызывает TestSingleMetricSingleExtensionAcquireRelease(World)
776 Вызывает TestMultipleMetricsSingleExtensionAcquireRelease(World, false)
777 Вызывает TestMultipleMetricsSingleExtensionAcquireRelease(World, true)
778 Вызывает TestMultipleMetricsSingleExtensionAcquireReleaseChildExtension(World)
779 Вызывает TestMultipleMetricsMultipleExtensionAcquireRelease(World, false)
780 Вызывает TestMultipleMetricsMultipleExtensionAcquireRelease(World, true)
783 Вызывает TestSingleMetricSingleExtensionAutoReleaseOnRemoval(World)
784 Вызывает TestMultipleMetricsMultipleExtensionAutoReleaseOnRemoval(World, false)
785 Вызывает TestMultipleMetricsMultipleExtensionAutoReleaseOnRemoval(World, true)
786 Вызывает TestSingleMetricOrphanExtensionAutoRemoval(World)
789 Вызывает TestMetricCollection(World, true)
790 Вызывает TestMetricCollection(World, false)
```

<a id="sym-917534"></a>

## UE::WorldMetrics::Private::ScopedWorldTest

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 804 · function

```
void UE::WorldMetrics::Private::ScopedWorldTest(EWorldType::Type WorldType,TFunctionRef<void (UWorld * World)> WorldTest)
```

AST · строки 804–824

```
806 Вызывает REQUIRE_MESSAGE(TEXT("GEngine is required for this test"), GEngine != nullptr)
808 Объявляет — constexpr bool bInformEngineOfWorld = false;
809 Объявляет — UWorld* World = UWorld::CreateWorld(WorldType, bInformEngineOfWorld);
810 Вызывает REQUIRE_MESSAGE(TEXT("World could not be created."), World != nullptr)
812 Объявляет — FWorldContext& WorldContext = GEngine->CreateNewWorldContext(WorldType);
813 Вызывает WorldContext.SetCurrentWorld(World)
815 Объявляет — const FURL URL;
816 Вызывает World->InitializeActorsForPlay(URL)
817 Вызывает World->BeginPlay()
819 Вызывает WorldTest(World)
821 Вызывает World->EndPlay(EEndPlayReason::Quit)
822 Вызывает GEngine->DestroyWorldContext(World)
823 Вызывает World->DestroyWorld(bInformEngineOfWorld)
```

<a id="sym-917535"></a>

## UE::WorldMetrics::__anon0fd8770c0902

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 829 · function

```
UE::WorldMetrics::__anon0fd8770c0902(UWorld* World)
```

Лямбда AST · строки 829–829

```
829 Захват лямбды — []
829 Вызывает Private::TestZeroState(World)
```

<a id="sym-917536"></a>

## UE::WorldMetrics::__anon0fd8770c0a02

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 837 · function

```
UE::WorldMetrics::__anon0fd8770c0a02(UWorld* World)
```

Лямбда AST · строки 837–837

```
837 Захват лямбды — []
837 Вызывает Private::TestSingleMetricAddRemove(World)
```

<a id="sym-917537"></a>

## UE::WorldMetrics::__anon0fd8770c0b02

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 848 · function

```
UE::WorldMetrics::__anon0fd8770c0b02(UWorld* World)
```

Лямбда AST · строки 848–851

```
847 Захват лямбды — []
849 Вызывает Private::TestMultipleMetricsAddRemove(World, false)
850 Вызывает Private::TestMultipleMetricsAddRemove(World, true)
```

<a id="sym-917538"></a>

## UE::WorldMetrics::__anon0fd8770c0c02

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 862 · function

```
UE::WorldMetrics::__anon0fd8770c0c02(UWorld* World)
```

Лямбда AST · строки 862–865

```
861 Захват лямбды — []
863 Вызывает Private::TestMultipleMetricIteration(World, false)
864 Вызывает Private::TestMultipleMetricIteration(World, true)
```

<a id="sym-917539"></a>

## UE::WorldMetrics::__anon0fd8770c0d02

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 874 · function

```
UE::WorldMetrics::__anon0fd8770c0d02(UWorld* World)
```

Лямбда AST · строки 874–874

```
874 Захват лямбды — []
874 Вызывает Private::TestSingleMetricSingleExtensionAcquireRelease(World)
```

<a id="sym-917540"></a>

## UE::WorldMetrics::__anon0fd8770c0e02

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 885 · function

```
UE::WorldMetrics::__anon0fd8770c0e02(UWorld* World)
```

Лямбда AST · строки 885–888

```
884 Захват лямбды — []
886 Вызывает Private::TestMultipleMetricsSingleExtensionAcquireRelease(World, false)
887 Вызывает Private::TestMultipleMetricsSingleExtensionAcquireRelease(World, true)
```

<a id="sym-917541"></a>

## UE::WorldMetrics::__anon0fd8770c0f02

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 899 · function

```
UE::WorldMetrics::__anon0fd8770c0f02(UWorld* World)
```

Лямбда AST · строки 899–901

```
898 Захват лямбды — []
900 Вызывает Private::TestMultipleMetricsSingleExtensionAcquireReleaseChildExtension(World)
```

<a id="sym-917542"></a>

## UE::WorldMetrics::__anon0fd8770c1002

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 912 · function

```
UE::WorldMetrics::__anon0fd8770c1002(UWorld* World)
```

Лямбда AST · строки 912–915

```
911 Захват лямбды — []
913 Вызывает Private::TestMultipleMetricsMultipleExtensionAcquireRelease(World, false)
914 Вызывает Private::TestMultipleMetricsMultipleExtensionAcquireRelease(World, true)
```

<a id="sym-917543"></a>

## UE::WorldMetrics::__anon0fd8770c1102

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 925 · function

```
UE::WorldMetrics::__anon0fd8770c1102(UWorld* World)
```

Лямбда AST · строки 925–925

```
925 Захват лямбды — []
925 Вызывает Private::TestSingleMetricSingleExtensionAutoReleaseOnRemoval(World)
```

<a id="sym-917544"></a>

## UE::WorldMetrics::__anon0fd8770c1202

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 936 · function

```
UE::WorldMetrics::__anon0fd8770c1202(UWorld* World)
```

Лямбда AST · строки 936–939

```
935 Захват лямбды — []
937 Вызывает Private::TestMultipleMetricsMultipleExtensionAutoReleaseOnRemoval(World, false)
938 Вызывает Private::TestMultipleMetricsMultipleExtensionAutoReleaseOnRemoval(World, true)
```

<a id="sym-917545"></a>

## UE::WorldMetrics::__anon0fd8770c1302

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 948 · function

```
UE::WorldMetrics::__anon0fd8770c1302(UWorld* World)
```

Лямбда AST · строки 948–948

```
948 Захват лямбды — []
948 Вызывает Private::TestSingleMetricOrphanExtensionAutoRemoval(World)
```

<a id="sym-917546"></a>

## UE::WorldMetrics::__anon0fd8770c1402

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTest.cpp, строка 959 · function

```
UE::WorldMetrics::__anon0fd8770c1402(UWorld* World)
```

Лямбда AST · строки 959–962

```
958 Захват лямбды — []
960 Вызывает Private::TestMetricCollection(World, true)
961 Вызывает Private::TestMetricCollection(World, false)
```

<a id="sym-917547"></a>

## UMockWorldMetricBase::Initialize

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTestTypes.cpp, строка 11 · function

```
void UMockWorldMetricBase::Initialize()
```

AST · строки 11–14

```
13 Операция — ++InitializeCount
```

<a id="sym-917548"></a>

## UMockWorldMetricBase::Deinitialize

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTestTypes.cpp, строка 16 · function

```
void UMockWorldMetricBase::Deinitialize()
```

AST · строки 16–19

```
18 Операция — ++DeinitializeCount
```

<a id="sym-917549"></a>

## UMockWorldMetricBase::Update

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTestTypes.cpp, строка 21 · function

```
void UMockWorldMetricBase::Update(float)
```

AST · строки 21–24

```
23 Операция — ++UpdateCount
```

<a id="sym-917550"></a>

## UMockWorldMetricsExtensionBase::Initialize

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTestTypes.cpp, строка 32 · function

```
void UMockWorldMetricsExtensionBase::Initialize()
```

AST · строки 32–36

```
34 Операция — ++InitializeCount
35 Вызывает OnInitializeDeinitialize.ExecuteIfBound(this, true)
```

<a id="sym-917551"></a>

## UMockWorldMetricsExtensionBase::Deinitialize

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTestTypes.cpp, строка 38 · function

```
void UMockWorldMetricsExtensionBase::Deinitialize()
```

AST · строки 38–42

```
40 Операция — ++DeinitializeCount
41 Вызывает OnInitializeDeinitialize.ExecuteIfBound(this, false)
```

<a id="sym-917552"></a>

## UMockWorldMetricsExtensionBase::OnAcquire

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTestTypes.cpp, строка 44 · function

```
void UMockWorldMetricsExtensionBase::OnAcquire(UObject * InOwner)
```

AST · строки 44–47

```
46 Операция — ++OnAcquireCount
```

<a id="sym-917553"></a>

## UMockWorldMetricsExtensionBase::OnRelease

Plugins/WorldMetrics/Source/WorldMetricsTest/Private/WorldMetricsTestTypes.cpp, строка 49 · function

```
void UMockWorldMetricsExtensionBase::OnRelease(UObject * InOwner)
```

AST · строки 49–52

```
51 Операция — ++OnReleaseCount
```

<a id="sym-917554"></a>

## UMockWorldMetricBase::Initialize

Plugins/WorldMetrics/Source/WorldMetricsTest/Public/WorldMetricsTestTypes.h, строка 15 · prototype

```
void UMockWorldMetricBase::Initialize()
```

[Разбор связанной реализации](symbols-0918.md#sym-917547)

<a id="sym-917555"></a>

## UMockWorldMetricBase::Deinitialize

Plugins/WorldMetrics/Source/WorldMetricsTest/Public/WorldMetricsTestTypes.h, строка 16 · prototype

```
void UMockWorldMetricBase::Deinitialize()
```

[Разбор связанной реализации](symbols-0918.md#sym-917548)

<a id="sym-917556"></a>

## UMockWorldMetricBase::Update

Plugins/WorldMetrics/Source/WorldMetricsTest/Public/WorldMetricsTestTypes.h, строка 17 · prototype

```
void UMockWorldMetricBase::Update(float DeltaTimeInSeconds)
```

[Разбор связанной реализации](symbols-0918.md#sym-917549)

<a id="sym-917557"></a>

## UMockWorldMetricBase::GetAllocatedSize

Plugins/WorldMetrics/Source/WorldMetricsTest/Public/WorldMetricsTestTypes.h, строка 25 · function

```
SIZE_T UMockWorldMetricBase::GetAllocatedSize() const
```

AST · строки 25–28

```
27 Возвращает 0
```

<a id="sym-917558"></a>

## UMockWorldMetricsExtensionBase::Initialize

Plugins/WorldMetrics/Source/WorldMetricsTest/Public/WorldMetricsTestTypes.h, строка 36 · prototype

```
void UMockWorldMetricsExtensionBase::Initialize()
```

[Разбор связанной реализации](symbols-0918.md#sym-917550)

<a id="sym-917559"></a>

## UMockWorldMetricsExtensionBase::Deinitialize

Plugins/WorldMetrics/Source/WorldMetricsTest/Public/WorldMetricsTestTypes.h, строка 37 · prototype

```
void UMockWorldMetricsExtensionBase::Deinitialize()
```

[Разбор связанной реализации](symbols-0918.md#sym-917551)

<a id="sym-917560"></a>

## UMockWorldMetricsExtensionBase::OnAcquire

Plugins/WorldMetrics/Source/WorldMetricsTest/Public/WorldMetricsTestTypes.h, строка 38 · prototype

```
void UMockWorldMetricsExtensionBase::OnAcquire(UObject * InOwner)
```

[Разбор связанной реализации](symbols-0918.md#sym-917552)

<a id="sym-917561"></a>

## UMockWorldMetricsExtensionBase::OnRelease

Plugins/WorldMetrics/Source/WorldMetricsTest/Public/WorldMetricsTestTypes.h, строка 39 · prototype

```
void UMockWorldMetricsExtensionBase::OnRelease(UObject * InOwner)
```

[Разбор связанной реализации](symbols-0918.md#sym-917553)

<a id="sym-917562"></a>

## UMockWorldMetricsExtensionBase::GetAllocatedSize

Plugins/WorldMetrics/Source/WorldMetricsTest/Public/WorldMetricsTestTypes.h, строка 51 · function

```
SIZE_T UMockWorldMetricsExtensionBase::GetAllocatedSize() const
```

AST · строки 51–54

```
53 Возвращает 0
```

<a id="sym-917563"></a>

## UE::WorldMetrics::MakeIndexArray

Plugins/WorldMetrics/Source/WorldMetricsTest/Public/WorldMetricsTestUtil.h, строка 26 · function

```
TArray<int32> UE::WorldMetrics::MakeIndexArray(int32 Size)
```

AST · строки 26–36

```
29 Объявляет — TArray<int32> Indices;
30 Вызывает Indices.SetNum(Size)
31 Цикл — for (int32 i = 0; i < Size; ++i)
33   Записывает в Indices[i] значение i
35 Возвращает Indices
```

<a id="sym-917564"></a>

## UE::WorldMetrics::MakeRandomSubset

Plugins/WorldMetrics/Source/WorldMetricsTest/Public/WorldMetricsTestUtil.h, строка 43 · function

```
TArray<T> UE::WorldMetrics::MakeRandomSubset(TArrayView<T> Items,int32 Size=0)
```

AST · строки 43–67

```
45 Если (!Size)
47   Записывает в Size значение FMath::Max(1, Items.Num() / 2)
49 Если (Items.Num() == Size)
51   Возвращает TArray<T>(Items)
53 Объявляет — TArray<T> Result;
54 Если (Items.Num() > 1 && Size < Items.Num())
56   Вызывает Result.Reset(Size)
57   Цикл с условием — while (Result.Num() < Size)
59     Объявляет — const int32 i = FMath::RandRange(0, Items.Num() - 1);
60     Если (Result.Find(Items[i]) == INDEX_NONE)
62       Вызывает Result.Add(Items[i])
66 Возвращает Result
```

<a id="sym-917565"></a>

## UE::WorldMetrics::Shuffle

Plugins/WorldMetrics/Source/WorldMetricsTest/Public/WorldMetricsTestUtil.h, строка 73 · function

```
void UE::WorldMetrics::Shuffle(TArray<T> & OutArray)
```

AST · строки 73–86

```
75 Если (OutArray.Num() > 1)
77   Цикл — for (int32 i = 0; i < OutArray.Num(); i++)
79     Объявляет — const int32 j = FMath::RandRange(i, OutArray.Num() - 1);
80     Если (i != j)
82       Вызывает OutArray.Swap(i, j)
```

<a id="sym-917566"></a>

## FWorldStreamingInsightsAnalyzer::FWorldStreamingInsightsAnalyzer

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Analyzers/WorldStreamingInsightsAnalyzer.cpp, строка 8 · function

```
FWorldStreamingInsightsAnalyzer::FWorldStreamingInsightsAnalyzer(TraceServices::IAnalysisSession & InSession,FWorldStreamingInsightsProvider & InProvider)
```

AST · строки 8–12

```
9 Инициализирует — : Session(InSession) , Provider(InProvider)
11 Пустое тело функции.
```

<a id="sym-917567"></a>

## FWorldStreamingInsightsAnalyzer::OnAnalysisBegin

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Analyzers/WorldStreamingInsightsAnalyzer.cpp, строка 14 · function

```
void FWorldStreamingInsightsAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 14–30

```
16 Объявляет — FInterfaceBuilder& Builder = Context.InterfaceBuilder;
18 Вызывает Builder.RouteEvent(RouteId_WorldInitialization, "WorldStreaming", "WorldInitialization")
19 Вызывает Builder.RouteEvent(RouteId_WorldDeinitialization, "WorldStreaming", "WorldDeinitialization")
20 Вызывает Builder.RouteEvent(RouteId_ContainerDescription, "WorldStreaming", "ContainerDescription")
21 Вызывает Builder.RouteEvent(RouteId_ContainerStateChange, "WorldStreaming", "ContainerStateChange")
22 Вызывает Builder.RouteEvent(RouteId_StreamingSourceDescription, "WorldStreaming", "StreamingSourceDescription")
23 Вызывает Builder.RouteEvent(RouteId_StreamingSourceUpdate, "WorldStreaming", "StreamingSourceUpdate")
24 Вызывает Builder.RouteEvent(RouteId_StreamingSourceDeactivation, "WorldStreaming", "StreamingSourceDeactivation")
25 Вызывает Builder.RouteEvent(RouteId_TagGroupDescription, "WorldStreaming", "TagGroupDescription")
26 Вызывает Builder.RouteEvent(RouteId_TagDescription, "WorldStreaming", "TagDescription")
27 Вызывает Builder.RouteEvent(RouteId_ContainerPriorityUpdate, "WorldStreaming", "ContainerPriorityUpdate")
28 Вызывает Builder.RouteEvent(RouteId_PackageNameMapping, "WorldStreaming", "PackageNameMapping")
29 Вызывает Builder.RouteEvent(RouteId_ContainerDependencies, "WorldStreaming", "ContainerDependencies")
```

<a id="sym-917568"></a>

## FWorldStreamingInsightsAnalyzer::OnEvent

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Analyzers/WorldStreamingInsightsAnalyzer.cpp, строка 32 · function

```
bool FWorldStreamingInsightsAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 32–212

```
34 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FWorldStreamingInsightsAnalyzer"))
36 Объявляет — TraceServices::FAnalysisSessionEditScope Scope(Session);
38 Объявляет — const FEventData& EventData = Context.EventData;
40 Выбор ветви — switch (RouteId)
42   Ветка RouteId_WorldInitialization
44     Объявляет — uint64 WorldId = EventData.GetValue<uint64>("WorldId");
45     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
46     Объявляет — FWideStringView MapName;
47     Вызывает EventData.GetString("MapName", MapName)
48     Объявляет — uint8 NetMode = EventData.GetValue<uint8>("NetMode", 0);
50     Вызывает Provider.AppendStreamingWorldStart(WorldId, Session.StoreString(MapName), static_cast<EStreamingWorldNetMode>(NetMode), Context.EventTime.AsSeconds(Cycle))
51     Выходит из ближайшего цикла или switch — break;
54   Ветка RouteId_WorldDeinitialization
56     Объявляет — uint64 WorldId = EventData.GetValue<uint64>("WorldId");
57     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
59     Вызывает Provider.AppendStreamingWorldEnd(WorldId, Context.EventTime.AsSeconds(Cycle))
60     Выходит из ближайшего цикла или switch — break;
63   Ветка RouteId_ContainerDescription
65     Объявляет — uint64 Id = EventData.GetValue<uint64>("Id");
66     Объявляет — uint64 WorldId = EventData.GetValue<uint64>("WorldId");
67     Объявляет — uint64 ParentId = EventData.GetValue<uint64>("ParentId");
69     Объявляет — FWideStringView Name;
70     Вызывает EventData.GetString("Name", Name)
72     Объявляет — FWideStringView PackageName;
73     Вызывает EventData.GetString("PackageName", PackageName)
75     Объявляет — TArrayView<const double> BoundsArray = EventData.GetArrayView<double>("Bounds");
76     Если (BoundsArray.Num() != 6)
78       Вызывает UE_LOGF(LogWorldStreamingInsights, Warning, "Malformed ContainerDescription event: expected 6 bounds values, got %d. Skipping.", BoundsArray.Num())
79       Выходит из ближайшего цикла или switch — break;
82     Объявляет — TOptional<FBox> Bounds;
83     Если (EventData.GetValue<uint8>("bBoundsValid", 0) != 0)
85       Записывает в Bounds значение FBox(FVector(BoundsArray[0], BoundsArray[1], BoundsArray[2]), FVector(BoundsArray[3], BoundsArray[4], BoundsArray[5]))
88     Объявляет — TArrayView<const uint64> TagsArray = EventData.GetArrayView<uint64>("Tags");
90     Вызывает Provider.AppendStreamingContainerDescription(Id, WorldId, ParentId, Session.StoreString(Name), Session.StoreString(PackageName), MoveTemp(Bounds), TagsArray)
91     Выходит из ближайшего цикла или switch — break;
94   Ветка RouteId_ContainerStateChange
96     Объявляет — uint64 Id = EventData.GetValue<uint64>("Id");
97     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
98     Объявляет — uint64 WorldId = EventData.GetValue<uint64>("WorldId");
99     Объявляет — uint8 NewState = EventData.GetValue<uint8>("NewState");
101     Вызывает Provider.AppendStreamingContainerStateChange(WorldId, Context.EventTime.AsSeconds(Cycle), Id, static_cast<EStreamingContainerState>(NewState))
102     Выходит из ближайшего цикла или switch — break;
105   Ветка RouteId_StreamingSourceDescription
107     Объявляет — uint64 Id = EventData.GetValue<uint64>("Id");
108     Объявляет — uint64 WorldId = EventData.GetValue<uint64>("WorldId");
110     Объявляет — FWideStringView Name;
111     Вызывает EventData.GetString("Name", Name)
113     Если (Name.IsEmpty())
115       Вызывает UE_LOGF(LogWorldStreamingInsights, Warning, "Streaming source with Id 0x%llX has no name. Multiple unnamed sources will collide in the trace. Assign a unique name to each streaming source provider.", Id)
118     Вызывает Provider.AppendStreamingSourceDescription(Id, WorldId, Session.StoreString(Name))
119     Выходит из ближайшего цикла или switch — break;
122   Ветка RouteId_StreamingSourceUpdate
124     Объявляет — uint64 Id = EventData.GetValue<uint64>("Id");
125     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
126     Объявляет — uint64 WorldId = EventData.GetValue<uint64>("WorldId");
128     Объявляет — TArrayView<const double> LocationArray = EventData.GetArrayView<double>("Location");
129     Если (LocationArray.Num() != 3)
131       Вызывает UE_LOGF(LogWorldStreamingInsights, Warning, "Malformed StreamingSourceUpdate event: expected 3 location values, got %d. Skipping.", LocationArray.Num())
132       Выходит из ближайшего цикла или switch — break;
134     Объявляет — FVector Location(LocationArray[0], LocationArray[1], LocationArray[2]);
136     Вызывает Provider.AppendStreamingSourceUpdate(WorldId, Context.EventTime.AsSeconds(Cycle), Id, Location)
137     Выходит из ближайшего цикла или switch — break;
140   Ветка RouteId_StreamingSourceDeactivation
142     Объявляет — uint64 Id = EventData.GetValue<uint64>("Id");
143     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
144     Объявляет — uint64 WorldId = EventData.GetValue<uint64>("WorldId");
146     Вызывает Provider.AppendStreamingSourceDeactivation(WorldId, Context.EventTime.AsSeconds(Cycle), Id)
148     Выходит из ближайшего цикла или switch — break;
151   Ветка RouteId_TagGroupDescription
153     Объявляет — uint64 Id = EventData.GetValue<uint64>("Id");
155     Объявляет — FWideStringView Name;
156     Вызывает EventData.GetString("Name", Name)
158     Вызывает Provider.AppendTagGroup(Id, Session.StoreString(Name))
159     Выходит из ближайшего цикла или switch — break;
162   Ветка RouteId_TagDescription
164     Объявляет — uint64 Id = EventData.GetValue<uint64>("Id");
165     Объявляет — uint64 GroupId = EventData.GetValue<uint64>("GroupId");
166     Объявляет — uint64 ParentId = EventData.GetValue<uint64>("ParentId");
168     Объявляет — FWideStringView Name;
169     Вызывает EventData.GetString("Name", Name)
171     Вызывает Provider.AppendTag(Id, GroupId, ParentId, Session.StoreString(Name))
172     Выходит из ближайшего цикла или switch — break;
175   Ветка RouteId_ContainerPriorityUpdate
177     Объявляет — uint64 WorldId = EventData.GetValue<uint64>("WorldId");
178     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
180     Объявляет — TArrayView<const uint64> ContainerIds = EventData.GetArrayView<uint64>("ContainerIds");
181     Объявляет — TArrayView<const float> Priorities = EventData.GetArrayView<float>("Priorities");
183     Если (ContainerIds.Num() != Priorities.Num())
185       Вызывает UE_LOGF(LogWorldStreamingInsights, Warning, "Malformed ContainerPriorityUpdate event: ContainerIds count (%d) != Priorities count (%d). Skipping.", ContainerIds.Num(), Priorities.Num())
186       Выходит из ближайшего цикла или switch — break;
189     Вызывает Provider.AppendStreamingContainerPriorities(WorldId, Context.EventTime.AsSeconds(Cycle), ContainerIds, Priorities)
190     Выходит из ближайшего цикла или switch — break;
193   Ветка RouteId_PackageNameMapping
195     Объявляет — uint64 PackageId = EventData.GetValue<uint64>("PackageId");
196     Объявляет — FWideStringView Name;
197     Вызывает EventData.GetString("Name", Name)
198     Вызывает Provider.AppendPackageNameMapping(PackageId, Session.StoreString(Name))
199     Выходит из ближайшего цикла или switch — break;
202   Ветка RouteId_ContainerDependencies
204     Объявляет — uint64 Id = EventData.GetValue<uint64>("Id");
205     Объявляет — uint64 WorldId = EventData.GetValue<uint64>("WorldId");
206     Объявляет — TArrayView<const uint64> DependencyIds = EventData.GetArrayView<uint64>("DependencyIds");
207     Вызывает Provider.AppendContainerDependencies(Id, WorldId, DependencyIds)
208     Выходит из ближайшего цикла или switch — break;
211 Возвращает true
```

<a id="sym-917569"></a>

## FWorldStreamingInsightsAnalyzer::FWorldStreamingInsightsAnalyzer

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Analyzers/WorldStreamingInsightsAnalyzer.h, строка 17 · prototype

```
FWorldStreamingInsightsAnalyzer::FWorldStreamingInsightsAnalyzer(TraceServices::IAnalysisSession & InSession,FWorldStreamingInsightsProvider & InProvider)
```

[Разбор связанной реализации](symbols-0918.md#sym-917566)

<a id="sym-917570"></a>

## FWorldStreamingInsightsAnalyzer::OnAnalysisBegin

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Analyzers/WorldStreamingInsightsAnalyzer.h, строка 19 · prototype

```
void FWorldStreamingInsightsAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0918.md#sym-917567)

<a id="sym-917571"></a>

## FWorldStreamingInsightsAnalyzer::OnEvent

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Analyzers/WorldStreamingInsightsAnalyzer.h, строка 20 · prototype

```
bool FWorldStreamingInsightsAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0918.md#sym-917568)

<a id="sym-917572"></a>

## FWorldStreamingInsightsProvider::FWorldStreamingInsightsProvider

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 8 · function

```
FWorldStreamingInsightsProvider::FWorldStreamingInsightsProvider(TraceServices::IAnalysisSession & InSession)
```

AST · строки 8–11

```
9 Инициализирует — : Session(InSession)
10 Пустое тело функции.
```

<a id="sym-917573"></a>

## FWorldStreamingInsightsProvider::AppendStreamingWorldStart

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 13 · function

```
void FWorldStreamingInsightsProvider::AppendStreamingWorldStart(uint64 InWorldId,const TCHAR * InName,EStreamingWorldNetMode InNetMode,double InTimestamp)
```

AST · строки 13–30

```
15 Вызывает Session.WriteAccessCheck()
17 Если (Worlds.Contains(InWorldId))
19   Вызывает UE_LOGF(LogWorldStreamingInsights, Warning, "Duplicate WorldId 0x%llX (%ls). Previous world data may be corrupt.", InWorldId, InName)
22 Объявляет — FStreamingWorldInfo& StreamingWorldInfo = Worlds.Add(InWorldId);
23 Записывает в StreamingWorldInfo.WorldId значение InWorldId
24 Записывает в StreamingWorldInfo.MapName значение InName
25 Записывает в StreamingWorldInfo.NetMode значение InNetMode
26 Записывает в StreamingWorldInfo.StartTime значение InTimestamp
27 Записывает в StreamingWorldInfo.EndTime значение DBL_MAX
29 Операция — ChangeSerial++
```

<a id="sym-917574"></a>

## FWorldStreamingInsightsProvider::AppendStreamingWorldEnd

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 32 · function

```
void FWorldStreamingInsightsProvider::AppendStreamingWorldEnd(uint64 InWorldId,double InTimestamp)
```

AST · строки 32–61

```
34 Вызывает Session.WriteAccessCheck()
36 Если (FStreamingWorldInfo* StreamingWorldInfoPtr = Worlds.Find(InWorldId))
38   Записывает в StreamingWorldInfoPtr->EndTime значение InTimestamp
40 Иначе
42   Вызывает UE_LOGF(LogWorldStreamingInsights, Warning, "WorldEnd event for unknown WorldId 0x%llX. WorldStart event may have been lost.", InWorldId)
45 Если (TMap<uint64, int32>* ActiveStreamingSourceLookupPtr = ActiveStreamingSourceLookupPerWorld.Find(InWorldId))
47   Если (TArray<FStreamingSourceInfo>* StreamingSourcesPtr = StreamingSourcesPerWorld.Find(InWorldId))
49     Объявляет — TArray<FStreamingSourceInfo>& StreamingSources = *StreamingSourcesPtr;
50     Перебор — for (const TPair<uint64, int32>& Entry : *ActiveStreamingSourceLookupPtr)
52       Объявляет — int32 StreamingSourceIndex = Entry.Value;
53       Вызывает ensure(StreamingSources[StreamingSourceIndex].EndTime == DBL_MAX)
54       Записывает в StreamingSources[StreamingSourceIndex].EndTime значение InTimestamp
57   Вызывает ActiveStreamingSourceLookupPtr->Reset()
60 Операция — ChangeSerial++
```

<a id="sym-917575"></a>

## FWorldStreamingInsightsProvider::AppendStreamingContainerDescription

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 63 · function

```
void FWorldStreamingInsightsProvider::AppendStreamingContainerDescription(uint64 InContainerId,uint64 InWorldId,uint64 InParentId,const TCHAR * InName,const TCHAR * InPackageName,TOptional<FBox> InBounds,TArrayView<const uint64> InTags)
```

AST · строки 63–90

```
65 Вызывает Session.WriteAccessCheck()
67 Объявляет — TMap<uint64, FStreamingContainerInfo>& ContainersMap = ContainersPerWorld.FindOrAdd(InWorldId);
68 Объявляет — FStreamingContainerInfo& StreamingContainerInfo = ContainersMap.Add(InContainerId);
70 Записывает в StreamingContainerInfo.ContainerId значение InContainerId
71 Записывает в StreamingContainerInfo.ParentId значение InParentId
72 Записывает в StreamingContainerInfo.Name значение InName
73 Записывает в StreamingContainerInfo.PackageName значение InPackageName
74 Записывает в StreamingContainerInfo.Bounds значение MoveTemp(InBounds)
75 Записывает в StreamingContainerInfo.Tags значение InTags
77 Если (InParentId != 0)
79   Объявляет — TMap<uint64, TSet<uint64> >& ContainerToChildContainers = ContainerToChildContainersPerWorld.FindOrAdd(InWorldId);
80   Объявляет — TSet<uint64>& ChildContainers = ContainerToChildContainers.FindOrAdd(InParentId);
81   Вызывает ChildContainers.Add(InContainerId)
83 Иначе
85   Объявляет — TSet<uint64>& RootContainers = RootContainersPerWorld.FindOrAdd(InWorldId);
86   Вызывает RootContainers.Add(InContainerId)
89 Операция — ChangeSerial++
```

<a id="sym-917576"></a>

## FWorldStreamingInsightsProvider::AppendStreamingSourceDescription

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 92 · function

```
void FWorldStreamingInsightsProvider::AppendStreamingSourceDescription(uint64 InStreamingSourceId,uint64 InWorldId,const TCHAR * InName)
```

AST · строки 92–114

```
94 Вызывает Session.WriteAccessCheck()
96 Объявляет — TArray<FStreamingSourceInfo>& StreamingSources = StreamingSourcesPerWorld.FindOrAdd(InWorldId);
97 Объявляет — FStreamingSourceInfo& StreamingSourceInfo = StreamingSources.AddDefaulted_GetRef();
99 Записывает в StreamingSourceInfo.SourceId значение InStreamingSourceId
100 Записывает в StreamingSourceInfo.Name значение InName
101 Записывает в StreamingSourceInfo.StartTime значение DBL_MAX
102 Записывает в StreamingSourceInfo.EndTime значение DBL_MAX
104 Объявляет — TMap<uint64, int32>& ActiveStreamingSourcesLookup = ActiveStreamingSourceLookupPerWorld.FindOrAdd(InWorldId);
105 Если (ActiveStreamingSourcesLookup.Contains(InStreamingSourceId))
107   Вызывает UE_LOGF(LogWorldStreamingInsights, Warning, "Duplicate StreamingSourceId 0x%llX for WorldId 0x%llX. Previous source data may be corrupt.", InStreamingSourceId, InWorldId)
109 Вызывает ActiveStreamingSourcesLookup.Add(InStreamingSourceId, StreamingSources.Num() - 1)
111 Вызывает SourceNamesPerWorld.FindOrAdd(InWorldId).Add(InStreamingSourceId, InName)
113 Операция — ChangeSerial++
```

<a id="sym-917577"></a>

## FWorldStreamingInsightsProvider::AppendTagGroup

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 116 · function

```
void FWorldStreamingInsightsProvider::AppendTagGroup(uint64 InGroupId,const TCHAR * InName)
```

AST · строки 116–127

```
118 Вызывает Session.WriteAccessCheck()
120 Объявляет — FStreamingTagGroup& TagGroup = TagGroups.Add(InGroupId);
122 Записывает в TagGroup.GroupId значение InGroupId
123 Записывает в TagGroup.Name значение InName
124 Записывает в TagGroup.UntaggedLabel значение Session.StoreString(FString::Printf(TEXT("<no %s>"), InName))
126 Операция — ChangeSerial++
```

<a id="sym-917578"></a>

## FWorldStreamingInsightsProvider::AppendTag

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 129 · function

```
void FWorldStreamingInsightsProvider::AppendTag(uint64 InTagId,uint64 InTagGroupId,uint64 InParentId,const TCHAR * InName)
```

AST · строки 129–143

```
131 Вызывает Session.WriteAccessCheck()
133 Объявляет — FStreamingTag& Tag = Tags.Add(InTagId);
135 Записывает в Tag.TagId значение InTagId
136 Записывает в Tag.GroupId значение InTagGroupId
137 Записывает в Tag.ParentId значение InParentId
138 Записывает в Tag.Name значение InName
140 Вызывает TagsPerGroup.FindOrAdd(InTagGroupId).Add(InTagId)
142 Операция — ChangeSerial++
```

<a id="sym-917579"></a>

## FWorldStreamingInsightsProvider::AppendStreamingContainerStateChange

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 145 · function

```
void FWorldStreamingInsightsProvider::AppendStreamingContainerStateChange(uint64 InWorldId,double InTimestamp,uint64 InContainerId,EStreamingContainerState InNewState)
```

AST · строки 145–161

```
147 Вызывает Session.WriteAccessCheck()
149 Объявляет — TArray<FStreamingContainerStateChange>& ContainerStateChanges = ContainerStateChangesPerWorld.FindOrAdd(InWorldId);
150 Объявляет — FStreamingContainerStateChange& StateChange = ContainerStateChanges.AddDefaulted_GetRef();
152 Записывает в StateChange.ContainerId значение InContainerId
153 Записывает в StateChange.Timestamp значение InTimestamp
154 Записывает в StateChange.NewState значение InNewState
156 Объявляет — TMap<uint64, TArray<int32> >& ContainerToStateChanges = ContainerToStateChangesPerWorld.FindOrAdd(InWorldId);
157 Объявляет — TArray<int32>& StateChanges = ContainerToStateChanges.FindOrAdd(InContainerId);
158 Вызывает StateChanges.Add(ContainerStateChanges.Num() - 1)
160 Операция — ChangeSerial++
```

<a id="sym-917580"></a>

## FWorldStreamingInsightsProvider::AppendStreamingContainerPriorities

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 163 · function

```
void FWorldStreamingInsightsProvider::AppendStreamingContainerPriorities(uint64 InWorldId,double InTimestamp,TArrayView<const uint64> InContainerIds,TArrayView<const float> InPriorities)
```

AST · строки 163–183

```
165 Вызывает Session.WriteAccessCheck()
167 Вызывает ensure(InContainerIds.Num() == InPriorities.Num())
168 Если (InContainerIds.Num() == 0)
170   Завершает вызов без значения
173 Объявляет — TMap<uint64, TArray<FStreamingContainerPriorityUpdate> >& ContainerPriorities = ContainerPrioritiesPerWorld.FindOrAdd(InWorldId);
174 Цикл — for (int32 Index = 0; Index < InContainerIds.Num(); ++Index)
176   Объявляет — TArray<FStreamingContainerPriorityUpdate>& Updates = ContainerPriorities.FindOrAdd(InContainerIds[Index]);
177   Объявляет — FStreamingContainerPriorityUpdate& Update = Updates.AddDefaulted_GetRef();
178   Записывает в Update.Timestamp значение InTimestamp
179   Записывает в Update.Priority значение InPriorities[Index]
182 Операция — ChangeSerial++
```

<a id="sym-917581"></a>

## FWorldStreamingInsightsProvider::AppendStreamingSourceUpdate

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 185 · function

```
void FWorldStreamingInsightsProvider::AppendStreamingSourceUpdate(uint64 InWorldId,double InTimestamp,uint64 InSourceId,FVector InLocation)
```

AST · строки 185–240

```
187 Вызывает Session.WriteAccessCheck()
189 Объявляет — TArray<FStreamingSourceUpdate>& StreamingSourceUpdates = StreamingSourceUpdatesPerWorld.FindOrAdd(InWorldId);
190 Объявляет — FStreamingSourceUpdate& StreamingSourceUpdate = StreamingSourceUpdates.AddDefaulted_GetRef();
192 Записывает в StreamingSourceUpdate.SourceId значение InSourceId
193 Записывает в StreamingSourceUpdate.Timestamp значение InTimestamp
194 Записывает в StreamingSourceUpdate.Location значение InLocation
196 Объявляет — TMap<uint64, TArray<int32> >& StreamingSourceToUpdates = StreamingSourceToUpdatesPerWorld.FindOrAdd(InWorldId);
197 Объявляет — TArray<int32>& Updates = StreamingSourceToUpdates.FindOrAdd(InSourceId);
198 Вызывает Updates.Add(StreamingSourceUpdates.Num() - 1)
200 Объявляет — TMap<uint64, int32>* ActiveStreamingSourceLookupPtr = ActiveStreamingSourceLookupPerWorld.Find(InWorldId);
201 Объявляет — int32* StreamingSourceIndexPtr = ActiveStreamingSourceLookupPtr ? ActiveStreamingSourceLookupPtr->Find(InSourceId) : nullptr;
203 Если (StreamingSourceIndexPtr)
205   Объявляет — int32 StreamingSourceIndex = *StreamingSourceIndexPtr;
206   Если (TArray<FStreamingSourceInfo>* StreamingSourcesPtr = StreamingSourcesPerWorld.Find(InWorldId))
208     Объявляет — TArray<FStreamingSourceInfo>& StreamingSources = *StreamingSourcesPtr;
209     Если (StreamingSources[StreamingSourceIndex].StartTime == DBL_MAX)
211       Записывает в StreamingSources[StreamingSourceIndex].StartTime значение InTimestamp
215 Иначе
215   Если (TArray<FStreamingSourceInfo>* StreamingSourcesPtr = StreamingSourcesPerWorld.Find(InWorldId))
218     Объявляет — const TMap<uint64, const TCHAR*>* SourceNames = SourceNamesPerWorld.Find(InWorldId);
219     Объявляет — const TCHAR* SourceName = SourceNames ? SourceNames->FindRef(InSourceId) : nullptr;
221     Если (SourceName)
223       Объявляет — TArray<FStreamingSourceInfo>& StreamingSources = *StreamingSourcesPtr;
224       Объявляет — FStreamingSourceInfo& NewInfo = StreamingSources.AddDefaulted_GetRef();
225       Записывает в NewInfo.SourceId значение InSourceId
226       Записывает в NewInfo.Name значение SourceName
227       Записывает в NewInfo.StartTime значение InTimestamp
228       Записывает в NewInfo.EndTime значение DBL_MAX
230       Объявляет — TMap<uint64, int32>& ActiveLookup = ActiveStreamingSourceLookupPerWorld.FindOrAdd(InWorldId);
231       Вызывает ActiveLookup.Add(InSourceId, StreamingSources.Num() - 1)
233     Иначе
235       Вызывает UE_LOGF(LogWorldStreamingInsights, Warning, "StreamingSourceUpdate for unknown SourceId 0x%llX in WorldId 0x%llX. StreamingSourceDesc event may have been lost.", InSourceId, InWorldId)
239 Операция — ChangeSerial++
```

<a id="sym-917582"></a>

## FWorldStreamingInsightsProvider::AppendStreamingSourceDeactivation

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 242 · function

```
void FWorldStreamingInsightsProvider::AppendStreamingSourceDeactivation(uint64 InWorldId,double InTimestamp,uint64 InSourceId)
```

AST · строки 242–262

```
244 Вызывает Session.WriteAccessCheck()
246 Если (TMap<uint64, int32>* ActiveStreamingSourceLookupPtr = ActiveStreamingSourceLookupPerWorld.Find(InWorldId))
248   Если (int32* StreamingSourceIndexPtr = ActiveStreamingSourceLookupPtr->Find(InSourceId))
250     Объявляет — int32 StreamingSourceIndex = *StreamingSourceIndexPtr;
251     Если (TArray<FStreamingSourceInfo>* StreamingSourcesPtr = StreamingSourcesPerWorld.Find(InWorldId))
253       Объявляет — TArray<FStreamingSourceInfo>& StreamingSources = *StreamingSourcesPtr;
254       Вызывает ensure(StreamingSources[StreamingSourceIndex].EndTime == DBL_MAX)
255       Записывает в StreamingSources[StreamingSourceIndex].EndTime значение InTimestamp
258   Вызывает ActiveStreamingSourceLookupPtr->Remove(InSourceId)
261 Операция — ChangeSerial++
```

<a id="sym-917583"></a>

## FWorldStreamingInsightsProvider::AppendPackageNameMapping

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 264 · function

```
void FWorldStreamingInsightsProvider::AppendPackageNameMapping(uint64 InPackageId,const TCHAR * InName)
```

AST · строки 264–270

```
266 Вызывает Session.WriteAccessCheck()
268 Вызывает PackageNames.Add(InPackageId, InName)
269 Операция — ChangeSerial++
```

<a id="sym-917584"></a>

## FWorldStreamingInsightsProvider::AppendContainerDependencies

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 272 · function

```
void FWorldStreamingInsightsProvider::AppendContainerDependencies(uint64 InContainerId,uint64 InWorldId,TArrayView<const uint64> InDependencyIds)
```

AST · строки 272–288

```
274 Вызывает Session.WriteAccessCheck()
276 Если (TMap<uint64, FStreamingContainerInfo>* Containers = ContainersPerWorld.Find(InWorldId))
278   Если (FStreamingContainerInfo* ContainerInfo = Containers->Find(InContainerId))
280     Вызывает ContainerInfo->DependencyPackageIds.Append(InDependencyIds.GetData(), InDependencyIds.Num())
281     Операция — ChangeSerial++
283   Иначе
285     Вызывает UE_LOGF(LogWorldStreamingInsights, Warning, "ContainerDependencies for unknown ContainerId 0x%llX in WorldId 0x%llX. ContainerDescription event may have been lost.", InContainerId, InWorldId)
```

<a id="sym-917585"></a>

## FWorldStreamingInsightsProvider::GetPackageName

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 290 · function

```
const TCHAR * FWorldStreamingInsightsProvider::GetPackageName(uint64 InPackageId) const
```

AST · строки 290–295

```
292 Вызывает Session.ReadAccessCheck()
294 Возвращает PackageNames.FindRef(InPackageId)
```

<a id="sym-917586"></a>

## FWorldStreamingInsightsProvider::GetChangeSerial

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 297 · function

```
uint32 FWorldStreamingInsightsProvider::GetChangeSerial() const
```

AST · строки 297–302

```
299 Вызывает Session.ReadAccessCheck()
301 Возвращает ChangeSerial
```

<a id="sym-917587"></a>

## FWorldStreamingInsightsProvider::GetStreamingWorldCount

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 304 · function

```
uint32 FWorldStreamingInsightsProvider::GetStreamingWorldCount() const
```

AST · строки 304–309

```
306 Вызывает Session.ReadAccessCheck()
308 Возвращает Worlds.Num()
```

<a id="sym-917588"></a>

## FWorldStreamingInsightsProvider::EnumerateStreamingWorlds

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 311 · function

```
void FWorldStreamingInsightsProvider::EnumerateStreamingWorlds(TFunctionRef<void (const FStreamingWorldInfo &)> InCallback) const
```

AST · строки 311–319

```
313 Вызывает Session.ReadAccessCheck()
315 Перебор — for (const TPair<uint64, FStreamingWorldInfo>& Entry : Worlds)
317   Вызывает InCallback(Entry.Value)
```

<a id="sym-917589"></a>

## FWorldStreamingInsightsProvider::EnumerateStreamingWorldsAtTime

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 321 · function

```
void FWorldStreamingInsightsProvider::EnumerateStreamingWorldsAtTime(double InTime,TFunctionRef<void (const FStreamingWorldInfo &)> InCallback) const
```

AST · строки 321–333

```
323 Вызывает Session.ReadAccessCheck()
325 Перебор — for (const TPair<uint64, FStreamingWorldInfo>& Entry : Worlds)
327   Объявляет — const FStreamingWorldInfo& WorldInfo = Entry.Value;
328   Если (InTime >= WorldInfo.StartTime && InTime <= WorldInfo.EndTime)
330     Вызывает InCallback(WorldInfo)
```

<a id="sym-917590"></a>

## FWorldStreamingInsightsProvider::ReadStreamingWorld

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 335 · function

```
bool FWorldStreamingInsightsProvider::ReadStreamingWorld(uint64 InWorldId,TFunctionRef<void (const FStreamingWorldInfo &)> InCallback) const
```

AST · строки 335–345

```
337 Вызывает Session.ReadAccessCheck()
339 Если (const FStreamingWorldInfo* StreamingWorldInfoPtr = Worlds.Find(InWorldId))
341   Вызывает InCallback(*StreamingWorldInfoPtr)
342   Возвращает true
344 Возвращает false
```

<a id="sym-917591"></a>

## FWorldStreamingInsightsProvider::GetStreamingContainerCount

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 347 · function

```
uint32 FWorldStreamingInsightsProvider::GetStreamingContainerCount(uint64 InWorldId) const
```

AST · строки 347–356

```
349 Вызывает Session.ReadAccessCheck()
351 Если (const TMap<uint64, FStreamingContainerInfo>* ContainersPtr = ContainersPerWorld.Find(InWorldId))
353   Возвращает ContainersPtr->Num()
355 Возвращает 0
```

<a id="sym-917592"></a>

## FWorldStreamingInsightsProvider::EnumerateStreamingContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 358 · function

```
void FWorldStreamingInsightsProvider::EnumerateStreamingContainers(uint64 InWorldId,TFunctionRef<void (const FStreamingContainerInfo &)> InCallback) const
```

AST · строки 358–369

```
360 Вызывает Session.ReadAccessCheck()
362 Если (const TMap<uint64, FStreamingContainerInfo>* ContainersPtr = ContainersPerWorld.Find(InWorldId))
364   Перебор — for (const TPair<uint64, FStreamingContainerInfo>& Entry : *ContainersPtr)
366     Вызывает InCallback(Entry.Value)
```

<a id="sym-917593"></a>

## FWorldStreamingInsightsProvider::ReadStreamingContainer

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 371 · function

```
bool FWorldStreamingInsightsProvider::ReadStreamingContainer(uint64 InWorldId,uint64 InContainerId,TFunctionRef<void (const FStreamingContainerInfo &)> InCallback) const
```

AST · строки 371–384

```
373 Вызывает Session.ReadAccessCheck()
375 Если (const TMap<uint64, FStreamingContainerInfo>* ContainersPtr = ContainersPerWorld.Find(InWorldId))
377   Если (const FStreamingContainerInfo* StreamingContainerInfoPtr = ContainersPtr->Find(InContainerId))
379     Вызывает InCallback(*StreamingContainerInfoPtr)
380     Возвращает true
383 Возвращает false
```

<a id="sym-917594"></a>

## FWorldStreamingInsightsProvider::EnumerateChildStreamingContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 386 · function

```
void FWorldStreamingInsightsProvider::EnumerateChildStreamingContainers(uint64 InWorldId,uint64 InContainerId,TFunctionRef<void (const FStreamingContainerInfo &)> InCallback) const
```

AST · строки 386–400

```
388 Вызывает Session.ReadAccessCheck()
390 Если (const TMap<uint64, TSet<uint64> >* ContainerToChildContainersPtr = ContainerToChildContainersPerWorld.Find(InWorldId))
392   Если (const TSet<uint64>* ChildContainersPtr = ContainerToChildContainersPtr->Find(InContainerId))
394     Перебор — for (uint64 ChildContainer : *ChildContainersPtr)
396       Вызывает ReadStreamingContainer(InWorldId, ChildContainer, InCallback)
```

<a id="sym-917595"></a>

## FWorldStreamingInsightsProvider::EnumerateRootStreamingContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 402 · function

```
void FWorldStreamingInsightsProvider::EnumerateRootStreamingContainers(uint64 InWorldId,TFunctionRef<void (const FStreamingContainerInfo &)> InCallback) const
```

AST · строки 402–413

```
404 Вызывает Session.ReadAccessCheck()
406 Если (const TSet<uint64>* RootContainersPtr = RootContainersPerWorld.Find(InWorldId))
408   Перебор — for (const uint64& RootContainer : *RootContainersPtr)
410     Вызывает ReadStreamingContainer(InWorldId, RootContainer, InCallback)
```

<a id="sym-917596"></a>

## FWorldStreamingInsightsProvider::EnumerateStreamingContainerStateChanges

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 415 · function

```
void FWorldStreamingInsightsProvider::EnumerateStreamingContainerStateChanges(uint64 InWorldId,uint64 InContainerId,double InStartTime,double InEndTime,TFunctionRef<void (const FStreamingContainerStateChange &)> InCallback) const
```

AST · строки 415–436

```
417 Вызывает Session.ReadAccessCheck()
419 Если (const TArray<FStreamingContainerStateChange>* ContainerStateChangesPtr = ContainerStateChangesPerWorld.Find(InWorldId))
421   Объявляет — const TArray<FStreamingContainerStateChange>& ContainerStateChanges = *ContainerStateChangesPtr;
422   Если (const TMap<uint64, TArray<int32> >* ContainerToStateChangesPtr = ContainerToStateChangesPerWorld.Find(InWorldId))
424     Если (const TArray<int32>* StateChangesPtr = ContainerToStateChangesPtr->Find(InContainerId))
426       Объявляет — const TArray<int32>& StateChanges = *StateChangesPtr;
427       Объявляет — const int32 StartIndex = Algo::LowerBoundBy(StateChanges, InStartTime, [&ContainerStateChanges](const int32& Index) { return ContainerStateChanges[Index].Timestamp; });
429       Цикл — for (int32 Index = StartIndex; Index < StateChanges.Num() && ContainerStateChanges[StateChanges[Index]].Timestamp <= InEndTime; Index++)
431         Вызывает InCallback(ContainerStateChanges[StateChanges[Index]])
```

<a id="sym-917597"></a>

## FWorldStreamingInsightsProvider::EnumerateStreamingContainerStateChanges::__anon48a41c6b0102

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 427 · function

```
FWorldStreamingInsightsProvider::EnumerateStreamingContainerStateChanges::__anon48a41c6b0102(const int32& Index)
```

Лямбда AST · строки 427–427

```
427 Захват лямбды — [&ContainerStateChanges]
427 Возвращает ContainerStateChanges[Index].Timestamp
```

<a id="sym-917598"></a>

## FWorldStreamingInsightsProvider::GetStreamingContainerStateAtTime

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 438 · function

```
EStreamingContainerState FWorldStreamingInsightsProvider::GetStreamingContainerStateAtTime(uint64 InWorldId,uint64 InContainerId,double InTime) const
```

AST · строки 438–463

```
440 Вызывает Session.ReadAccessCheck()
442 Если (const TArray<FStreamingContainerStateChange>* ContainerStateChangesPtr = ContainerStateChangesPerWorld.Find(InWorldId))
444   Объявляет — const TArray<FStreamingContainerStateChange>& ContainerStateChanges = *ContainerStateChangesPtr;
445   Если (const TMap<uint64, TArray<int32> >* ContainerToStateChangesPtr = ContainerToStateChangesPerWorld.Find(InWorldId))
447     Если (const TArray<int32>* StateChangesPtr = ContainerToStateChangesPtr->Find(InContainerId))
449       Объявляет — const TArray<int32>& StateChanges = *StateChangesPtr;
451       Объявляет — const int32 StateChangeIndex = Algo::UpperBoundBy(StateChanges, InTime, [&ContainerStateChanges](const int32& Index) { return ContainerStateChanges[Index].Timestamp; });
453       Если (StateChangeIndex > 0)
455         Вызывает check(ContainerStateChanges[StateChanges[StateChangeIndex - 1]].Timestamp <= InTime)
456         Возвращает ContainerStateChanges[StateChanges[StateChangeIndex - 1]].NewState
462 Возвращает EStreamingContainerState::Unloaded
```

<a id="sym-917599"></a>

## FWorldStreamingInsightsProvider::GetStreamingContainerStateAtTime::__anon48a41c6b0202

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 451 · function

```
FWorldStreamingInsightsProvider::GetStreamingContainerStateAtTime::__anon48a41c6b0202(const int32& Index)
```

Лямбда AST · строки 451–451

```
451 Захват лямбды — [&ContainerStateChanges]
451 Возвращает ContainerStateChanges[Index].Timestamp
```

<a id="sym-917600"></a>

## FWorldStreamingInsightsProvider::GetStreamingContainerPriorityAtTime

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 465 · function

```
float FWorldStreamingInsightsProvider::GetStreamingContainerPriorityAtTime(uint64 InWorldId,uint64 InContainerId,double InTime) const
```

AST · строки 465–485

```
467 Вызывает Session.ReadAccessCheck()
469 Если (const TMap<uint64, TArray<FStreamingContainerPriorityUpdate> >* ContainerPrioritiesPtr = ContainerPrioritiesPerWorld.Find(InWorldId))
471   Если (const TArray<FStreamingContainerPriorityUpdate>* UpdatesPtr = ContainerPrioritiesPtr->Find(InContainerId))
473     Объявляет — const TArray<FStreamingContainerPriorityUpdate>& Updates = *UpdatesPtr;
474     Объявляет — const int32 UpdateIndex = Algo::UpperBoundBy(Updates, InTime, [](const FStreamingContainerPriorityUpdate& Update) { return Update.Timestamp; });
476     Если (UpdateIndex > 0)
478       Вызывает check(Updates[UpdateIndex - 1].Timestamp <= InTime)
479       Возвращает FMath::Clamp(Updates[UpdateIndex - 1].Priority, 0.0f, 1.0f)
484 Возвращает -1.0f
```

<a id="sym-917601"></a>

## FWorldStreamingInsightsProvider::GetStreamingContainerPriorityAtTime::__anon48a41c6b0302

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 474 · function

```
FWorldStreamingInsightsProvider::GetStreamingContainerPriorityAtTime::__anon48a41c6b0302(const FStreamingContainerPriorityUpdate& Update)
```

Лямбда AST · строки 474–474

```
474 Захват лямбды — []
474 Возвращает Update.Timestamp
```

<a id="sym-917602"></a>

## FWorldStreamingInsightsProvider::EnumerateStreamingSources

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 487 · function

```
void FWorldStreamingInsightsProvider::EnumerateStreamingSources(uint64 InWorldId,TFunctionRef<void (const FStreamingSourceInfo &)> InCallback) const
```

AST · строки 487–498

```
489 Вызывает Session.ReadAccessCheck()
491 Если (const TArray<FStreamingSourceInfo>* StreamingSourcesPtr = StreamingSourcesPerWorld.Find(InWorldId))
493   Перебор — for (const FStreamingSourceInfo& StreamingSource : *StreamingSourcesPtr)
495     Вызывает InCallback(StreamingSource)
```

<a id="sym-917603"></a>

## FWorldStreamingInsightsProvider::EnumerateStreamingSourcesAtTime

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 500 · function

```
void FWorldStreamingInsightsProvider::EnumerateStreamingSourcesAtTime(uint64 InWorldId,double InTime,TFunctionRef<void (const FStreamingSourceInfo &)> InCallback) const
```

AST · строки 500–514

```
502 Вызывает Session.ReadAccessCheck()
504 Если (const TArray<FStreamingSourceInfo>* StreamingSourcesPtr = StreamingSourcesPerWorld.Find(InWorldId))
506   Перебор — for (const FStreamingSourceInfo& StreamingSource : *StreamingSourcesPtr)
508     Если (InTime >= StreamingSource.StartTime && InTime <= StreamingSource.EndTime)
510       Вызывает InCallback(StreamingSource)
```

<a id="sym-917604"></a>

## FWorldStreamingInsightsProvider::ReadStreamingSourceAtTime

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 516 · function

```
bool FWorldStreamingInsightsProvider::ReadStreamingSourceAtTime(uint64 InWorldId,uint64 InSourceId,double InTime,TFunctionRef<void (const FStreamingSourceInfo &)> InCallback) const
```

AST · строки 516–532

```
518 Вызывает Session.ReadAccessCheck()
520 Если (const TArray<FStreamingSourceInfo>* StreamingSourcesPtr = StreamingSourcesPerWorld.Find(InWorldId))
522   Перебор — for (const FStreamingSourceInfo& StreamingSource : *StreamingSourcesPtr)
524     Если (InSourceId == StreamingSource.SourceId && InTime >= StreamingSource.StartTime && InTime <= StreamingSource.EndTime)
526       Вызывает InCallback(StreamingSource)
527       Возвращает true
531 Возвращает false
```

<a id="sym-917605"></a>

## FWorldStreamingInsightsProvider::EnumerateStreamingSourceUpdates

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 534 · function

```
void FWorldStreamingInsightsProvider::EnumerateStreamingSourceUpdates(uint64 InWorldId,uint64 InSourceId,double InStartTime,double InEndTime,TFunctionRef<void (const FStreamingSourceUpdate &)> InCallback) const
```

AST · строки 534–555

```
536 Вызывает Session.ReadAccessCheck()
538 Если (const TArray<FStreamingSourceUpdate>* AllStreamingSourceUpdatesPtr = StreamingSourceUpdatesPerWorld.Find(InWorldId))
540   Объявляет — const TArray<FStreamingSourceUpdate>& AllStreamingSourceUpdates = *AllStreamingSourceUpdatesPtr;
541   Если (const TMap<uint64, TArray<int32> >* StreamingSourceToUpdatesPtr = StreamingSourceToUpdatesPerWorld.Find(InWorldId))
543     Если (const TArray<int32>* StreamingSourceUpdatesPtr = StreamingSourceToUpdatesPtr->Find(InSourceId))
545       Объявляет — const TArray<int32>& StreamingSourceUpdates = *StreamingSourceUpdatesPtr;
546       Объявляет — const int32 StartIndex = Algo::LowerBoundBy(StreamingSourceUpdates, InStartTime, [&AllStreamingSourceUpdates](const int32& Index) { return AllStreamingSourceUpdates[Index].Timestamp; });
548       Цикл — for (int32 Index = StartIndex; Index < StreamingSourceUpdates.Num() && AllStreamingSourceUpdates[StreamingSourceUpdates[Index]].Timestamp <= InEndTime; Index++)
550         Вызывает InCallback(AllStreamingSourceUpdates[StreamingSourceUpdates[Index]])
```

<a id="sym-917606"></a>

## FWorldStreamingInsightsProvider::EnumerateStreamingSourceUpdates::__anon48a41c6b0402

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 546 · function

```
FWorldStreamingInsightsProvider::EnumerateStreamingSourceUpdates::__anon48a41c6b0402(const int32& Index)
```

Лямбда AST · строки 546–546

```
546 Захват лямбды — [&AllStreamingSourceUpdates]
546 Возвращает AllStreamingSourceUpdates[Index].Timestamp
```

<a id="sym-917607"></a>

## FWorldStreamingInsightsProvider::GetStreamingSourceLocationAtTime

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 557 · function

```
FVector FWorldStreamingInsightsProvider::GetStreamingSourceLocationAtTime(uint64 InWorldId,uint64 InSourceId,double InTime) const
```

AST · строки 557–581

```
559 Вызывает Session.ReadAccessCheck()
561 Если (const TArray<FStreamingSourceUpdate>* AllStreamingSourceUpdatesPtr = StreamingSourceUpdatesPerWorld.Find(InWorldId))
563   Объявляет — const TArray<FStreamingSourceUpdate>& AllStreamingSourceUpdates = *AllStreamingSourceUpdatesPtr;
564   Если (const TMap<uint64, TArray<int32> >* StreamingSourceToUpdatesPtr = StreamingSourceToUpdatesPerWorld.Find(InWorldId))
566     Если (const TArray<int32>* StreamingSourceUpdatesPtr = StreamingSourceToUpdatesPtr->Find(InSourceId))
568       Объявляет — const TArray<int32>& StreamingSourceUpdates = *StreamingSourceUpdatesPtr;
569       Объявляет — const int32 SourceUpdateIndex = Algo::UpperBoundBy(StreamingSourceUpdates, InTime, [&AllStreamingSourceUpdates](const int32& Index) { return AllStreamingSourceUpdates[Index].Timestamp; });
571       Если (SourceUpdateIndex > 0)
573         Вызывает check(AllStreamingSourceUpdates[StreamingSourceUpdates[SourceUpdateIndex - 1]].Timestamp <= InTime)
574         Возвращает AllStreamingSourceUpdates[StreamingSourceUpdates[SourceUpdateIndex - 1]].Location
580 Возвращает FVector::ZeroVector
```

<a id="sym-917608"></a>

## FWorldStreamingInsightsProvider::GetStreamingSourceLocationAtTime::__anon48a41c6b0502

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 569 · function

```
FWorldStreamingInsightsProvider::GetStreamingSourceLocationAtTime::__anon48a41c6b0502(const int32& Index)
```

Лямбда AST · строки 569–569

```
569 Захват лямбды — [&AllStreamingSourceUpdates]
569 Возвращает AllStreamingSourceUpdates[Index].Timestamp
```

<a id="sym-917609"></a>

## FWorldStreamingInsightsProvider::EnumerateStreamingTagGroups

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 583 · function

```
void FWorldStreamingInsightsProvider::EnumerateStreamingTagGroups(TFunctionRef<void (const FStreamingTagGroup &)> InCallback) const
```

AST · строки 583–591

```
585 Вызывает Session.ReadAccessCheck()
587 Перебор — for (const TPair<uint64, FStreamingTagGroup>& Entry : TagGroups)
589   Вызывает InCallback(Entry.Value)
```

<a id="sym-917610"></a>

## FWorldStreamingInsightsProvider::ReadStreamingTagGroup

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 593 · function

```
bool FWorldStreamingInsightsProvider::ReadStreamingTagGroup(uint64 InGroupId,TFunctionRef<void (const FStreamingTagGroup &)> InCallback) const
```

AST · строки 593–603

```
595 Вызывает Session.ReadAccessCheck()
597 Если (const FStreamingTagGroup* TagGroup = TagGroups.Find(InGroupId))
599   Вызывает InCallback(*TagGroup)
600   Возвращает true
602 Возвращает false
```

<a id="sym-917611"></a>

## FWorldStreamingInsightsProvider::EnumerateStreamingTagsInGroup

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 605 · function

```
void FWorldStreamingInsightsProvider::EnumerateStreamingTagsInGroup(uint64 InGroupId,TFunctionRef<void (const FStreamingTag &)> InCallback) const
```

AST · строки 605–619

```
607 Вызывает Session.ReadAccessCheck()
609 Если (const TSet<uint64>* TagsSetPtr = TagsPerGroup.Find(InGroupId))
611   Перебор — for (uint64 Tag : *TagsSetPtr)
613     Если (const FStreamingTag* StreamingTagPtr = Tags.Find(Tag))
615       Вызывает InCallback(*StreamingTagPtr)
```

<a id="sym-917612"></a>

## FWorldStreamingInsightsProvider::ReadStreamingTag

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 621 · function

```
bool FWorldStreamingInsightsProvider::ReadStreamingTag(uint64 InTagId,TFunctionRef<void (const FStreamingTag &)> InCallback) const
```

AST · строки 621–631

```
623 Вызывает Session.ReadAccessCheck()
625 Если (const FStreamingTag* StreamingTag = Tags.Find(InTagId))
627   Вызывает InCallback(*StreamingTag)
628   Возвращает true
630 Возвращает false
```

<a id="sym-917613"></a>

## GetWorldStreamingInsightsProviderName

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 633 · function

```
FName GetWorldStreamingInsightsProviderName()
```

AST · строки 633–637

```
635 Объявляет — static const FName Name("WorldStreamingInsightsProvider");
636 Возвращает Name
```

<a id="sym-917614"></a>

## ReadWorldStreamingInsightsProvider

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.cpp, строка 639 · function

```
const IWorldStreamingInsightsProvider * ReadWorldStreamingInsightsProvider(const TraceServices::IAnalysisSession & InSession)
```

AST · строки 639–642

```
641 Возвращает InSession.ReadProvider<IWorldStreamingInsightsProvider>(GetWorldStreamingInsightsProviderName())
```

<a id="sym-917615"></a>

## FWorldStreamingInsightsProvider::FWorldStreamingInsightsProvider

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 11 · prototype

```
FWorldStreamingInsightsProvider::FWorldStreamingInsightsProvider(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0918.md#sym-917572)

<a id="sym-917616"></a>

## FWorldStreamingInsightsProvider::AppendStreamingWorldStart

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 13 · prototype

```
void FWorldStreamingInsightsProvider::AppendStreamingWorldStart(uint64 InWorldId,const TCHAR * InName,EStreamingWorldNetMode InNetMode,double InTimestamp)
```

[Разбор связанной реализации](symbols-0918.md#sym-917573)

<a id="sym-917617"></a>

## FWorldStreamingInsightsProvider::AppendStreamingWorldEnd

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 14 · prototype

```
void FWorldStreamingInsightsProvider::AppendStreamingWorldEnd(uint64 InWorldId,double InTimestamp)
```

[Разбор связанной реализации](symbols-0918.md#sym-917574)

<a id="sym-917618"></a>

## FWorldStreamingInsightsProvider::AppendStreamingContainerDescription

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 15 · prototype

```
void FWorldStreamingInsightsProvider::AppendStreamingContainerDescription(uint64 InContainerId,uint64 InWorldId,uint64 InParentId,const TCHAR * InName,const TCHAR * InPackageName,TOptional<FBox> InBounds,TArrayView<const uint64> InTags)
```

[Разбор связанной реализации](symbols-0918.md#sym-917575)

<a id="sym-917619"></a>

## FWorldStreamingInsightsProvider::AppendStreamingSourceDescription

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 16 · prototype

```
void FWorldStreamingInsightsProvider::AppendStreamingSourceDescription(uint64 InStreamingSourceId,uint64 InWorldId,const TCHAR * InName)
```

[Разбор связанной реализации](symbols-0918.md#sym-917576)

<a id="sym-917620"></a>

## FWorldStreamingInsightsProvider::AppendTagGroup

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 17 · prototype

```
void FWorldStreamingInsightsProvider::AppendTagGroup(uint64 InGroupId,const TCHAR * InName)
```

[Разбор связанной реализации](symbols-0918.md#sym-917577)

<a id="sym-917621"></a>

## FWorldStreamingInsightsProvider::AppendTag

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 18 · prototype

```
void FWorldStreamingInsightsProvider::AppendTag(uint64 InTagId,uint64 InTagGroupId,uint64 InParentId,const TCHAR * InName)
```

[Разбор связанной реализации](symbols-0918.md#sym-917578)

<a id="sym-917622"></a>

## FWorldStreamingInsightsProvider::AppendStreamingContainerStateChange

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 19 · prototype

```
void FWorldStreamingInsightsProvider::AppendStreamingContainerStateChange(uint64 InWorldId,double InTimestamp,uint64 InContainerId,EStreamingContainerState InNewState)
```

[Разбор связанной реализации](symbols-0918.md#sym-917579)

<a id="sym-917623"></a>

## FWorldStreamingInsightsProvider::AppendStreamingContainerPriorities

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 20 · prototype

```
void FWorldStreamingInsightsProvider::AppendStreamingContainerPriorities(uint64 InWorldId,double InTimestamp,TArrayView<const uint64> InContainerIds,TArrayView<const float> InPriorities)
```

[Разбор связанной реализации](symbols-0918.md#sym-917580)

<a id="sym-917624"></a>

## FWorldStreamingInsightsProvider::AppendStreamingSourceUpdate

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 21 · prototype

```
void FWorldStreamingInsightsProvider::AppendStreamingSourceUpdate(uint64 InWorldId,double InTimestamp,uint64 InSourceId,FVector InLocation)
```

[Разбор связанной реализации](symbols-0918.md#sym-917581)

<a id="sym-917625"></a>

## FWorldStreamingInsightsProvider::AppendStreamingSourceDeactivation

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 22 · prototype

```
void FWorldStreamingInsightsProvider::AppendStreamingSourceDeactivation(uint64 InWorldId,double InTimestamp,uint64 InSourceId)
```

[Разбор связанной реализации](symbols-0918.md#sym-917582)

<a id="sym-917626"></a>

## FWorldStreamingInsightsProvider::AppendPackageNameMapping

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 23 · prototype

```
void FWorldStreamingInsightsProvider::AppendPackageNameMapping(uint64 InPackageId,const TCHAR * InName)
```

[Разбор связанной реализации](symbols-0918.md#sym-917583)

<a id="sym-917627"></a>

## FWorldStreamingInsightsProvider::AppendContainerDependencies

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 24 · prototype

```
void FWorldStreamingInsightsProvider::AppendContainerDependencies(uint64 InContainerId,uint64 InWorldId,TArrayView<const uint64> InDependencyIds)
```

[Разбор связанной реализации](symbols-0918.md#sym-917584)

<a id="sym-917628"></a>

## FWorldStreamingInsightsProvider::GetChangeSerial

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 26 · prototype

```
uint32 FWorldStreamingInsightsProvider::GetChangeSerial() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917586)

<a id="sym-917629"></a>

## FWorldStreamingInsightsProvider::GetStreamingWorldCount

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 28 · prototype

```
uint32 FWorldStreamingInsightsProvider::GetStreamingWorldCount() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917587)

<a id="sym-917630"></a>

## FWorldStreamingInsightsProvider::EnumerateStreamingWorlds

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 29 · prototype

```
void FWorldStreamingInsightsProvider::EnumerateStreamingWorlds(TFunctionRef<void (const FStreamingWorldInfo &)> InCallback) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917588)

<a id="sym-917631"></a>

## FWorldStreamingInsightsProvider::EnumerateStreamingWorldsAtTime

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 30 · prototype

```
void FWorldStreamingInsightsProvider::EnumerateStreamingWorldsAtTime(double InTime,TFunctionRef<void (const FStreamingWorldInfo &)> InCallback) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917589)

<a id="sym-917632"></a>

## FWorldStreamingInsightsProvider::ReadStreamingWorld

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 31 · prototype

```
bool FWorldStreamingInsightsProvider::ReadStreamingWorld(uint64 InWorldId,TFunctionRef<void (const FStreamingWorldInfo &)> InCallback) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917590)

<a id="sym-917633"></a>

## FWorldStreamingInsightsProvider::GetStreamingContainerCount

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 33 · prototype

```
uint32 FWorldStreamingInsightsProvider::GetStreamingContainerCount(uint64 InWorldId) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917591)

<a id="sym-917634"></a>

## FWorldStreamingInsightsProvider::EnumerateStreamingContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 34 · prototype

```
void FWorldStreamingInsightsProvider::EnumerateStreamingContainers(uint64 InWorldId,TFunctionRef<void (const FStreamingContainerInfo &)> InCallback) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917592)

<a id="sym-917635"></a>

## FWorldStreamingInsightsProvider::ReadStreamingContainer

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 35 · prototype

```
bool FWorldStreamingInsightsProvider::ReadStreamingContainer(uint64 InWorldId,uint64 InContainerId,TFunctionRef<void (const FStreamingContainerInfo &)> InCallback) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917593)

<a id="sym-917636"></a>

## FWorldStreamingInsightsProvider::EnumerateChildStreamingContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 36 · prototype

```
void FWorldStreamingInsightsProvider::EnumerateChildStreamingContainers(uint64 InWorldId,uint64 InContainerId,TFunctionRef<void (const FStreamingContainerInfo &)> InCallback) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917594)

<a id="sym-917637"></a>

## FWorldStreamingInsightsProvider::EnumerateRootStreamingContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 37 · prototype

```
void FWorldStreamingInsightsProvider::EnumerateRootStreamingContainers(uint64 InWorldId,TFunctionRef<void (const FStreamingContainerInfo &)> InCallback) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917595)

<a id="sym-917638"></a>

## FWorldStreamingInsightsProvider::EnumerateStreamingContainerStateChanges

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 39 · prototype

```
void FWorldStreamingInsightsProvider::EnumerateStreamingContainerStateChanges(uint64 InWorldId,uint64 InContainerId,double InStartTime,double InEndTime,TFunctionRef<void (const FStreamingContainerStateChange &)> InCallback) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917596)

<a id="sym-917639"></a>

## FWorldStreamingInsightsProvider::GetStreamingContainerStateAtTime

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 40 · prototype

```
EStreamingContainerState FWorldStreamingInsightsProvider::GetStreamingContainerStateAtTime(uint64 InWorldId,uint64 InContainerId,double InTime) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917598)

<a id="sym-917640"></a>

## FWorldStreamingInsightsProvider::GetStreamingContainerPriorityAtTime

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 42 · prototype

```
float FWorldStreamingInsightsProvider::GetStreamingContainerPriorityAtTime(uint64 InWorldId,uint64 InContainerId,double InTime) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917600)

<a id="sym-917641"></a>

## FWorldStreamingInsightsProvider::EnumerateStreamingSources

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 44 · prototype

```
void FWorldStreamingInsightsProvider::EnumerateStreamingSources(uint64 InWorldId,TFunctionRef<void (const FStreamingSourceInfo &)> InCallback) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917602)

<a id="sym-917642"></a>

## FWorldStreamingInsightsProvider::EnumerateStreamingSourcesAtTime

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 45 · prototype

```
void FWorldStreamingInsightsProvider::EnumerateStreamingSourcesAtTime(uint64 InWorldId,double InTime,TFunctionRef<void (const FStreamingSourceInfo &)> InCallback) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917603)

<a id="sym-917643"></a>

## FWorldStreamingInsightsProvider::ReadStreamingSourceAtTime

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 46 · prototype

```
bool FWorldStreamingInsightsProvider::ReadStreamingSourceAtTime(uint64 InWorldId,uint64 InSourceId,double InTime,TFunctionRef<void (const FStreamingSourceInfo &)> InCallback) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917604)

<a id="sym-917644"></a>

## FWorldStreamingInsightsProvider::EnumerateStreamingSourceUpdates

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 48 · prototype

```
void FWorldStreamingInsightsProvider::EnumerateStreamingSourceUpdates(uint64 InWorldId,uint64 InSourceId,double InStartTime,double InEndTime,TFunctionRef<void (const FStreamingSourceUpdate &)> InCallback) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917605)

<a id="sym-917645"></a>

## FWorldStreamingInsightsProvider::GetStreamingSourceLocationAtTime

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 49 · prototype

```
FVector FWorldStreamingInsightsProvider::GetStreamingSourceLocationAtTime(uint64 InWorldId,uint64 InSourceId,double InTime) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917607)

<a id="sym-917646"></a>

## FWorldStreamingInsightsProvider::EnumerateStreamingTagGroups

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 51 · prototype

```
void FWorldStreamingInsightsProvider::EnumerateStreamingTagGroups(TFunctionRef<void (const FStreamingTagGroup &)> InCallback) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917609)

<a id="sym-917647"></a>

## FWorldStreamingInsightsProvider::ReadStreamingTagGroup

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 52 · prototype

```
bool FWorldStreamingInsightsProvider::ReadStreamingTagGroup(uint64 InGroupId,TFunctionRef<void (const FStreamingTagGroup &)> InCallback) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917610)

<a id="sym-917648"></a>

## FWorldStreamingInsightsProvider::EnumerateStreamingTagsInGroup

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 54 · prototype

```
void FWorldStreamingInsightsProvider::EnumerateStreamingTagsInGroup(uint64 InGroupId,TFunctionRef<void (const FStreamingTag &)> InCallback) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917611)

<a id="sym-917649"></a>

## FWorldStreamingInsightsProvider::ReadStreamingTag

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 55 · prototype

```
bool FWorldStreamingInsightsProvider::ReadStreamingTag(uint64 InTagId,TFunctionRef<void (const FStreamingTag &)> InCallback) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917612)

<a id="sym-917650"></a>

## FWorldStreamingInsightsProvider::GetPackageName

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Model/WorldStreamingInsightsProvider.h, строка 57 · prototype

```
const TCHAR * FWorldStreamingInsightsProvider::GetPackageName(uint64 InPackageId) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917585)

<a id="sym-917651"></a>

## FAllocationsMemorySource::FAllocationsMemorySource

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.cpp, строка 19 · function

```
FAllocationsMemorySource::FAllocationsMemorySource(const TraceServices::IAllocationsProvider & InAllocationsProvider,const TraceServices::IMetadataProvider & InMetadataProvider,const TraceServices::IDefinitionProvider & InDefinitionProvider)
```

AST · строки 19–27

```
23 Инициализирует — : AllocationsProvider(InAllocationsProvider) , MetadataProvider(InMetadataProvider) , DefinitionProvider(InDefinitionProvider)
26 Пустое тело функции.
```

<a id="sym-917652"></a>

## FAllocationsMemorySource::~FAllocationsMemorySource

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.cpp, строка 29 · function

```
FAllocationsMemorySource::~FAllocationsMemorySource()
```

Передаёт управление CancelActiveQuery без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает CancelActiveQuery()
```

<a id="sym-917653"></a>

## FAllocationsMemorySource::IsSnapshotReady

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.cpp, строка 34 · function

```
bool FAllocationsMemorySource::IsSnapshotReady() const
```

Результат определяет оператор == для левого операнда State и правого операнда EState::SnapshotReady.

AST · строки 34–37

```
36 Возвращает State == EState::SnapshotReady
```

<a id="sym-917654"></a>

## FAllocationsMemorySource::Tick

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.cpp, строка 39 · function

```
bool FAllocationsMemorySource::Tick(double InCurrentTime)
```

AST · строки 39–66

```
41 Объявляет — const int64 CurrentBucket = FMath::RoundToInt64(InCurrentTime * (1000.0 / TimeQuantizationMs));
44 Если (State == EState::SnapshotPending && CurrentBucket != LastQueriedBucket)
46   Вызывает CancelActiveQuery()
49 Если (State == EState::NoSnapshot || (State == EState::SnapshotReady && CurrentBucket != LastQueriedBucket))
51   Вызывает StartQuery(InCurrentTime)
52   Записывает в LastQueriedBucket значение CurrentBucket
53   Возвращает false
56 Если (State == EState::SnapshotPending)
58   Вызывает ProcessResults()
59   Если (State == EState::SnapshotReady)
61     Возвращает true
65 Возвращает false
```

<a id="sym-917655"></a>

## FAllocationsMemorySource::GetCachedSnapshot

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.cpp, строка 68 · function

```
const TMap<FString,FPackageMemoryBreakdown> & FAllocationsMemorySource::GetCachedSnapshot() const
```

Границы Ctags · строки 68–71

```
70 Возвращает CachedSnapshot
```

<a id="sym-917656"></a>

## FAllocationsMemorySource::StartQuery

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.cpp, строка 73 · function

```
void FAllocationsMemorySource::StartQuery(double InTime)
```

AST · строки 73–106

```
75 Если (!bMetadataResolved)
77   Объявляет — TraceServices::FProviderReadScopeLock MetaLock(MetadataProvider);
78   Записывает в AssetMetadataType значение MetadataProvider.GetRegisteredMetadataType(FName(TEXT("Asset")))
79   Если (AssetMetadataType != TraceServices::IMetadataProvider::InvalidMetadataType)
81     Записывает в AssetSchema значение MetadataProvider.GetRegisteredMetadataSchema(AssetMetadataType)
82     Записывает в bMetadataResolved значение true
86 Если (AssetMetadataType == TraceServices::IMetadataProvider::InvalidMetadataType || !AssetSchema)
88   Записывает в State значение EState::SnapshotReady
89   Вызывает CachedSnapshot.Reset()
90   Завершает вызов без значения
93 Объявляет — TraceServices::FProviderReadScopeLock AllocLock(AllocationsProvider);
95 Объявляет — TraceServices::IAllocationsProvider::FQueryParams Params;
96 Записывает в Params.Rule значение TraceServices::IAllocationsProvider::EQueryRule::aAf
97 Записывает в Params.TimeA значение InTime
98 Записывает в Params.TimeB значение 0.0
99 Записывает в Params.TimeC значение 0.0
100 Записывает в Params.TimeD значение 0.0
102 Записывает в ActiveQueryHandle значение AllocationsProvider.StartQuery(Params)
103 Записывает в LastQueriedTime значение InTime
104 Вызывает PendingSnapshot.Reset()
105 Записывает в State значение EState::SnapshotPending
```

<a id="sym-917657"></a>

## FAllocationsMemorySource::ProcessResults

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.cpp, строка 108 · function

```
void FAllocationsMemorySource::ProcessResults()
```

AST · строки 108–170

```
110 Объявляет — TraceServices::FProviderReadScopeLock AllocLock(AllocationsProvider);
112 Объявляет — TraceServices::IAllocationsProvider::FQueryStatus Status = AllocationsProvider.PollQuery(ActiveQueryHandle);
114 Если (Status.Status == TraceServices::IAllocationsProvider::EQueryStatus::Available)
116   Объявляет — TraceServices::FProviderReadScopeLock MetaLock(MetadataProvider);
117   Объявляет — TraceServices::FProviderReadScopeLock DefLock(DefinitionProvider);
119   Объявляет — TraceServices::IAllocationsProvider::FQueryResult Result = Status.NextResult();
120   Цикл с условием — while (Result.IsValid())
122     Объявляет — const uint32 Num = Result->Num();
123     Цикл — for (uint32 i = 0; i < Num; ++i)
125       Объявляет — const TraceServices::IAllocationsProvider::FAllocation* Alloc = Result->Get(i);
126       Если (!Alloc || Alloc->IsHeap())
128         Переходит к следующей итерации — continue;
131       Объявляет — const uint32 MetadataId = Alloc->GetMetadataId();
132       Если (MetadataId == TraceServices::IMetadataProvider::InvalidMetadataId)
134         Переходит к следующей итерации — continue;
137       Вызывает MetadataProvider.EnumerateMetadata( Alloc->GetAllocThreadId(), MetadataId, [this, Alloc](uint32 StackDepth, uint16 Type, const void* Data, uint32 Size) -> bool { if (Type == AssetMetadataType) { const auto Reader = AssetSchema->Reader(); const auto* PackageNameRef = Reader.GetValueAs<UE::Trace::FEventRef32>(static_cast<const uint8*>(Data), 2); const TraceServices::FStringDefinition* PackageDef = PackageNameRef ? DefinitionProvider.Get<TraceServices::FStringDefinition>(*PackageNameRef) : nullptr; if (PackageDef && PackageDef->Display) { FString PackageName(PackageDef->Display); FPackageMemoryBreakdown& Entry = PendingSnapshot.FindOrAdd(PackageName); Entry.TotalBytes += Alloc->GetSize(); } return false; } return true; })
160     Записывает в Result значение Status.NextResult()
164 Если (Status.Status == TraceServices::IAllocationsProvider::EQueryStatus::Done)
166   Записывает в CachedSnapshot значение MoveTemp(PendingSnapshot)
167   Вызывает PendingSnapshot.Reset()
168   Записывает в State значение EState::SnapshotReady
```

<a id="sym-917658"></a>

## FAllocationsMemorySource::ProcessResults::__anon0ac8acc70102

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.cpp, строка 140 · function

```
bool FAllocationsMemorySource::ProcessResults::__anon0ac8acc70102(uint32 StackDepth, uint16 Type, const void* Data, uint32 Size)
```

Лямбда AST · строки 140–157

```
139 Захват лямбды — [this, Alloc]
141 Если (Type == AssetMetadataType)
143   Объявляет — const auto Reader = AssetSchema->Reader();
144   Объявляет — const auto* PackageNameRef = Reader.GetValueAs<UE::Trace::FEventRef32>(static_cast<const uint8*>(Data), 2);
145   Объявляет — const TraceServices::FStringDefinition* PackageDef = PackageNameRef ? DefinitionProvider.Get<TraceServices::FStringDefinition>(*PackageNameRef) : nullptr;
147   Если (PackageDef && PackageDef->Display)
149     Объявляет — FString PackageName(PackageDef->Display);
150     Объявляет — FPackageMemoryBreakdown& Entry = PendingSnapshot.FindOrAdd(PackageName);
151     Обновляет Entry.TotalBytes операцией += с Alloc->GetSize()
154   Возвращает false
156 Возвращает true
```

<a id="sym-917659"></a>

## FAllocationsMemorySource::CancelActiveQuery

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.cpp, строка 172 · function

```
void FAllocationsMemorySource::CancelActiveQuery()
```

AST · строки 172–181

```
174 Если (State == EState::SnapshotPending)
176   Объявляет — TraceServices::FProviderReadScopeLock AllocLock(AllocationsProvider);
177   Вызывает AllocationsProvider.CancelQuery(ActiveQueryHandle)
178   Вызывает PendingSnapshot.Reset()
179   Записывает в State значение EState::NoSnapshot
```

<a id="sym-917660"></a>

## FContainerMemoryEstimator::Init

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.cpp, строка 187 · function

```
void FContainerMemoryEstimator::Init(const TraceServices::IAnalysisSession & InSession,const IWorldStreamingInsightsProvider & InStreamingProvider)
```

AST · строки 187–206

```
191 Записывает в Session значение &InSession
192 Записывает в StreamingProvider значение &InStreamingProvider
194 Объявляет — const TraceServices::IAllocationsProvider* AllocationsProvider = TraceServices::ReadAllocationsProvider(InSession);
195 Объявляет — const TraceServices::IMetadataProvider* MetadataProvider = TraceServices::ReadMetadataProvider(InSession);
196 Объявляет — const TraceServices::IDefinitionProvider* DefinitionProvider = TraceServices::ReadDefinitionProvider(InSession);
198 Если (AllocationsProvider && MetadataProvider && DefinitionProvider)
200   Записывает в MemorySource значение MakeUnique<FAllocationsMemorySource>(*AllocationsProvider, *MetadataProvider, *DefinitionProvider)
202 Иначе
204   Вызывает UE_LOGF(LogWorldStreamingInsights, Log, "Memory source unavailable; capture with -trace=memalloc,metadata,assetmetadata to enable memory analysis.")
```

<a id="sym-917661"></a>

## FContainerMemoryEstimator::Shutdown

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.cpp, строка 208 · function

```
void FContainerMemoryEstimator::Shutdown()
```

AST · строки 208–218

```
210 Вызывает MemorySource.Reset()
211 Записывает в Session значение nullptr
212 Записывает в StreamingProvider значение nullptr
214 Вызывает ContainerPackageSets.Empty()
215 Вызывает IncludedContainerIds.Empty()
216 Вызывает PackageRefCounts.Empty()
217 Вызывает ContainerMemoryResults.Empty()
```

<a id="sym-917662"></a>

## FContainerMemoryEstimator::Tick

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.cpp, строка 220 · function

```
void FContainerMemoryEstimator::Tick(double InCurrentTime,uint64 InWorldId)
```

AST · строки 220–274

```
222 Если (!Session || !StreamingProvider || !MemorySource)
224   Завершает вызов без значения
227 Если (InWorldId != CurrentWorldId)
229   Записывает в CurrentWorldId значение InWorldId
230   Записывает в bDependencyGraphDirty значение true
233 Объявляет — const uint32 ProviderSerial = StreamingProvider->GetChangeSerial();
234 Если (ProviderSerial != LastStreamingChangeSerial)
236   Записывает в LastStreamingChangeSerial значение ProviderSerial
237   Записывает в bDependencyGraphDirty значение true
240 Если (bDependencyGraphDirty)
242   Вызывает BuildDependencyGraph()
243   Записывает в bDependencyGraphDirty значение false
244   Записывает в bRefCountsDirty значение true
246   Записывает в LastInclusionBucket значение INT64_MIN
249 Объявляет — static constexpr double InclusionQuantizationMs = 100.0;
250 Объявляет — const int64 CurrentBucket = FMath::RoundToInt64(InCurrentTime * (1000.0 / InclusionQuantizationMs));
251 Если (CurrentBucket != LastInclusionBucket)
253   Записывает в LastInclusionBucket значение CurrentBucket
254   Если (UpdateIncludedContainers(InCurrentTime))
256     Записывает в bRefCountsDirty значение true
260 Объявляет — bool bNeedsRecompute = false;
261 Если (bRefCountsDirty)
263   Вызывает RecomputeRefCounts()
264   Записывает в bRefCountsDirty значение false
265   Записывает в bNeedsRecompute значение true
268 Объявляет — const bool bSnapshotChanged = MemorySource->Tick(InCurrentTime);
270 Если ((bSnapshotChanged || bNeedsRecompute) && MemorySource->IsSnapshotReady())
272   Вызывает ComputeContainerMemory()
```

<a id="sym-917663"></a>

## FContainerMemoryEstimator::IsReady

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.cpp, строка 276 · function

```
bool FContainerMemoryEstimator::IsReady() const
```

AST · строки 276–279

```
278 Возвращает MemorySource && MemorySource->IsSnapshotReady() && !ContainerMemoryResults.IsEmpty()
```

<a id="sym-917664"></a>

## FContainerMemoryEstimator::GetContainerMemoryData

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.cpp, строка 281 · function

```
const FContainerMemoryData * FContainerMemoryEstimator::GetContainerMemoryData(uint64 InContainerId) const
```

Возвращает результат ContainerMemoryResults.Find с аргументами InContainerId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает ContainerMemoryResults.Find(InContainerId)
```

<a id="sym-917665"></a>

## FContainerMemoryEstimator::BuildDependencyGraph

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.cpp, строка 286 · function

```
void FContainerMemoryEstimator::BuildDependencyGraph()
```

AST · строки 286–313

```
288 Вызывает ContainerPackageSets.Reset()
289 Вызывает IncludedContainerIds.Reset()
291 Вызывает StreamingProvider->EnumerateStreamingContainers(CurrentWorldId, [this](const FStreamingContainerInfo& Container) { if (Container.DependencyPackageIds.IsEmpty()) { return; } TSet<FString> DependencyNames; DependencyNames.Reserve(Container.DependencyPackageIds.Num()); for (const uint64 DependencyId : Container.DependencyPackageIds) { const TCHAR* Name = StreamingProvider->GetPackageName(DependencyId); if (Name) { DependencyNames.Add(FString(Name)); } } if (!DependencyNames.IsEmpty()) { ContainerPackageSets.Add(Container.ContainerId, MoveTemp(DependencyNames)); } })
```

<a id="sym-917666"></a>

## FContainerMemoryEstimator::BuildDependencyGraph::__anon0ac8acc70202

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.cpp, строка 292 · function

```
FContainerMemoryEstimator::BuildDependencyGraph::__anon0ac8acc70202(const FStreamingContainerInfo& Container)
```

Лямбда AST · строки 292–312

```
291 Захват лямбды — [this]
293 Если (Container.DependencyPackageIds.IsEmpty())
295   Завершает вызов без значения
298 Объявляет — TSet<FString> DependencyNames;
299 Вызывает DependencyNames.Reserve(Container.DependencyPackageIds.Num())
300 Перебор — for (const uint64 DependencyId : Container.DependencyPackageIds)
302   Объявляет — const TCHAR* Name = StreamingProvider->GetPackageName(DependencyId);
303   Если (Name)
305     Вызывает DependencyNames.Add(FString(Name))
308 Если (!DependencyNames.IsEmpty())
310   Вызывает ContainerPackageSets.Add(Container.ContainerId, MoveTemp(DependencyNames))
```

<a id="sym-917667"></a>

## FContainerMemoryEstimator::UpdateIncludedContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.cpp, строка 315 · function

```
bool FContainerMemoryEstimator::UpdateIncludedContainers(double InCurrentTime)
```

AST · строки 315–335

```
317 Объявляет — TSet<uint64> PreviousIncluded = MoveTemp(IncludedContainerIds);
318 Вызывает IncludedContainerIds.Reset()
320 Вызывает StreamingProvider->EnumerateStreamingContainers(CurrentWorldId, [this, InCurrentTime](const FStreamingContainerInfo& Container) { if (!ContainerPackageSets.Contains(Container.ContainerId)) { return; } EStreamingContainerState State = StreamingProvider->GetStreamingContainerStateAtTime(CurrentWorldId, Container.ContainerId, InCurrentTime); if (State != EStreamingContainerState::Unloaded) { IncludedContainerIds.Add(Container.ContainerId); } })
334 Возвращает IncludedContainerIds.Num() != PreviousIncluded.Num() || !IncludedContainerIds.Includes(PreviousIncluded)
```

<a id="sym-917668"></a>

## FContainerMemoryEstimator::UpdateIncludedContainers::__anon0ac8acc70302

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.cpp, строка 321 · function

```
FContainerMemoryEstimator::UpdateIncludedContainers::__anon0ac8acc70302(const FStreamingContainerInfo& Container)
```

Лямбда AST · строки 321–332

```
320 Захват лямбды — [this, InCurrentTime]
322 Если (!ContainerPackageSets.Contains(Container.ContainerId))
324   Завершает вызов без значения
327 Объявляет — EStreamingContainerState State = StreamingProvider->GetStreamingContainerStateAtTime(CurrentWorldId, Container.ContainerId, InCurrentTime);
328 Если (State != EStreamingContainerState::Unloaded)
330   Вызывает IncludedContainerIds.Add(Container.ContainerId)
```

<a id="sym-917669"></a>

## FContainerMemoryEstimator::RecomputeRefCounts

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.cpp, строка 337 · function

```
void FContainerMemoryEstimator::RecomputeRefCounts()
```

AST · строки 337–351

```
339 Вызывает PackageRefCounts.Reset()
341 Перебор — for (const uint64 ContainerId : IncludedContainerIds)
343   Если (const TSet<FString>* DependencySet = ContainerPackageSets.Find(ContainerId))
345     Перебор — for (const FString& PackageName : *DependencySet)
347       Операция — PackageRefCounts.FindOrAdd(PackageName)++
```

<a id="sym-917670"></a>

## FContainerMemoryEstimator::ComputeContainerMemory

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.cpp, строка 353 · function

```
void FContainerMemoryEstimator::ComputeContainerMemory()
```

AST · строки 353–402

```
355 Вызывает ContainerMemoryResults.Reset()
356 Записывает в MaxContainerMemory значение 0
357 Записывает в MaxContainerUniqueMemory значение 0
358 Записывает в MaxContainerSharedMemory значение 0
360 Объявляет — const TMap<FString, FPackageMemoryBreakdown>& Snapshot = MemorySource->GetCachedSnapshot();
362 Перебор — for (const uint64 ContainerId : IncludedContainerIds)
364   Объявляет — const TSet<FString>* DependencySetPtr = ContainerPackageSets.Find(ContainerId);
365   Если (!DependencySetPtr)
367     Переходит к следующей итерации — continue;
369   Объявляет — const TSet<FString>& DependencySet = *DependencySetPtr;
371   Объявляет — FContainerMemoryData& ContainerData = ContainerMemoryResults.Add(ContainerId);
372   Записывает в ContainerData.TotalPackageCount значение DependencySet.Num()
374   Перебор — for (const FString& PackageName : DependencySet)
376     Объявляет — const FPackageMemoryBreakdown* Breakdown = Snapshot.Find(PackageName);
377     Если (!Breakdown || Breakdown->TotalBytes <= 0)
379       Переходит к следующей итерации — continue;
382     Объявляет — const int32 RefCount = PackageRefCounts.FindRef(PackageName);
383     Объявляет — const bool bIsUnique = (RefCount == 1);
385     Если (bIsUnique)
387       Обновляет ContainerData.UniqueMemoryBytes операцией += с Breakdown->TotalBytes
388       Операция — ContainerData.UniquePackageCount++
390     Иначе
392       Обновляет ContainerData.SharedMemoryBytes операцией += с Breakdown->TotalBytes
393       Операция — ContainerData.SharedPackageCount++
397   Записывает в ContainerData.TotalMemoryBytes значение ContainerData.UniqueMemoryBytes + ContainerData.SharedMemoryBytes
398   Записывает в MaxContainerMemory значение FMath::Max(MaxContainerMemory, ContainerData.TotalMemoryBytes)
399   Записывает в MaxContainerUniqueMemory значение FMath::Max(MaxContainerUniqueMemory, ContainerData.UniqueMemoryBytes)
400   Записывает в MaxContainerSharedMemory значение FMath::Max(MaxContainerSharedMemory, ContainerData.SharedMemoryBytes)
```

<a id="sym-917671"></a>

## FContainerMemoryEstimator::HasMemorySource

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.cpp, строка 404 · function

```
bool FContainerMemoryEstimator::HasMemorySource() const
```

Результат определяет оператор != для левого операнда MemorySource и правого операнда nullptr.

AST · строки 404–407

```
406 Возвращает MemorySource != nullptr
```

<a id="sym-917672"></a>

## FContainerMemoryEstimator::IsMemorySourceReady

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.cpp, строка 409 · function

```
bool FContainerMemoryEstimator::IsMemorySourceReady() const
```

AST · строки 409–412

```
411 Возвращает MemorySource && MemorySource->IsSnapshotReady()
```

<a id="sym-917673"></a>

## FContainerMemoryEstimator::HasDependencyData

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.cpp, строка 414 · function

```
bool FContainerMemoryEstimator::HasDependencyData() const
```

AST · строки 414–417

```
416 Возвращает !ContainerPackageSets.IsEmpty()
```

<a id="sym-917674"></a>

## FContainerMemoryEstimator::HasDependencyDataForContainer

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.cpp, строка 419 · function

```
bool FContainerMemoryEstimator::HasDependencyDataForContainer(uint64 InContainerId) const
```

Возвращает результат ContainerPackageSets.Contains с аргументами InContainerId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–422

```
421 Возвращает ContainerPackageSets.Contains(InContainerId)
```

<a id="sym-917675"></a>

## FContainerMemoryEstimator::IsContainerIncluded

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.cpp, строка 424 · function

```
bool FContainerMemoryEstimator::IsContainerIncluded(uint64 InContainerId) const
```

Возвращает результат IncludedContainerIds.Contains с аргументами InContainerId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–427

```
426 Возвращает IncludedContainerIds.Contains(InContainerId)
```

<a id="sym-917676"></a>

## FContainerMemoryEstimator::EnumerateContainerPackages

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.cpp, строка 429 · function

```
void FContainerMemoryEstimator::EnumerateContainerPackages(uint64 InContainerId,TFunctionRef<void (const FString &,int32)> InCallback) const
```

AST · строки 429–442

```
431 Если (const TSet<FString>* DependencySet = ContainerPackageSets.Find(InContainerId))
433   Перебор — for (const FString& PackageName : *DependencySet)
435     Объявляет — const int32 RefCount = PackageRefCounts.FindRef(PackageName);
436     Если (RefCount > 0)
438       Вызывает InCallback(PackageName, RefCount)
```

<a id="sym-917677"></a>

## IContainerMemorySource::~IContainerMemorySource

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 46 · prototype

```
IContainerMemorySource::~IContainerMemorySource()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-917678"></a>

## IContainerMemorySource::IsSnapshotReady

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 49 · prototype

```
bool IContainerMemorySource::IsSnapshotReady() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917679"></a>

## IContainerMemorySource::Tick

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 53 · prototype

```
bool IContainerMemorySource::Tick(double InCurrentTime)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917680"></a>

## IContainerMemorySource::GetCachedSnapshot

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 56 · prototype

```
const TMap<FString,FPackageMemoryBreakdown> & IContainerMemorySource::GetCachedSnapshot() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917681"></a>

## IContainerMemorySource::GetLastQueriedTime

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 59 · prototype

```
double IContainerMemorySource::GetLastQueriedTime() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917682"></a>

## FAllocationsMemorySource::FAllocationsMemorySource

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 69 · prototype

```
FAllocationsMemorySource::FAllocationsMemorySource(const TraceServices::IAllocationsProvider & InAllocationsProvider,const TraceServices::IMetadataProvider & InMetadataProvider,const TraceServices::IDefinitionProvider & InDefinitionProvider)
```

[Разбор связанной реализации](symbols-0918.md#sym-917651)

<a id="sym-917683"></a>

## FAllocationsMemorySource::~FAllocationsMemorySource

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 73 · prototype

```
FAllocationsMemorySource::~FAllocationsMemorySource()
```

[Разбор связанной реализации](symbols-0918.md#sym-917652)

<a id="sym-917684"></a>

## FAllocationsMemorySource::IsSnapshotReady

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 75 · prototype

```
bool FAllocationsMemorySource::IsSnapshotReady() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917653)

<a id="sym-917685"></a>

## FAllocationsMemorySource::Tick

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 76 · prototype

```
bool FAllocationsMemorySource::Tick(double InCurrentTime)
```

[Разбор связанной реализации](symbols-0918.md#sym-917654)

<a id="sym-917686"></a>

## FAllocationsMemorySource::GetCachedSnapshot

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 77 · prototype

```
const TMap<FString,FPackageMemoryBreakdown> & FAllocationsMemorySource::GetCachedSnapshot() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917655)

<a id="sym-917687"></a>

## FAllocationsMemorySource::GetLastQueriedTime

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 78 · function

```
double FAllocationsMemorySource::GetLastQueriedTime() const
```

AST · строки 78–78

```
78 Возвращает LastQueriedTime
```

<a id="sym-917688"></a>

## FAllocationsMemorySource::StartQuery

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 88 · prototype

```
void FAllocationsMemorySource::StartQuery(double InTime)
```

[Разбор связанной реализации](symbols-0918.md#sym-917656)

<a id="sym-917689"></a>

## FAllocationsMemorySource::ProcessResults

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 89 · prototype

```
void FAllocationsMemorySource::ProcessResults()
```

[Разбор связанной реализации](symbols-0918.md#sym-917657)

<a id="sym-917690"></a>

## FAllocationsMemorySource::CancelActiveQuery

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 90 · prototype

```
void FAllocationsMemorySource::CancelActiveQuery()
```

[Разбор связанной реализации](symbols-0918.md#sym-917659)

<a id="sym-917691"></a>

## FContainerMemoryEstimator::Init

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 120 · prototype

```
void FContainerMemoryEstimator::Init(const TraceServices::IAnalysisSession & InSession,const IWorldStreamingInsightsProvider & InStreamingProvider)
```

[Разбор связанной реализации](symbols-0918.md#sym-917660)

<a id="sym-917692"></a>

## FContainerMemoryEstimator::Shutdown

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 124 · prototype

```
void FContainerMemoryEstimator::Shutdown()
```

[Разбор связанной реализации](symbols-0918.md#sym-917661)

<a id="sym-917693"></a>

## FContainerMemoryEstimator::Tick

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 128 · prototype

```
void FContainerMemoryEstimator::Tick(double InCurrentTime,uint64 InWorldId)
```

[Разбор связанной реализации](symbols-0918.md#sym-917662)

Комментарий исходника

```
Drive the estimator. Call each tick with the current scrubber time and world ID.
Caller must hold FAnalysisSessionReadScope.
```

<a id="sym-917694"></a>

## FContainerMemoryEstimator::IsReady

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 131 · prototype

```
bool FContainerMemoryEstimator::IsReady() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917663)

Комментарий исходника

```
Results - valid after Tick() when IsReady() returns true.
```

<a id="sym-917695"></a>

## FContainerMemoryEstimator::GetContainerMemoryData

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 132 · prototype

```
const FContainerMemoryData * FContainerMemoryEstimator::GetContainerMemoryData(uint64 InContainerId) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917664)

<a id="sym-917696"></a>

## FContainerMemoryEstimator::GetMaxContainerMemory

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 133 · function

```
int64 FContainerMemoryEstimator::GetMaxContainerMemory() const
```

AST · строки 133–133

```
133 Возвращает MaxContainerMemory
```

<a id="sym-917697"></a>

## FContainerMemoryEstimator::GetMaxContainerUniqueMemory

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 134 · function

```
int64 FContainerMemoryEstimator::GetMaxContainerUniqueMemory() const
```

AST · строки 134–134

```
134 Возвращает MaxContainerUniqueMemory
```

<a id="sym-917698"></a>

## FContainerMemoryEstimator::GetMaxContainerSharedMemory

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 135 · function

```
int64 FContainerMemoryEstimator::GetMaxContainerSharedMemory() const
```

AST · строки 135–135

```
135 Возвращает MaxContainerSharedMemory
```

<a id="sym-917699"></a>

## FContainerMemoryEstimator::GetLastQueriedTime

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 137 · function

```
double FContainerMemoryEstimator::GetLastQueriedTime() const
```

AST · строки 137–137

```
137 Возвращает MemorySource ? MemorySource->GetLastQueriedTime() : 0.0
```

<a id="sym-917700"></a>

## FContainerMemoryEstimator::EnumerateContainerPackages

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 138 · prototype

```
void FContainerMemoryEstimator::EnumerateContainerPackages(uint64 InContainerId,TFunctionRef<void (const FString & PackageName,int32 RefCount)> InCallback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-917701"></a>

## FContainerMemoryEstimator::HasMemorySource

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 141 · prototype

```
bool FContainerMemoryEstimator::HasMemorySource() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917671)

Комментарий исходника

```
Diagnostic state - for UI messaging when memory data is unavailable.
```

<a id="sym-917702"></a>

## FContainerMemoryEstimator::IsMemorySourceReady

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 142 · prototype

```
bool FContainerMemoryEstimator::IsMemorySourceReady() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917672)

<a id="sym-917703"></a>

## FContainerMemoryEstimator::HasDependencyData

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 143 · prototype

```
bool FContainerMemoryEstimator::HasDependencyData() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917673)

<a id="sym-917704"></a>

## FContainerMemoryEstimator::HasDependencyDataForContainer

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 144 · prototype

```
bool FContainerMemoryEstimator::HasDependencyDataForContainer(uint64 InContainerId) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917674)

<a id="sym-917705"></a>

## FContainerMemoryEstimator::IsContainerIncluded

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 145 · prototype

```
bool FContainerMemoryEstimator::IsContainerIncluded(uint64 InContainerId) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917675)

<a id="sym-917706"></a>

## FContainerMemoryEstimator::BuildDependencyGraph

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 148 · prototype

```
void FContainerMemoryEstimator::BuildDependencyGraph()
```

[Разбор связанной реализации](symbols-0918.md#sym-917665)

<a id="sym-917707"></a>

## FContainerMemoryEstimator::UpdateIncludedContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 149 · prototype

```
bool FContainerMemoryEstimator::UpdateIncludedContainers(double InCurrentTime)
```

[Разбор связанной реализации](symbols-0918.md#sym-917667)

<a id="sym-917708"></a>

## FContainerMemoryEstimator::RecomputeRefCounts

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 150 · prototype

```
void FContainerMemoryEstimator::RecomputeRefCounts()
```

[Разбор связанной реализации](symbols-0918.md#sym-917669)

<a id="sym-917709"></a>

## FContainerMemoryEstimator::ComputeContainerMemory

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/ContainerMemoryEstimator.h, строка 151 · prototype

```
void FContainerMemoryEstimator::ComputeContainerMemory()
```

[Разбор связанной реализации](symbols-0918.md#sym-917670)

<a id="sym-917710"></a>

## PopulateDrilldownPackages

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 31 · function

```
void PopulateDrilldownPackages(FMemoryDrilldownSource & OutSource,const FContainerMemoryEstimator & InEstimator,uint64 InContainerId)
```

AST · строки 31–45

```
33 Вызывает InEstimator.EnumerateContainerPackages(InContainerId, [&OutSource](const FString& PackageName, int32 RefCount) { OutSource.AllPackages.Add(PackageName); if (RefCount == 1) { OutSource.UniquePackages.Add(PackageName); } else { OutSource.SharedPackages.Add(PackageName); } })
```

<a id="sym-917711"></a>

## PopulateDrilldownPackages::__anon71b0b20c0102

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 34 · function

```
PopulateDrilldownPackages::__anon71b0b20c0102(const FString& PackageName, int32 RefCount)
```

Лямбда AST · строки 34–44

```
33 Захват лямбды — [&OutSource]
35 Вызывает OutSource.AllPackages.Add(PackageName)
36 Если (RefCount == 1)
38   Вызывает OutSource.UniquePackages.Add(PackageName)
40 Иначе
42   Вызывает OutSource.SharedPackages.Add(PackageName)
```

<a id="sym-917712"></a>

## AddMemoryProfilerDrilldown

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 47 · function

```
void AddMemoryProfilerDrilldown(FMenuBuilder & InOutMenuBuilder,FMemoryDrilldownSource InSource)
```

AST · строки 47–93

```
49 Вызывает InOutMenuBuilder.AddSubMenu( LOCTEXT("OpenInMemoryProfiler", "Open in Memory Profiler"), LOCTEXT("OpenInMemoryProfilerTooltip", "Open the Memory Profiler filtered to these packages"), FNewMenuDelegate::CreateLambda([Source = MoveTemp(InSource)](FMenuBuilder& InOutSubMenuBuilder) { auto OpenProfilerWithFilter = [](double InTime, const TSet<FString>& InPackages, const FText& InTabName) { IUnrealInsightsModule& Module = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights"); Module.OpenMemoryAllocationsView(InTime, InTabName, InPackages); }; const double QueryTime = Source.QueryTime; const FText Label = Source.Label; InOutSubMenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("OpenAll", "All ({0})"), FText::FromString(FString::Printf(TEXT("%.1f MiB"), static_cast<double>(Source.TotalBytes) / (1024.0 * 1024.0)))), LOCTEXT("OpenAllTooltip", "All packages this container depends on"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([Packages = Source.AllPackages, QueryTime, Label, OpenProfilerWithFilter]() { const FText TabName = FText::Format(LOCTEXT("AllocsTabAll", "Allocs: {0}"), Label); OpenProfilerWithFilter(QueryTime, Packages, TabName); }))); InOutSubMenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("OpenUnique", "Unique ({0})"), FText::FromString(FString::Printf(TEXT("%.1f MiB"), static_cast<double>(Source.UniqueBytes) / (1024.0 * 1024.0)))), LOCTEXT("OpenUniqueTooltip", "Packages referenced only by this container"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([Packages = Source.UniquePackages, QueryTime, Label, OpenProfilerWithFilter]() { const FText TabName = FText::Format(LOCTEXT("AllocsTabUnique", "Allocs: {0} (Unique)"), Label); OpenProfilerWithFilter(QueryTime, Packages, TabName); }))); InOutSubMenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("OpenShared", "Shared ({0})"), FText::FromString(FString::Printf(TEXT("%.1f MiB"), static_cast<double>(Source.SharedBytes) / (1024.0 * 1024.0)))), LOCTEXT("OpenSharedTooltip", "Packages referenced by multiple containers"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([Packages = Source.SharedPackages, QueryTime, Label, OpenProfilerWithFilter]() { const FText TabName = FText::Format(LOCTEXT("AllocsTabShared", "Allocs: {0} (Shared)"), Label); OpenProfilerWithFilter(QueryTime, Packages, TabName); }))); }))
```

<a id="sym-917713"></a>

## AddMemoryProfilerDrilldown::__anon71b0b20c0202

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 53 · function

```
AddMemoryProfilerDrilldown::__anon71b0b20c0202(FMenuBuilder& InOutSubMenuBuilder)
```

Лямбда AST · строки 53–92

```
52 Захват лямбды — [Source = MoveTemp(InSource)]
54 Объявляет — auto OpenProfilerWithFilter = [](double InTime, const TSet<FString>& InPackages, const FText& InTabName) { IUnrealInsightsModule& Module = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights"); Module.OpenMemoryAllocationsView(InTime, InTabName, InPackages); };
60 Объявляет — const double QueryTime = Source.QueryTime;
61 Объявляет — const FText Label = Source.Label;
63 Вызывает InOutSubMenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("OpenAll", "All ({0})"), FText::FromString(FString::Printf(TEXT("%.1f MiB"), static_cast<double>(Source.TotalBytes) / (1024.0 * 1024.0)))), LOCTEXT("OpenAllTooltip", "All packages this container depends on"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([Packages = Source.AllPackages, QueryTime, Label, OpenProfilerWithFilter]() { const FText TabName = FText::Format(LOCTEXT("AllocsTabAll", "Allocs: {0}"), Label); OpenProfilerWithFilter(QueryTime, Packages, TabName); })))
73 Вызывает InOutSubMenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("OpenUnique", "Unique ({0})"), FText::FromString(FString::Printf(TEXT("%.1f MiB"), static_cast<double>(Source.UniqueBytes) / (1024.0 * 1024.0)))), LOCTEXT("OpenUniqueTooltip", "Packages referenced only by this container"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([Packages = Source.UniquePackages, QueryTime, Label, OpenProfilerWithFilter]() { const FText TabName = FText::Format(LOCTEXT("AllocsTabUnique", "Allocs: {0} (Unique)"), Label); OpenProfilerWithFilter(QueryTime, Packages, TabName); })))
83 Вызывает InOutSubMenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("OpenShared", "Shared ({0})"), FText::FromString(FString::Printf(TEXT("%.1f MiB"), static_cast<double>(Source.SharedBytes) / (1024.0 * 1024.0)))), LOCTEXT("OpenSharedTooltip", "Packages referenced by multiple containers"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([Packages = Source.SharedPackages, QueryTime, Label, OpenProfilerWithFilter]() { const FText TabName = FText::Format(LOCTEXT("AllocsTabShared", "Allocs: {0} (Shared)"), Label); OpenProfilerWithFilter(QueryTime, Packages, TabName); })))
```

<a id="sym-917714"></a>

## AddMemoryProfilerDrilldown::__anon71b0b20c0202::__anon71b0b20c0302

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 55 · function

```
AddMemoryProfilerDrilldown::__anon71b0b20c0202::__anon71b0b20c0302(double InTime, const TSet<FString>& InPackages, const FText& InTabName)
```

Лямбда AST · строки 55–58

```
54 Захват лямбды — []
56 Объявляет — IUnrealInsightsModule& Module = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
57 Вызывает Module.OpenMemoryAllocationsView(InTime, InTabName, InPackages)
```

<a id="sym-917715"></a>

## AddMemoryProfilerDrilldown::__anon71b0b20c0202::__anon71b0b20c0402

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 68 · function

```
AddMemoryProfilerDrilldown::__anon71b0b20c0202::__anon71b0b20c0402()
```

Лямбда AST · строки 68–71

```
67 Захват лямбды — [Packages = Source.AllPackages, QueryTime, Label, OpenProfilerWithFilter]
69 Объявляет — const FText TabName = FText::Format(LOCTEXT("AllocsTabAll", "Allocs: {0}"), Label);
70 Вызывает OpenProfilerWithFilter(QueryTime, Packages, TabName)
```

<a id="sym-917716"></a>

## AddMemoryProfilerDrilldown::__anon71b0b20c0202::__anon71b0b20c0502

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 78 · function

```
AddMemoryProfilerDrilldown::__anon71b0b20c0202::__anon71b0b20c0502()
```

Лямбда AST · строки 78–81

```
77 Захват лямбды — [Packages = Source.UniquePackages, QueryTime, Label, OpenProfilerWithFilter]
79 Объявляет — const FText TabName = FText::Format(LOCTEXT("AllocsTabUnique", "Allocs: {0} (Unique)"), Label);
80 Вызывает OpenProfilerWithFilter(QueryTime, Packages, TabName)
```

<a id="sym-917717"></a>

## AddMemoryProfilerDrilldown::__anon71b0b20c0202::__anon71b0b20c0602

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 88 · function

```
AddMemoryProfilerDrilldown::__anon71b0b20c0202::__anon71b0b20c0602()
```

Лямбда AST · строки 88–91

```
87 Захват лямбды — [Packages = Source.SharedPackages, QueryTime, Label, OpenProfilerWithFilter]
89 Объявляет — const FText TabName = FText::Format(LOCTEXT("AllocsTabShared", "Allocs: {0} (Shared)"), Label);
90 Вызывает OpenProfilerWithFilter(QueryTime, Packages, TabName)
```

<a id="sym-917718"></a>

## GetBaseColorForContainerState

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 95 · function

```
FLinearColor GetBaseColorForContainerState(EStreamingContainerState InState)
```

AST · строки 95–115

```
97 Выбор ветви — switch (InState)
99   Ветка EStreamingContainerState::Unloaded
100     Возвращает FLinearColor(FColor(128, 128, 128))
101   Ветка EStreamingContainerState::Loading
102     Возвращает FLinearColor(FColor(255, 242, 102))
103   Ветка EStreamingContainerState::Loaded
104     Возвращает FLinearColor(FColor(100, 148, 237))
105   Ветка EStreamingContainerState::Activating
106     Возвращает FLinearColor(FColor(230, 140, 0))
107   Ветка EStreamingContainerState::Active
108     Возвращает FLinearColor(FColor( 0, 166, 153))
109   Ветка EStreamingContainerState::Deactivating
110     Возвращает FLinearColor(FColor(204, 89, 140))
113 Вызывает ensureMsgf(false, TEXT("Unhandled EStreamingContainerState: %d"), static_cast<int>(InState))
114 Возвращает FLinearColor::Black
```

<a id="sym-917719"></a>

## GetHeatmapColor

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 117 · function

```
FLinearColor GetHeatmapColor(float InNormalizedValue,EStreamingPalette InPalette)
```

AST · строки 117–136

```
121 Объявляет — const float Floor = (InPalette == EStreamingPalette::Grayscale) ? 0.35f : 0.2f;
122 Объявляет — const float FlooredValue = Floor + FMath::Clamp(InNormalizedValue, 0.0f, 1.0f) * (1.0f - Floor);
124 Выбор ветви — switch (InPalette)
126   Ветка EStreamingPalette::Viridis
127     Возвращает UE::Insights::ColorMapViridis(FlooredValue)
128   Ветка EStreamingPalette::Inferno
129     Возвращает UE::Insights::ColorMapInferno(FlooredValue)
130   Ветка EStreamingPalette::Grayscale
131     Возвращает UE::Insights::ColorMapGrayscale(FlooredValue)
134 Вызывает ensureMsgf(false, TEXT("Unhandled EStreamingPalette: %d"), static_cast<int>(InPalette))
135 Возвращает UE::Insights::ColorMapViridis(FlooredValue)
```

<a id="sym-917720"></a>

## GetContainerStateName

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 138 · function

```
FString GetContainerStateName(EStreamingContainerState InState)
```

AST · строки 138–158

```
140 Выбор ветви — switch (InState)
142   Ветка EStreamingContainerState::Unloaded
143     Возвращает TEXT("Unloaded")
144   Ветка EStreamingContainerState::Loading
145     Возвращает TEXT("Loading")
146   Ветка EStreamingContainerState::Loaded
147     Возвращает TEXT("Loaded")
148   Ветка EStreamingContainerState::Activating
149     Возвращает TEXT("Activating")
150   Ветка EStreamingContainerState::Active
151     Возвращает TEXT("Active")
152   Ветка EStreamingContainerState::Deactivating
153     Возвращает TEXT("Deactivating")
156 Вызывает ensureMsgf(false, TEXT("Unhandled EStreamingContainerState: %d"), static_cast<int>(InState))
157 Возвращает TEXT("Unknown")
```

<a id="sym-917721"></a>

## FWorldStreamingSpatialPlotViewExtender::OnBeginSession

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 160 · function

```
void FWorldStreamingSpatialPlotViewExtender::OnBeginSession(const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 160–186

```
162 Записывает в AnalysisSession значение &InAnalysisSession
163 Записывает в WorldStreamingInsightsProvider значение ReadWorldStreamingInsightsProvider(InAnalysisSession)
165 Вызывает ContainerVisibilityOverrides.Empty()
166 Вызывает TagVisibilityOverrides.Empty()
167 Вызывает UntaggedVisibilityOverrides.Empty()
168 Вызывает NewTagDefaultPerGroup.Empty()
169 Вызывает ResolvedContainerVisibility.Empty()
170 Вызывает ResolvedTagVisibility.Empty()
171 Записывает в FilterChangeSerial значение 0
172 Записывает в LastResolvedFilterChangeSerial значение UINT32_MAX
173 Записывает в LastResolvedProviderChangeSerial значение UINT32_MAX
174 Записывает в VisualizationMode значение EStreamingVisualizationMode::State
175 Записывает в Palette значение EStreamingPalette::Viridis
177 Записывает в CachedWorldId значение UINT64_MAX
178 Записывает в LastValidWorldId значение UINT64_MAX
179 Записывает в CachedCurrentTraceTime значение 0.0
180 Записывает в bHasPriorityData значение false
182 Если (WorldStreamingInsightsProvider)
184   Вызывает MemoryEstimator.Init(InAnalysisSession, *WorldStreamingInsightsProvider)
```

<a id="sym-917722"></a>

## FWorldStreamingSpatialPlotViewExtender::OnEndSession

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 188 · function

```
void FWorldStreamingSpatialPlotViewExtender::OnEndSession()
```

AST · строки 188–210

```
190 Вызывает MemoryEstimator.Shutdown()
192 Записывает в AnalysisSession значение nullptr
193 Записывает в WorldStreamingInsightsProvider значение nullptr
195 Вызывает ContainerVisibilityOverrides.Empty()
196 Вызывает TagVisibilityOverrides.Empty()
197 Вызывает UntaggedVisibilityOverrides.Empty()
198 Вызывает NewTagDefaultPerGroup.Empty()
199 Вызывает ResolvedContainerVisibility.Empty()
200 Вызывает ResolvedTagVisibility.Empty()
201 Записывает в FilterChangeSerial значение 0
202 Записывает в LastResolvedFilterChangeSerial значение UINT32_MAX
203 Записывает в LastResolvedProviderChangeSerial значение UINT32_MAX
204 Записывает в VisualizationMode значение EStreamingVisualizationMode::State
205 Записывает в Palette значение EStreamingPalette::Viridis
206 Записывает в CachedWorldId значение UINT64_MAX
207 Записывает в LastValidWorldId значение UINT64_MAX
208 Записывает в CachedCurrentTraceTime значение 0.0
209 Записывает в bHasPriorityData значение false
```

<a id="sym-917723"></a>

## FWorldStreamingSpatialPlotViewExtender::GetLayerName

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 212 · function

```
FName FWorldStreamingSpatialPlotViewExtender::GetLayerName() const
```

Возвращает результат FName с аргументами "WorldStreaming". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает FName("WorldStreaming")
```

<a id="sym-917724"></a>

## FWorldStreamingSpatialPlotViewExtender::GetLayerDisplayName

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 217 · function

```
FText FWorldStreamingSpatialPlotViewExtender::GetLayerDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "WorldStreamingLayerDisplayName", "World Streaming". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает LOCTEXT("WorldStreamingLayerDisplayName", "World Streaming")
```

<a id="sym-917725"></a>

## FWorldStreamingSpatialPlotViewExtender::EnumerateRegions

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 222 · function

```
void FWorldStreamingSpatialPlotViewExtender::EnumerateRegions(TFunctionRef<void (const UE::Insights::SpatialProfiler::FSpatialPlotRegion &)> InCallback)
```

AST · строки 222–323

```
224 Если (WorldStreamingInsightsProvider && AnalysisSession)
226   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
228   Если (CachedWorldId != UINT64_MAX)
230     Объявляет — TArray<uint64> KnownGroupIds;
232     Вызывает WorldStreamingInsightsProvider->EnumerateStreamingTagGroups([&KnownGroupIds](const FStreamingTagGroup& TagGroup) { KnownGroupIds.Add(TagGroup.GroupId); })
237     Вызывает WorldStreamingInsightsProvider->EnumerateStreamingContainers(CachedWorldId, [this, &KnownGroupIds, &InCallback](const FStreamingContainerInfo& ContainerInfo) { if (!ContainerInfo.Bounds.IsSet()) { return; } bool bPassesContainerFilter = IsContainerVisible(ContainerInfo.ContainerId); bool bPassesTagFilter = PassesTagFilter(ContainerInfo.Tags, KnownGroupIds); if (bPassesContainerFilter && bPassesTagFilter) { UE::Insights::SpatialProfiler::FSpatialPlotRegion Region; Region.Id = ContainerInfo.ContainerId; Region.Label = FText::FromString(ContainerInfo.Name); const FBox& ContainerBounds = ContainerInfo.Bounds.GetValue(); Region.Bounds = FBox2D(FVector2D(ContainerBounds.Min.X, ContainerBounds.Min.Y), FVector2D(ContainerBounds.Max.X, ContainerBounds.Max.Y)); if (VisualizationMode == EStreamingVisualizationMode::State) { EStreamingContainerState State = WorldStreamingInsightsProvider->GetStreamingContainerStateAtTime(CachedWorldId, ContainerInfo.ContainerId, CachedCurrentTraceTime); Region.BorderColor = GetBaseColorForContainerState(State); Region.FillColor = Region.BorderColor.CopyWithNewOpacity(0.7f); } else if (IsMemoryVisualizationMode(VisualizationMode)) { if (const FContainerMemoryData* ContainerData = MemoryEstimator.GetContainerMemoryData(ContainerInfo.ContainerId)) { int64 DisplayValue = 0; switch (VisualizationMode) { case EStreamingVisualizationMode::MemoryTotal: DisplayValue = ContainerData->TotalMemoryBytes; break; case EStreamingVisualizationMode::MemoryUnique: DisplayValue = ContainerData->UniqueMemoryBytes; break; case EStreamingVisualizationMode::MemoryShared: DisplayValue = ContainerData->SharedMemoryBytes; break; default: break; } const int64 MaxValue = (bFixedScale && FixedScaleMaxMiB > 0) ? static_cast<int64>(FixedScaleMaxMiB) * 1024 * 1024 : GetAutoScaleMax(VisualizationMode) * static_cast<int64>(1024 * 1024); const float Normalized = (MaxValue > 0) ? FMath::Clamp(static_cast<float>(DisplayValue) / static_cast<float>(MaxValue), 0.0f, 1.0f) : 0.0f; Region.BorderColor = GetHeatmapColor(Normalized, Palette); Region.FillColor = Region.BorderColor.CopyWithNewOpacity(0.7f); const double MiB = static_cast<double>(ContainerData->TotalMemoryBytes) / (1024.0 * 1024.0); Region.Label = FText::FromString(FString::Printf(TEXT("%s - %.1f MiB"), ContainerInfo.Name, MiB)); } else { Region.BorderColor = FLinearColor(0.3f, 0.3f, 0.3f, 1.0f); Region.FillColor = FLinearColor(0.3f, 0.3f, 0.3f, 0.3f); } } else { EStreamingContainerState State = WorldStreamingInsightsProvider->GetStreamingContainerStateAtTime(CachedWorldId, ContainerInfo.ContainerId, CachedCurrentTraceTime); float Priority = (State == EStreamingContainerState::Unloaded) ? -1.0f : WorldStreamingInsightsProvider->GetStreamingContainerPriorityAtTime(CachedWorldId, ContainerInfo.ContainerId, CachedCurrentTraceTime); if (Priority < 0.0f) { Region.BorderColor = FLinearColor(0.2f, 0.2f, 0.2f, 0.3f); Region.FillColor = Region.BorderColor.CopyWithNewOpacity(0.3f); } else { bHasPriorityData = true; const float PriorityGradient = FMath::Cube(1.0f - FMath::Clamp(Priority, 0.0f, 1.0f)); Region.BorderColor = GetHeatmapColor(PriorityGradient, Palette); Region.FillColor = Region.BorderColor.CopyWithNewOpacity(0.7f); } } InCallback(Region); } })
```

<a id="sym-917726"></a>

## FWorldStreamingSpatialPlotViewExtender::EnumerateRegions::__anon71b0b20c0702

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 233 · function

```
FWorldStreamingSpatialPlotViewExtender::EnumerateRegions::__anon71b0b20c0702(const FStreamingTagGroup& TagGroup)
```

Лямбда AST · строки 233–235

```
232 Захват лямбды — [&KnownGroupIds]
234 Вызывает KnownGroupIds.Add(TagGroup.GroupId)
```

<a id="sym-917727"></a>

## FWorldStreamingSpatialPlotViewExtender::EnumerateRegions::__anon71b0b20c0802

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 238 · function

```
FWorldStreamingSpatialPlotViewExtender::EnumerateRegions::__anon71b0b20c0802(const FStreamingContainerInfo& ContainerInfo)
```

Лямбда AST · строки 238–320

```
237 Захват лямбды — [this, &KnownGroupIds, &InCallback]
239 Если (!ContainerInfo.Bounds.IsSet())
241   Завершает вызов без значения
244 Объявляет — bool bPassesContainerFilter = IsContainerVisible(ContainerInfo.ContainerId);
245 Объявляет — bool bPassesTagFilter = PassesTagFilter(ContainerInfo.Tags, KnownGroupIds);
247 Если (bPassesContainerFilter && bPassesTagFilter)
249   Объявляет — UE::Insights::SpatialProfiler::FSpatialPlotRegion Region;
250   Записывает в Region.Id значение ContainerInfo.ContainerId
251   Записывает в Region.Label значение FText::FromString(ContainerInfo.Name)
252   Объявляет — const FBox& ContainerBounds = ContainerInfo.Bounds.GetValue();
253   Записывает в Region.Bounds значение FBox2D(FVector2D(ContainerBounds.Min.X, ContainerBounds.Min.Y), FVector2D(ContainerBounds.Max.X, ContainerBounds.Max.Y))
255   Если (VisualizationMode == EStreamingVisualizationMode::State)
257     Объявляет — EStreamingContainerState State = WorldStreamingInsightsProvider->GetStreamingContainerStateAtTime(CachedWorldId, ContainerInfo.ContainerId, CachedCurrentTraceTime);
258     Записывает в Region.BorderColor значение GetBaseColorForContainerState(State)
259     Записывает в Region.FillColor значение Region.BorderColor.CopyWithNewOpacity(0.7f)
261   Иначе
261     Если (IsMemoryVisualizationMode(VisualizationMode))
263       Если (const FContainerMemoryData* ContainerData = MemoryEstimator.GetContainerMemoryData(ContainerInfo.ContainerId))
265         Объявляет — int64 DisplayValue = 0;
266         Выбор ветви — switch (VisualizationMode)
268           Ветка EStreamingVisualizationMode::MemoryTotal
269             Записывает в DisplayValue значение ContainerData->TotalMemoryBytes
270             Выходит из ближайшего цикла или switch — break;
271           Ветка EStreamingVisualizationMode::MemoryUnique
272             Записывает в DisplayValue значение ContainerData->UniqueMemoryBytes
273             Выходит из ближайшего цикла или switch — break;
274           Ветка EStreamingVisualizationMode::MemoryShared
275             Записывает в DisplayValue значение ContainerData->SharedMemoryBytes
276             Выходит из ближайшего цикла или switch — break;
277           Ветка default
278             Выходит из ближайшего цикла или switch — break;
281         Объявляет — const int64 MaxValue = (bFixedScale && FixedScaleMaxMiB > 0) ? static_cast<int64>(FixedScaleMaxMiB) * 1024 * 1024 : GetAutoScaleMax(VisualizationMode) * static_cast<int64>(1024 * 1024);
284         Объявляет — const float Normalized = (MaxValue > 0) ? FMath::Clamp(static_cast<float>(DisplayValue) / static_cast<float>(MaxValue), 0.0f, 1.0f) : 0.0f;
285         Записывает в Region.BorderColor значение GetHeatmapColor(Normalized, Palette)
286         Записывает в Region.FillColor значение Region.BorderColor.CopyWithNewOpacity(0.7f)
288         Объявляет — const double MiB = static_cast<double>(ContainerData->TotalMemoryBytes) / (1024.0 * 1024.0);
289         Записывает в Region.Label значение FText::FromString(FString::Printf(TEXT("%s - %.1f MiB"), ContainerInfo.Name, MiB))
291       Иначе
293         Записывает в Region.BorderColor значение FLinearColor(0.3f, 0.3f, 0.3f, 1.0f)
294         Записывает в Region.FillColor значение FLinearColor(0.3f, 0.3f, 0.3f, 0.3f)
297     Иначе
299       Объявляет — EStreamingContainerState State = WorldStreamingInsightsProvider->GetStreamingContainerStateAtTime(CachedWorldId, ContainerInfo.ContainerId, CachedCurrentTraceTime);
300       Объявляет — float Priority = (State == EStreamingContainerState::Unloaded) ? -1.0f : WorldStreamingInsightsProvider->GetStreamingContainerPriorityAtTime(CachedWorldId, ContainerInfo.ContainerId, CachedCurrentTraceTime);
304       Если (Priority < 0.0f)
306         Записывает в Region.BorderColor значение FLinearColor(0.2f, 0.2f, 0.2f, 0.3f)
307         Записывает в Region.FillColor значение Region.BorderColor.CopyWithNewOpacity(0.3f)
309       Иначе
311         Записывает в bHasPriorityData значение true
312         Объявляет — const float PriorityGradient = FMath::Cube(1.0f - FMath::Clamp(Priority, 0.0f, 1.0f));
313         Записывает в Region.BorderColor значение GetHeatmapColor(PriorityGradient, Palette)
314         Записывает в Region.FillColor значение Region.BorderColor.CopyWithNewOpacity(0.7f)
318   Вызывает InCallback(Region)
```

<a id="sym-917728"></a>

## FWorldStreamingSpatialPlotViewExtender::EnumerateMarkers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 325 · function

```
void FWorldStreamingSpatialPlotViewExtender::EnumerateMarkers(TFunctionRef<void (const UE::Insights::SpatialProfiler::FSpatialPlotMarker &)> InCallback)
```

AST · строки 325–347

```
327 Если (WorldStreamingInsightsProvider && AnalysisSession)
329   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
331   Если (CachedWorldId != UINT64_MAX)
333     Вызывает WorldStreamingInsightsProvider->EnumerateStreamingSourcesAtTime(CachedWorldId, CachedCurrentTraceTime, [this, &InCallback](const FStreamingSourceInfo& StreamingSourceInfo) { FVector Location = WorldStreamingInsightsProvider->GetStreamingSourceLocationAtTime(CachedWorldId, StreamingSourceInfo.SourceId, CachedCurrentTraceTime); UE::Insights::SpatialProfiler::FSpatialPlotMarker Marker; Marker.Id = StreamingSourceInfo.SourceId; Marker.Label = FText::FromString(StreamingSourceInfo.Name); Marker.Color = FLinearColor::White; Marker.Position = FVector2D(Location.X, Location.Y); InCallback(Marker); })
```

<a id="sym-917729"></a>

## FWorldStreamingSpatialPlotViewExtender::EnumerateMarkers::__anon71b0b20c0902

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 334 · function

```
FWorldStreamingSpatialPlotViewExtender::EnumerateMarkers::__anon71b0b20c0902(const FStreamingSourceInfo& StreamingSourceInfo)
```

Лямбда AST · строки 334–344

```
333 Захват лямбды — [this, &InCallback]
335 Объявляет — FVector Location = WorldStreamingInsightsProvider->GetStreamingSourceLocationAtTime(CachedWorldId, StreamingSourceInfo.SourceId, CachedCurrentTraceTime);
337 Объявляет — UE::Insights::SpatialProfiler::FSpatialPlotMarker Marker;
338 Записывает в Marker.Id значение StreamingSourceInfo.SourceId
339 Записывает в Marker.Label значение FText::FromString(StreamingSourceInfo.Name)
340 Записывает в Marker.Color значение FLinearColor::White
341 Записывает в Marker.Position значение FVector2D(Location.X, Location.Y)
343 Вызывает InCallback(Marker)
```

<a id="sym-917730"></a>

## FWorldStreamingSpatialPlotViewExtender::GetLegend

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 349 · function

```
TOptional<UE::Insights::SpatialProfiler::FSpatialPlotLegend> FWorldStreamingSpatialPlotViewExtender::GetLegend() const
```

AST · строки 349–457

```
351 Объявляет — using namespace UE::Insights::SpatialProfiler;
353 Если (CachedWorldId == UINT64_MAX)
355   Возвращает {}
358 Объявляет — FSpatialPlotLegend Legend;
360 Если (VisualizationMode == EStreamingVisualizationMode::State)
362   Записывает в Legend.Title значение LOCTEXT("LegendState", "Container State")
363   Записывает в Legend.Type значение ESpatialPlotLegendType::Discrete
365   Объявляет — const EStreamingContainerState States[] = { EStreamingContainerState::Active, EStreamingContainerState::Activating, EStreamingContainerState::Loaded, EStreamingContainerState::Loading, EStreamingContainerState::Deactivating, EStreamingContainerState::Unloaded };
373   Перебор — for (EStreamingContainerState State : States)
375     Объявляет — FSpatialPlotLegendEntry Entry;
376     Записывает в Entry.Color значение GetBaseColorForContainerState(State)
377     Записывает в Entry.Label значение FText::FromString(GetContainerStateName(State))
378     Вызывает Legend.Entries.Add(MoveTemp(Entry))
381 Иначе
381   Если (VisualizationMode == EStreamingVisualizationMode::Priority)
383     Записывает в Legend.Title значение LOCTEXT("LegendPriority", "Priority")
384     Записывает в Legend.Type значение ESpatialPlotLegendType::Gradient
387     Объявляет — constexpr int32 NumStops = 8;
388     Цикл — for (int32 StopIndex = 0; StopIndex < NumStops; ++StopIndex)
390       Объявляет — const float T = 1.0f - static_cast<float>(StopIndex) / static_cast<float>(NumStops - 1);
391       Объявляет — FSpatialPlotLegendEntry Entry;
392       Записывает в Entry.Color значение GetHeatmapColor(T, Palette)
393       Если (StopIndex == 0)
395         Записывает в Entry.Label значение LOCTEXT("LegendPriorityHigh", "High")
397       Иначе
397         Если (StopIndex == NumStops - 1)
399           Записывает в Entry.Label значение LOCTEXT("LegendPriorityLow", "Low")
401       Вызывает Legend.Entries.Add(MoveTemp(Entry))
404   Иначе
406     Если (!MemoryEstimator.IsReady())
408       Возвращает {}
411     Выбор ветви — switch (VisualizationMode)
413       Ветка EStreamingVisualizationMode::MemoryTotal
414         Записывает в Legend.Title значение LOCTEXT("LegendMemoryTotal", "Memory (Total)")
415         Выходит из ближайшего цикла или switch — break;
416       Ветка EStreamingVisualizationMode::MemoryUnique
417         Записывает в Legend.Title значение LOCTEXT("LegendMemoryUnique", "Memory (Unique)")
418         Выходит из ближайшего цикла или switch — break;
419       Ветка EStreamingVisualizationMode::MemoryShared
420         Записывает в Legend.Title значение LOCTEXT("LegendMemoryShared", "Memory (Shared)")
421         Выходит из ближайшего цикла или switch — break;
422       Ветка default
423         Записывает в Legend.Title значение LOCTEXT("LegendMemory", "Memory")
424         Выходит из ближайшего цикла или switch — break;
426     Записывает в Legend.Type значение ESpatialPlotLegendType::Gradient
428     Объявляет — const int32 MaxMiBInt = (bFixedScale && FixedScaleMaxMiB > 0) ? FixedScaleMaxMiB : GetAutoScaleMax(VisualizationMode);
431     Объявляет — const double MaxMiB = static_cast<double>(MaxMiBInt);
434     Объявляет — constexpr int32 NumStops = 8;
435     Цикл — for (int32 StopIndex = 0; StopIndex < NumStops; ++StopIndex)
437       Объявляет — const float T = 1.0f - static_cast<float>(StopIndex) / static_cast<float>(NumStops - 1);
438       Объявляет — FSpatialPlotLegendEntry Entry;
439       Записывает в Entry.Color значение GetHeatmapColor(T, Palette)
440       Если (StopIndex == 0)
442         Записывает в Entry.Label значение FText::FromString(FString::Printf(TEXT("%.0f MiB"), MaxMiB))
444       Иначе
444         Если (StopIndex == NumStops / 2)
446           Записывает в Entry.Label значение FText::FromString(FString::Printf(TEXT("%.0f MiB"), MaxMiB * 0.5))
448         Иначе
448           Если (StopIndex == NumStops - 1)
450             Записывает в Entry.Label значение LOCTEXT("LegendMemoryMin", "0 MiB")
452       Вызывает Legend.Entries.Add(MoveTemp(Entry))
456 Возвращает Legend
```

<a id="sym-917731"></a>

## FWorldStreamingSpatialPlotViewExtender::AppendTooltip

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 459 · function

```
bool FWorldStreamingSpatialPlotViewExtender::AppendTooltip(FTooltipDrawState & InOutTooltip,const UE::Insights::SpatialProfiler::FSpatialPlotHitTestResult & InHitTestResult) const
```

AST · строки 459–586

```
461 Если (!AnalysisSession)
463   Возвращает false
466 Если (!WorldStreamingInsightsProvider)
468   Возвращает false
471 Если (CachedWorldId == UINT64_MAX)
473   Возвращает false
476 Объявляет — bool bAddedContent = false;
477 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
478 Перебор — for (const UE::Insights::SpatialProfiler::FSpatialPlotMarker& Marker : InHitTestResult.Markers)
480   Вызывает WorldStreamingInsightsProvider->ReadStreamingSourceAtTime(CachedWorldId, Marker.Id, CachedCurrentTraceTime, [&InOutTooltip, &Marker, &bAddedContent](const FStreamingSourceInfo& SourceInfo) { InOutTooltip.AddTitle(SourceInfo.Name); InOutTooltip.AddNameValueTextLine(LOCTEXT("StreamingSourcePosition", "Position").ToString(), Marker.Position.ToString()); bAddedContent = true; })
488 Перебор — for (const UE::Insights::SpatialProfiler::FSpatialPlotRegion& Region : InHitTestResult.Regions)
490   Вызывает WorldStreamingInsightsProvider->ReadStreamingContainer(CachedWorldId, Region.Id, [this, &InOutTooltip, &bAddedContent](const FStreamingContainerInfo& ContainerInfo) { InOutTooltip.AddTitle(ContainerInfo.Name); if (VisualizationMode == EStreamingVisualizationMode::Priority) { float Priority = WorldStreamingInsightsProvider->GetStreamingContainerPriorityAtTime(CachedWorldId, ContainerInfo.ContainerId, CachedCurrentTraceTime); FString PriorityString = Priority < 0.0f ? TEXT("N/A") : FString::Printf(TEXT("%.4f"), Priority); InOutTooltip.AddNameValueTextLine(LOCTEXT("StreamingContainerPriority", "Priority").ToString(), PriorityString); } EStreamingContainerState CurrentState = WorldStreamingInsightsProvider->GetStreamingContainerStateAtTime(CachedWorldId, ContainerInfo.ContainerId, CachedCurrentTraceTime); InOutTooltip.AddNameValueTextLine(LOCTEXT("StreamingContainerState", "State").ToString(), GetContainerStateName(CurrentState)); if (ContainerInfo.Bounds.IsSet()) { const FBox& ContainerBounds = ContainerInfo.Bounds.GetValue(); FString BoundsString = FString::Printf(TEXT("Min:(%.2f, %.2f) Max(%.2f, %.2f)"), ContainerBounds.Min.X, ContainerBounds.Min.Y, ContainerBounds.Max.X, ContainerBounds.Max.Y); InOutTooltip.AddNameValueTextLine(LOCTEXT("StreamingContainerBounds", "Bounds").ToString(), BoundsString); } TMap<uint64, TArray<FString> > TagsByGroup; for (uint64 Tag : ContainerInfo.Tags) { WorldStreamingInsightsProvider->ReadStreamingTag(Tag, [&TagsByGroup](const FStreamingTag& StreamingTag) { TagsByGroup.FindOrAdd(StreamingTag.GroupId).Add(StreamingTag.Name); }); } for (const TPair<uint64, TArray<FString> >& Entry : TagsByGroup) { FString GroupName; WorldStreamingInsightsProvider->ReadStreamingTagGroup(Entry.Key, [&GroupName](const FStreamingTagGroup& Group) { GroupName = Group.Name; }); FString TagsString = FString::Join(Entry.Value, TEXT(", ")); InOutTooltip.AddNameValueTextLine(GroupName, TagsString); } if (IsMemoryVisualizationMode(VisualizationMode)) { static const FString MemoryNotAvailableLabel = LOCTEXT("MemoryNotAvailable", "Memory").ToString(); static const FString MemoryDataNotAvailableValue = LOCTEXT("MemoryDataNotAvailableValue", "Allocation data or dependency data not available - recapture with -trace=WorldStreaming,WorldStreamingDependencies,memalloc,metadata,assetmetadata").ToString(); if (const FContainerMemoryData* ContainerData = MemoryEstimator.GetContainerMemoryData(ContainerInfo.ContainerId)) { InOutTooltip.AddNameValueTextLine( LOCTEXT("MemoryTotal", "Memory (Total)").ToString(), FString::Printf(TEXT("%.2f MiB"), static_cast<double>(ContainerData->TotalMemoryBytes) / (1024.0 * 1024.0))); InOutTooltip.AddNameValueTextLine( LOCTEXT("MemoryUnique", "Memory (Unique)").ToString(), FString::Printf(TEXT("%.2f MiB (%d packages)"), static_cast<double>(ContainerData->UniqueMemoryBytes) / (1024.0 * 1024.0), ContainerData->UniquePackageCount)); InOutTooltip.AddNameValueTextLine( LOCTEXT("MemoryShared", "Memory (Shared)").ToString(), FString::Printf(TEXT("%.2f MiB (%d packages)"), static_cast<double>(ContainerData->SharedMemoryBytes) / (1024.0 * 1024.0), ContainerData->SharedPackageCount)); if (const FContainerMemoryData* PersistentLevelData = MemoryEstimator.GetContainerMemoryData(CachedWorldId)) { InOutTooltip.AddNameValueTextLine( LOCTEXT("PersistentLevelMemory", "Persistent Level").ToString(), FString::Printf(TEXT("%.2f MiB"), static_cast<double>(PersistentLevelData->TotalMemoryBytes) / (1024.0 * 1024.0))); } } else if (!MemoryEstimator.HasMemorySource()) { InOutTooltip.AddNameValueTextLine(MemoryNotAvailableLabel, MemoryDataNotAvailableValue); } else if (!MemoryEstimator.IsMemorySourceReady()) { InOutTooltip.AddNameValueTextLine( LOCTEXT("MemoryComputing", "Memory").ToString(), LOCTEXT("MemoryComputingValue", "Computing...").ToString()); } else if (!MemoryEstimator.HasDependencyData()) { InOutTooltip.AddNameValueTextLine(MemoryNotAvailableLabel, MemoryDataNotAvailableValue); } else if (!MemoryEstimator.HasDependencyDataForContainer(ContainerInfo.ContainerId)) { InOutTooltip.AddNameValueTextLine( LOCTEXT("MemoryNoContainerDependencies", "Memory").ToString(), LOCTEXT("MemoryNoContainerDependenciesValue", "No dependency data for this container - memory cannot be attributed").ToString()); } else if (!MemoryEstimator.IsContainerIncluded(ContainerInfo.ContainerId)) { InOutTooltip.AddNameValueTextLine( LOCTEXT("MemoryContainerUnloaded", "Memory").ToString(), LOCTEXT("MemoryContainerUnloadedValue", "Container is unloaded - no memory attributed").ToString()); } } bAddedContent = true; })
585 Возвращает bAddedContent
```

<a id="sym-917732"></a>

## FWorldStreamingSpatialPlotViewExtender::AppendTooltip::__anon71b0b20c0a02

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 481 · function

```
FWorldStreamingSpatialPlotViewExtender::AppendTooltip::__anon71b0b20c0a02(const FStreamingSourceInfo& SourceInfo)
```

Лямбда AST · строки 481–485

```
480 Захват лямбды — [&InOutTooltip, &Marker, &bAddedContent]
482 Вызывает InOutTooltip.AddTitle(SourceInfo.Name)
483 Вызывает InOutTooltip.AddNameValueTextLine(LOCTEXT("StreamingSourcePosition", "Position").ToString(), Marker.Position.ToString())
484 Записывает в bAddedContent значение true
```

<a id="sym-917733"></a>

## FWorldStreamingSpatialPlotViewExtender::AppendTooltip::__anon71b0b20c0b02

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 491 · function

```
FWorldStreamingSpatialPlotViewExtender::AppendTooltip::__anon71b0b20c0b02(const FStreamingContainerInfo& ContainerInfo)
```

Лямбда AST · строки 491–582

```
490 Захват лямбды — [this, &InOutTooltip, &bAddedContent]
492 Вызывает InOutTooltip.AddTitle(ContainerInfo.Name)
494 Если (VisualizationMode == EStreamingVisualizationMode::Priority)
496   Объявляет — float Priority = WorldStreamingInsightsProvider->GetStreamingContainerPriorityAtTime(CachedWorldId, ContainerInfo.ContainerId, CachedCurrentTraceTime);
497   Объявляет — FString PriorityString = Priority < 0.0f ? TEXT("N/A") : FString::Printf(TEXT("%.4f"), Priority);
498   Вызывает InOutTooltip.AddNameValueTextLine(LOCTEXT("StreamingContainerPriority", "Priority").ToString(), PriorityString)
501 Объявляет — EStreamingContainerState CurrentState = WorldStreamingInsightsProvider->GetStreamingContainerStateAtTime(CachedWorldId, ContainerInfo.ContainerId, CachedCurrentTraceTime);
502 Вызывает InOutTooltip.AddNameValueTextLine(LOCTEXT("StreamingContainerState", "State").ToString(), GetContainerStateName(CurrentState))
503 Если (ContainerInfo.Bounds.IsSet())
505   Объявляет — const FBox& ContainerBounds = ContainerInfo.Bounds.GetValue();
506   Объявляет — FString BoundsString = FString::Printf(TEXT("Min:(%.2f, %.2f) Max(%.2f, %.2f)"), ContainerBounds.Min.X, ContainerBounds.Min.Y, ContainerBounds.Max.X, ContainerBounds.Max.Y);
507   Вызывает InOutTooltip.AddNameValueTextLine(LOCTEXT("StreamingContainerBounds", "Bounds").ToString(), BoundsString)
510 Объявляет — TMap<uint64, TArray<FString> > TagsByGroup;
511 Перебор — for (uint64 Tag : ContainerInfo.Tags)
513   Вызывает WorldStreamingInsightsProvider->ReadStreamingTag(Tag, [&TagsByGroup](const FStreamingTag& StreamingTag) { TagsByGroup.FindOrAdd(StreamingTag.GroupId).Add(StreamingTag.Name); })
519 Перебор — for (const TPair<uint64, TArray<FString> >& Entry : TagsByGroup)
521   Объявляет — FString GroupName;
522   Вызывает WorldStreamingInsightsProvider->ReadStreamingTagGroup(Entry.Key, [&GroupName](const FStreamingTagGroup& Group) { GroupName = Group.Name; })
526   Объявляет — FString TagsString = FString::Join(Entry.Value, TEXT(", "));
527   Вызывает InOutTooltip.AddNameValueTextLine(GroupName, TagsString)
530 Если (IsMemoryVisualizationMode(VisualizationMode))
532   Объявляет — static const FString MemoryNotAvailableLabel = LOCTEXT("MemoryNotAvailable", "Memory").ToString();
533   Объявляет — static const FString MemoryDataNotAvailableValue = LOCTEXT("MemoryDataNotAvailableValue", "Allocation data or dependency data not available - recapture with -trace=WorldStreaming,WorldStreamingDependencies,memalloc,metadata,assetmetadata").ToString();
535   Если (const FContainerMemoryData* ContainerData = MemoryEstimator.GetContainerMemoryData(ContainerInfo.ContainerId))
537     Вызывает InOutTooltip.AddNameValueTextLine( LOCTEXT("MemoryTotal", "Memory (Total)").ToString(), FString::Printf(TEXT("%.2f MiB"), static_cast<double>(ContainerData->TotalMemoryBytes) / (1024.0 * 1024.0)))
540     Вызывает InOutTooltip.AddNameValueTextLine( LOCTEXT("MemoryUnique", "Memory (Unique)").ToString(), FString::Printf(TEXT("%.2f MiB (%d packages)"), static_cast<double>(ContainerData->UniqueMemoryBytes) / (1024.0 * 1024.0), ContainerData->UniquePackageCount))
543     Вызывает InOutTooltip.AddNameValueTextLine( LOCTEXT("MemoryShared", "Memory (Shared)").ToString(), FString::Printf(TEXT("%.2f MiB (%d packages)"), static_cast<double>(ContainerData->SharedMemoryBytes) / (1024.0 * 1024.0), ContainerData->SharedPackageCount))
546     Если (const FContainerMemoryData* PersistentLevelData = MemoryEstimator.GetContainerMemoryData(CachedWorldId))
548       Вызывает InOutTooltip.AddNameValueTextLine( LOCTEXT("PersistentLevelMemory", "Persistent Level").ToString(), FString::Printf(TEXT("%.2f MiB"), static_cast<double>(PersistentLevelData->TotalMemoryBytes) / (1024.0 * 1024.0)))
553   Иначе
553     Если (!MemoryEstimator.HasMemorySource())
555       Вызывает InOutTooltip.AddNameValueTextLine(MemoryNotAvailableLabel, MemoryDataNotAvailableValue)
557     Иначе
557       Если (!MemoryEstimator.IsMemorySourceReady())
559         Вызывает InOutTooltip.AddNameValueTextLine( LOCTEXT("MemoryComputing", "Memory").ToString(), LOCTEXT("MemoryComputingValue", "Computing...").ToString())
563       Иначе
563         Если (!MemoryEstimator.HasDependencyData())
565           Вызывает InOutTooltip.AddNameValueTextLine(MemoryNotAvailableLabel, MemoryDataNotAvailableValue)
567         Иначе
567           Если (!MemoryEstimator.HasDependencyDataForContainer(ContainerInfo.ContainerId))
569             Вызывает InOutTooltip.AddNameValueTextLine( LOCTEXT("MemoryNoContainerDependencies", "Memory").ToString(), LOCTEXT("MemoryNoContainerDependenciesValue", "No dependency data for this container - memory cannot be attributed").ToString())
573           Иначе
573             Если (!MemoryEstimator.IsContainerIncluded(ContainerInfo.ContainerId))
575               Вызывает InOutTooltip.AddNameValueTextLine( LOCTEXT("MemoryContainerUnloaded", "Memory").ToString(), LOCTEXT("MemoryContainerUnloadedValue", "Container is unloaded - no memory attributed").ToString())
581 Записывает в bAddedContent значение true
```

<a id="sym-917734"></a>

## FWorldStreamingSpatialPlotViewExtender::AppendTooltip::__anon71b0b20c0b02::__anon71b0b20c0c02

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 514 · function

```
FWorldStreamingSpatialPlotViewExtender::AppendTooltip::__anon71b0b20c0b02::__anon71b0b20c0c02(const FStreamingTag& StreamingTag)
```

Лямбда AST · строки 514–516

```
513 Захват лямбды — [&TagsByGroup]
515 Вызывает TagsByGroup.FindOrAdd(StreamingTag.GroupId).Add(StreamingTag.Name)
```

<a id="sym-917735"></a>

## FWorldStreamingSpatialPlotViewExtender::AppendTooltip::__anon71b0b20c0b02::__anon71b0b20c0d02

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 523 · function

```
FWorldStreamingSpatialPlotViewExtender::AppendTooltip::__anon71b0b20c0b02::__anon71b0b20c0d02(const FStreamingTagGroup& Group)
```

Лямбда AST · строки 523–525

```
522 Захват лямбды — [&GroupName]
524 Записывает в GroupName значение Group.Name
```

<a id="sym-917736"></a>

## FWorldStreamingSpatialPlotViewExtender::ExtendContextMenu

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 588 · function

```
bool FWorldStreamingSpatialPlotViewExtender::ExtendContextMenu(FMenuBuilder & InOutMenuBuilder,const UE::Insights::SpatialProfiler::FSpatialPlotHitTestResult & InHitTestResult) const
```

AST · строки 588–708

```
590 Если (!AnalysisSession)
592   Возвращает false
595 Если (!WorldStreamingInsightsProvider)
597   Возвращает false
600 Если (CachedWorldId == UINT64_MAX)
602   Возвращает false
605 Объявляет — bool bAddedContent = false;
606 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
608 Перебор — for (const UE::Insights::SpatialProfiler::FSpatialPlotMarker& Marker : InHitTestResult.Markers)
610   Вызывает WorldStreamingInsightsProvider->ReadStreamingSourceAtTime(CachedWorldId, Marker.Id, CachedCurrentTraceTime, [&InOutMenuBuilder, &Marker, &bAddedContent](const FStreamingSourceInfo& SourceInfo) { InOutMenuBuilder.BeginSection(NAME_None, FText::Format(LOCTEXT("StreamingSourceSection", "Streaming Source: {0}"), Marker.Label)); InOutMenuBuilder.AddMenuEntry( LOCTEXT("CopyStreamingSourceNameToClipboard", "Copy Name To Clipboard"), LOCTEXT("CopyStreamingSourceNameToClipboardTooltip", "Copy Streaming Source name into the clipboard"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([ClipboardText=FString(SourceInfo.Name)]() { FPlatformApplicationMisc::ClipboardCopy(*ClipboardText); })), NAME_None, EUserInterfaceActionType::Button ); InOutMenuBuilder.EndSection(); bAddedContent = true; })
627 Если (IsMemoryVisualizationMode(VisualizationMode))
629   Объявляет — const bool bMemoryReady = MemoryEstimator.IsMemorySourceReady();
630   Объявляет — const FContainerMemoryData* PersistentLevelData = (bMemoryReady && CachedWorldId != UINT64_MAX) ? MemoryEstimator.GetContainerMemoryData(CachedWorldId) : nullptr;
632   Объявляет — FText SectionTitle = PersistentLevelData ? FText::Format(LOCTEXT("PersistentLevelSectionWithSize", "Persistent Level ({0})"), FText::FromString(FString::Printf(TEXT("%.1f MiB"), static_cast<double>(PersistentLevelData->TotalMemoryBytes) / (1024.0 * 1024.0)))) : LOCTEXT("PersistentLevelSection", "Persistent Level");
635   Вызывает InOutMenuBuilder.BeginSection(NAME_None, SectionTitle)
637   Если (PersistentLevelData)
639     Объявляет — FMemoryDrilldownSource Source;
640     Записывает в Source.Label значение LOCTEXT("PersistentLevelLabel", "Persistent Level")
641     Записывает в Source.QueryTime значение MemoryEstimator.GetLastQueriedTime()
642     Записывает в Source.TotalBytes значение PersistentLevelData->TotalMemoryBytes
643     Записывает в Source.UniqueBytes значение PersistentLevelData->UniqueMemoryBytes
644     Записывает в Source.SharedBytes значение PersistentLevelData->SharedMemoryBytes
645     Вызывает PopulateDrilldownPackages(Source, MemoryEstimator, CachedWorldId)
646     Вызывает AddMemoryProfilerDrilldown(InOutMenuBuilder, MoveTemp(Source))
648   Иначе
650     Объявляет — FText DiagnosticLabel;
651     Если (!MemoryEstimator.HasMemorySource())
653       Записывает в DiagnosticLabel значение LOCTEXT("PersistentLevelNoMemory", "Allocation data unavailable - recapture with -trace=memalloc,metadata,assetmetadata")
655     Иначе
655       Если (!bMemoryReady)
657         Записывает в DiagnosticLabel значение LOCTEXT("PersistentLevelComputing", "Computing...")
659       Иначе
661         Записывает в DiagnosticLabel значение LOCTEXT("PersistentLevelNoDependencies", "Dependency data unavailable - recapture with -trace=WorldStreamingDependencies,memalloc,metadata,assetmetadata")
663     Вызывает InOutMenuBuilder.AddMenuEntry(DiagnosticLabel, FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction(), FCanExecuteAction::CreateLambda([](){ return false; })))
666   Вызывает InOutMenuBuilder.EndSection()
667   Записывает в bAddedContent значение true
670 Перебор — for (const UE::Insights::SpatialProfiler::FSpatialPlotRegion& Region : InHitTestResult.Regions)
672   Вызывает WorldStreamingInsightsProvider->ReadStreamingContainer(CachedWorldId, Region.Id, [this, &InOutMenuBuilder, &Region, &bAddedContent](const FStreamingContainerInfo& ContainerInfo) { InOutMenuBuilder.BeginSection(NAME_None, FText::Format(LOCTEXT("StreamingContainerSection", "Streaming Container: {0}"), Region.Label)); InOutMenuBuilder.AddMenuEntry( LOCTEXT("CopyStreamingContainerNameToClipboard", "Copy Name To Clipboard"), LOCTEXT("CopyStreamingContainerNameToClipboardTooltip", "Copy Streaming Container name into the clipboard"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([ClipboardText=FString(ContainerInfo.Name)]() { FPlatformApplicationMisc::ClipboardCopy(*ClipboardText); })), NAME_None, EUserInterfaceActionType::Button ); if (IsMemoryVisualizationMode(VisualizationMode) && MemoryEstimator.IsReady()) { if (const FContainerMemoryData* ContainerData = MemoryEstimator.GetContainerMemoryData(ContainerInfo.ContainerId)) { const uint64 ContainerId = ContainerInfo.ContainerId; FMemoryDrilldownSource Source; Source.Label = FText::FromString(ContainerInfo.Name); Source.QueryTime = MemoryEstimator.GetLastQueriedTime(); Source.TotalBytes = ContainerData->TotalMemoryBytes; Source.UniqueBytes = ContainerData->UniqueMemoryBytes; Source.SharedBytes = ContainerData->SharedMemoryBytes; PopulateDrilldownPackages(Source, MemoryEstimator, ContainerId); AddMemoryProfilerDrilldown(InOutMenuBuilder, MoveTemp(Source)); } } InOutMenuBuilder.EndSection(); bAddedContent = true; })
707 Возвращает bAddedContent
```

<a id="sym-917737"></a>

## FWorldStreamingSpatialPlotViewExtender::ExtendContextMenu::__anon71b0b20c0e02

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 611 · function

```
FWorldStreamingSpatialPlotViewExtender::ExtendContextMenu::__anon71b0b20c0e02(const FStreamingSourceInfo& SourceInfo)
```

Лямбда AST · строки 611–624

```
610 Захват лямбды — [&InOutMenuBuilder, &Marker, &bAddedContent]
612 Вызывает InOutMenuBuilder.BeginSection(NAME_None, FText::Format(LOCTEXT("StreamingSourceSection", "Streaming Source: {0}"), Marker.Label))
613 Вызывает InOutMenuBuilder.AddMenuEntry( LOCTEXT("CopyStreamingSourceNameToClipboard", "Copy Name To Clipboard"), LOCTEXT("CopyStreamingSourceNameToClipboardTooltip", "Copy Streaming Source name into the clipboard"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([ClipboardText=FString(SourceInfo.Name)]() { FPlatformApplicationMisc::ClipboardCopy(*ClipboardText); })), NAME_None, EUserInterfaceActionType::Button )
621 Вызывает InOutMenuBuilder.EndSection()
623 Записывает в bAddedContent значение true
```

<a id="sym-917738"></a>

## FWorldStreamingSpatialPlotViewExtender::ExtendContextMenu::__anon71b0b20c0e02::__anon71b0b20c0f02

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 617 · function

```
FWorldStreamingSpatialPlotViewExtender::ExtendContextMenu::__anon71b0b20c0e02::__anon71b0b20c0f02()
```

Лямбда AST · строки 617–617

```
617 Захват лямбды — [ClipboardText=FString(SourceInfo.Name)]
617 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardText)
```

<a id="sym-917739"></a>

## FWorldStreamingSpatialPlotViewExtender::ExtendContextMenu::__anon71b0b20c1002

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 663 · function

```
FWorldStreamingSpatialPlotViewExtender::ExtendContextMenu::__anon71b0b20c1002()
```

Лямбда AST · строки 663–663

```
663 Захват лямбды — []
663 Возвращает false
```

<a id="sym-917740"></a>

## FWorldStreamingSpatialPlotViewExtender::ExtendContextMenu::__anon71b0b20c1102

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 673 · function

```
FWorldStreamingSpatialPlotViewExtender::ExtendContextMenu::__anon71b0b20c1102(const FStreamingContainerInfo& ContainerInfo)
```

Лямбда AST · строки 673–704

```
672 Захват лямбды — [this, &InOutMenuBuilder, &Region, &bAddedContent]
674 Вызывает InOutMenuBuilder.BeginSection(NAME_None, FText::Format(LOCTEXT("StreamingContainerSection", "Streaming Container: {0}"), Region.Label))
675 Вызывает InOutMenuBuilder.AddMenuEntry( LOCTEXT("CopyStreamingContainerNameToClipboard", "Copy Name To Clipboard"), LOCTEXT("CopyStreamingContainerNameToClipboardTooltip", "Copy Streaming Container name into the clipboard"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([ClipboardText=FString(ContainerInfo.Name)]() { FPlatformApplicationMisc::ClipboardCopy(*ClipboardText); })), NAME_None, EUserInterfaceActionType::Button )
684 Если (IsMemoryVisualizationMode(VisualizationMode) && MemoryEstimator.IsReady())
686   Если (const FContainerMemoryData* ContainerData = MemoryEstimator.GetContainerMemoryData(ContainerInfo.ContainerId))
688     Объявляет — const uint64 ContainerId = ContainerInfo.ContainerId;
690     Объявляет — FMemoryDrilldownSource Source;
691     Записывает в Source.Label значение FText::FromString(ContainerInfo.Name)
692     Записывает в Source.QueryTime значение MemoryEstimator.GetLastQueriedTime()
693     Записывает в Source.TotalBytes значение ContainerData->TotalMemoryBytes
694     Записывает в Source.UniqueBytes значение ContainerData->UniqueMemoryBytes
695     Записывает в Source.SharedBytes значение ContainerData->SharedMemoryBytes
696     Вызывает PopulateDrilldownPackages(Source, MemoryEstimator, ContainerId)
697     Вызывает AddMemoryProfilerDrilldown(InOutMenuBuilder, MoveTemp(Source))
701 Вызывает InOutMenuBuilder.EndSection()
703 Записывает в bAddedContent значение true
```

<a id="sym-917741"></a>

## FWorldStreamingSpatialPlotViewExtender::ExtendContextMenu::__anon71b0b20c1102::__anon71b0b20c1202

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 679 · function

```
FWorldStreamingSpatialPlotViewExtender::ExtendContextMenu::__anon71b0b20c1102::__anon71b0b20c1202()
```

Лямбда AST · строки 679–679

```
679 Захват лямбды — [ClipboardText=FString(ContainerInfo.Name)]
679 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardText)
```

<a id="sym-917742"></a>

## FWorldStreamingSpatialPlotViewExtender::Tick

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 710 · function

```
void FWorldStreamingSpatialPlotViewExtender::Tick(const UE::Insights::SpatialProfiler::FSpatialPlotViewExtenderTickParams & InTickParams)
```

AST · строки 710–753

```
712 Записывает в CachedCurrentTraceTime значение InTickParams.CurrentTraceTime
714 Если (WorldStreamingInsightsProvider && AnalysisSession)
718   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
720   Объявляет — uint64 NewWorldId = FindWorldAtTime(CachedCurrentTraceTime);
721   Если (NewWorldId != CachedWorldId)
726     Если (NewWorldId != UINT64_MAX)
728       Если (LastValidWorldId != UINT64_MAX && NewWorldId != LastValidWorldId)
730         Вызывает ContainerVisibilityOverrides.Empty()
731         Вызывает TagVisibilityOverrides.Empty()
732         Вызывает UntaggedVisibilityOverrides.Empty()
733         Вызывает NewTagDefaultPerGroup.Empty()
734         Операция — FilterChangeSerial++
736       Записывает в LastValidWorldId значение NewWorldId
738     Записывает в CachedWorldId значение NewWorldId
741   Вызывает RefreshVisibilityCacheIfNeeded()
743   Если (IsMemoryVisualizationMode(VisualizationMode))
745     Объявляет — const bool bWasReady = MemoryEstimator.IsReady();
746     Вызывает MemoryEstimator.Tick(CachedCurrentTraceTime, CachedWorldId)
747     Если (!bWasReady && MemoryEstimator.IsReady())
749       Операция — FilterChangeSerial++
```

<a id="sym-917743"></a>

## FWorldStreamingSpatialPlotViewExtender::GetChangeSerial

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 755 · function

```
uint32 FWorldStreamingSpatialPlotViewExtender::GetChangeSerial() const
```

AST · строки 755–766

```
757 Объявляет — uint32 ChangeSerial = FilterChangeSerial;
758 Если (WorldStreamingInsightsProvider && AnalysisSession)
760   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
762   Обновляет ChangeSerial операцией += с WorldStreamingInsightsProvider->GetChangeSerial()
765 Возвращает ChangeSerial
```

<a id="sym-917744"></a>

## FWorldStreamingSpatialPlotViewExtender::HasDataForSession

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 768 · function

```
bool FWorldStreamingSpatialPlotViewExtender::HasDataForSession(const TraceServices::IAnalysisSession & InAnalysisSession) const
```

AST · строки 768–776

```
770 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(InAnalysisSession);
771 Если (const IWorldStreamingInsightsProvider* Provider = InAnalysisSession.ReadProvider<IWorldStreamingInsightsProvider>(GetWorldStreamingInsightsProviderName()))
773   Возвращает Provider->GetStreamingWorldCount() > 0
775 Возвращает false
```

<a id="sym-917745"></a>

## FWorldStreamingSpatialPlotViewExtender::GetVisualizationMode

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 778 · function

```
EStreamingVisualizationMode FWorldStreamingSpatialPlotViewExtender::GetVisualizationMode() const
```

AST · строки 778–781

```
780 Возвращает VisualizationMode
```

<a id="sym-917746"></a>

## FWorldStreamingSpatialPlotViewExtender::SetVisualizationMode

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 783 · function

```
void FWorldStreamingSpatialPlotViewExtender::SetVisualizationMode(EStreamingVisualizationMode InMode)
```

AST · строки 783–787

```
785 Записывает в VisualizationMode значение InMode
786 Операция — FilterChangeSerial++
```

<a id="sym-917747"></a>

## FWorldStreamingSpatialPlotViewExtender::GetPalette

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 789 · function

```
EStreamingPalette FWorldStreamingSpatialPlotViewExtender::GetPalette() const
```

AST · строки 789–792

```
791 Возвращает Palette
```

<a id="sym-917748"></a>

## FWorldStreamingSpatialPlotViewExtender::SetPalette

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 794 · function

```
void FWorldStreamingSpatialPlotViewExtender::SetPalette(EStreamingPalette InPalette)
```

AST · строки 794–798

```
796 Записывает в Palette значение InPalette
797 Операция — FilterChangeSerial++
```

<a id="sym-917749"></a>

## FWorldStreamingSpatialPlotViewExtender::IsFixedScaleEnabled

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 800 · function

```
bool FWorldStreamingSpatialPlotViewExtender::IsFixedScaleEnabled() const
```

AST · строки 800–803

```
802 Возвращает bFixedScale
```

<a id="sym-917750"></a>

## FWorldStreamingSpatialPlotViewExtender::SetFixedScaleEnabled

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 805 · function

```
void FWorldStreamingSpatialPlotViewExtender::SetFixedScaleEnabled(bool bInEnabled)
```

AST · строки 805–809

```
807 Записывает в bFixedScale значение bInEnabled
808 Операция — FilterChangeSerial++
```

<a id="sym-917751"></a>

## FWorldStreamingSpatialPlotViewExtender::GetFixedScaleMax

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 811 · function

```
int32 FWorldStreamingSpatialPlotViewExtender::GetFixedScaleMax() const
```

AST · строки 811–814

```
813 Возвращает FixedScaleMaxMiB
```

<a id="sym-917752"></a>

## FWorldStreamingSpatialPlotViewExtender::SetFixedScaleMax

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 816 · function

```
void FWorldStreamingSpatialPlotViewExtender::SetFixedScaleMax(int32 InMaxMiB)
```

AST · строки 816–820

```
818 Записывает в FixedScaleMaxMiB значение FMath::Max(1, InMaxMiB)
819 Операция — FilterChangeSerial++
```

<a id="sym-917753"></a>

## FWorldStreamingSpatialPlotViewExtender::GetAutoScaleMax

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 822 · function

```
int32 FWorldStreamingSpatialPlotViewExtender::GetAutoScaleMax(EStreamingVisualizationMode InMode) const
```

AST · строки 822–841

```
824 Объявляет — int64 MaxBytes = 0;
825 Выбор ветви — switch (InMode)
827   Ветка EStreamingVisualizationMode::MemoryTotal
828     Записывает в MaxBytes значение MemoryEstimator.GetMaxContainerMemory()
829     Выходит из ближайшего цикла или switch — break;
830   Ветка EStreamingVisualizationMode::MemoryUnique
831     Записывает в MaxBytes значение MemoryEstimator.GetMaxContainerUniqueMemory()
832     Выходит из ближайшего цикла или switch — break;
833   Ветка EStreamingVisualizationMode::MemoryShared
834     Записывает в MaxBytes значение MemoryEstimator.GetMaxContainerSharedMemory()
835     Выходит из ближайшего цикла или switch — break;
836   Ветка default
837     Записывает в MaxBytes значение MemoryEstimator.GetMaxContainerMemory()
838     Выходит из ближайшего цикла или switch — break;
840 Возвращает FMath::CeilToInt32(static_cast<double>(MaxBytes) / (1024.0 * 1024.0))
```

<a id="sym-917754"></a>

## FWorldStreamingSpatialPlotViewExtender::HasMemorySource

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 843 · function

```
bool FWorldStreamingSpatialPlotViewExtender::HasMemorySource() const
```

Возвращает результат MemoryEstimator.HasMemorySource без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 843–846

```
845 Возвращает MemoryEstimator.HasMemorySource()
```

<a id="sym-917755"></a>

## FWorldStreamingSpatialPlotViewExtender::IsMemorySourceReady

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 848 · function

```
bool FWorldStreamingSpatialPlotViewExtender::IsMemorySourceReady() const
```

Возвращает результат MemoryEstimator.IsMemorySourceReady без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 848–851

```
850 Возвращает MemoryEstimator.IsMemorySourceReady()
```

<a id="sym-917756"></a>

## FWorldStreamingSpatialPlotViewExtender::HasDependencyData

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 853 · function

```
bool FWorldStreamingSpatialPlotViewExtender::HasDependencyData() const
```

Возвращает результат MemoryEstimator.HasDependencyData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 853–856

```
855 Возвращает MemoryEstimator.HasDependencyData()
```

<a id="sym-917757"></a>

## FWorldStreamingSpatialPlotViewExtender::HasPriorityData

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 858 · function

```
bool FWorldStreamingSpatialPlotViewExtender::HasPriorityData() const
```

AST · строки 858–861

```
860 Возвращает bHasPriorityData
```

<a id="sym-917758"></a>

## FWorldStreamingSpatialPlotViewExtender::SetContainerVisibility

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 863 · function

```
void FWorldStreamingSpatialPlotViewExtender::SetContainerVisibility(uint64 InContainerId,bool bInVisible)
```

AST · строки 863–867

```
865 Вызывает ContainerVisibilityOverrides.Add(InContainerId, bInVisible)
866 Операция — FilterChangeSerial++
```

<a id="sym-917759"></a>

## FWorldStreamingSpatialPlotViewExtender::ClearContainerOverride

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 869 · function

```
void FWorldStreamingSpatialPlotViewExtender::ClearContainerOverride(uint64 InContainerId)
```

AST · строки 869–873

```
871 Вызывает ContainerVisibilityOverrides.Remove(InContainerId)
872 Операция — FilterChangeSerial++
```

<a id="sym-917760"></a>

## FWorldStreamingSpatialPlotViewExtender::ClearAllContainerOverrides

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 875 · function

```
void FWorldStreamingSpatialPlotViewExtender::ClearAllContainerOverrides()
```

AST · строки 875–879

```
877 Вызывает ContainerVisibilityOverrides.Empty()
878 Операция — FilterChangeSerial++
```

<a id="sym-917761"></a>

## FWorldStreamingSpatialPlotViewExtender::HideAllRootContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 881 · function

```
void FWorldStreamingSpatialPlotViewExtender::HideAllRootContainers()
```

AST · строки 881–897

```
883 Если (!WorldStreamingInsightsProvider || !AnalysisSession || CachedWorldId == UINT64_MAX)
885   Завершает вызов без значения
888 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
891 Вызывает ContainerVisibilityOverrides.Empty()
892 Вызывает WorldStreamingInsightsProvider->EnumerateRootStreamingContainers(CachedWorldId, [this](const FStreamingContainerInfo& ContainerInfo) { ContainerVisibilityOverrides.Add(ContainerInfo.ContainerId, false); })
896 Операция — FilterChangeSerial++
```

<a id="sym-917762"></a>

## FWorldStreamingSpatialPlotViewExtender::HideAllRootContainers::__anon71b0b20c1302

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 893 · function

```
FWorldStreamingSpatialPlotViewExtender::HideAllRootContainers::__anon71b0b20c1302(const FStreamingContainerInfo& ContainerInfo)
```

Лямбда AST · строки 893–895

```
892 Захват лямбды — [this]
894 Вызывает ContainerVisibilityOverrides.Add(ContainerInfo.ContainerId, false)
```

<a id="sym-917763"></a>

## FWorldStreamingSpatialPlotViewExtender::IsContainerVisible

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 899 · function

```
bool FWorldStreamingSpatialPlotViewExtender::IsContainerVisible(uint64 InContainerId) const
```

AST · строки 899–906

```
901 Если (const bool* CachedPtr = ResolvedContainerVisibility.Find(InContainerId))
903   Возвращает *CachedPtr
905 Возвращает true
```

<a id="sym-917764"></a>

## FWorldStreamingSpatialPlotViewExtender::ResolveContainerVisibility

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 908 · function

```
bool FWorldStreamingSpatialPlotViewExtender::ResolveContainerVisibility(uint64 InContainerId) const
```

AST · строки 908–931

```
912 Объявляет — uint64 CurrentId = InContainerId;
913 Цикл с условием — while (CurrentId != 0)
915   Если (const bool* OverridePtr = ContainerVisibilityOverrides.Find(CurrentId))
917     Возвращает *OverridePtr
920   Объявляет — uint64 ParentId = 0;
921   Если (WorldStreamingInsightsProvider)
923     Вызывает WorldStreamingInsightsProvider->ReadStreamingContainer(CachedWorldId, CurrentId, [&ParentId](const FStreamingContainerInfo& Info) { ParentId = Info.ParentId; })
928   Записывает в CurrentId значение ParentId
930 Возвращает true
```

<a id="sym-917765"></a>

## FWorldStreamingSpatialPlotViewExtender::ResolveContainerVisibility::__anon71b0b20c1402

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 924 · function

```
FWorldStreamingSpatialPlotViewExtender::ResolveContainerVisibility::__anon71b0b20c1402(const FStreamingContainerInfo& Info)
```

Лямбда AST · строки 924–926

```
923 Захват лямбды — [&ParentId]
925 Записывает в ParentId значение Info.ParentId
```

<a id="sym-917766"></a>

## FWorldStreamingSpatialPlotViewExtender::SetTagVisibility

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 933 · function

```
void FWorldStreamingSpatialPlotViewExtender::SetTagVisibility(uint64 InTagId,bool bInVisible)
```

AST · строки 933–937

```
935 Вызывает TagVisibilityOverrides.Add(InTagId, bInVisible)
936 Операция — FilterChangeSerial++
```

<a id="sym-917767"></a>

## FWorldStreamingSpatialPlotViewExtender::ClearTagOverride

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 939 · function

```
void FWorldStreamingSpatialPlotViewExtender::ClearTagOverride(uint64 InTagId)
```

AST · строки 939–943

```
941 Вызывает TagVisibilityOverrides.Remove(InTagId)
942 Операция — FilterChangeSerial++
```

<a id="sym-917768"></a>

## FWorldStreamingSpatialPlotViewExtender::SetUntaggedVisibility

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 945 · function

```
void FWorldStreamingSpatialPlotViewExtender::SetUntaggedVisibility(uint64 InGroupId,bool bInVisible)
```

AST · строки 945–949

```
947 Вызывает UntaggedVisibilityOverrides.Add(InGroupId, bInVisible)
948 Операция — FilterChangeSerial++
```

<a id="sym-917769"></a>

## FWorldStreamingSpatialPlotViewExtender::ClearAllTagOverrides

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 951 · function

```
void FWorldStreamingSpatialPlotViewExtender::ClearAllTagOverrides()
```

AST · строки 951–957

```
953 Вызывает TagVisibilityOverrides.Empty()
954 Вызывает UntaggedVisibilityOverrides.Empty()
955 Вызывает NewTagDefaultPerGroup.Empty()
956 Операция — FilterChangeSerial++
```

<a id="sym-917770"></a>

## FWorldStreamingSpatialPlotViewExtender::IsTagVisible

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 959 · function

```
bool FWorldStreamingSpatialPlotViewExtender::IsTagVisible(uint64 InTagId) const
```

AST · строки 959–966

```
961 Если (const bool* CachedPtr = ResolvedTagVisibility.Find(InTagId))
963   Возвращает *CachedPtr
965 Возвращает true
```

<a id="sym-917771"></a>

## FWorldStreamingSpatialPlotViewExtender::ResolveTagVisibility

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 968 · function

```
bool FWorldStreamingSpatialPlotViewExtender::ResolveTagVisibility(uint64 InTagId) const
```

AST · строки 968–993

```
972 Объявляет — uint64 CurrentId = InTagId;
973 Объявляет — uint64 GroupId = 0;
974 Цикл с условием — while (CurrentId != 0)
976   Если (const bool* OverridePtr = TagVisibilityOverrides.Find(CurrentId))
978     Возвращает *OverridePtr
981   Объявляет — uint64 ParentId = 0;
982   Если (WorldStreamingInsightsProvider)
984     Вызывает WorldStreamingInsightsProvider->ReadStreamingTag(CurrentId, [&ParentId, &GroupId](const FStreamingTag& Tag) { ParentId = Tag.ParentId; GroupId = Tag.GroupId; })
990   Записывает в CurrentId значение ParentId
992 Возвращает GetNewTagDefaultForGroup(GroupId)
```

<a id="sym-917772"></a>

## FWorldStreamingSpatialPlotViewExtender::ResolveTagVisibility::__anon71b0b20c1502

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 985 · function

```
FWorldStreamingSpatialPlotViewExtender::ResolveTagVisibility::__anon71b0b20c1502(const FStreamingTag& Tag)
```

Лямбда AST · строки 985–988

```
984 Захват лямбды — [&ParentId, &GroupId]
986 Записывает в ParentId значение Tag.ParentId
987 Записывает в GroupId значение Tag.GroupId
```

<a id="sym-917773"></a>

## FWorldStreamingSpatialPlotViewExtender::IsUntaggedVisibleForGroup

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 995 · function

```
bool FWorldStreamingSpatialPlotViewExtender::IsUntaggedVisibleForGroup(uint64 InGroupId) const
```

AST · строки 995–1002

```
997 Если (const bool* OverridePtr = UntaggedVisibilityOverrides.Find(InGroupId))
999   Возвращает *OverridePtr
1001 Возвращает true
```

<a id="sym-917774"></a>

## FWorldStreamingSpatialPlotViewExtender::PropagateContainerHiddenToAncestors

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 1004 · function

```
void FWorldStreamingSpatialPlotViewExtender::PropagateContainerHiddenToAncestors(uint64 InContainerId)
```

AST · строки 1004–1058

```
1006 Если (!WorldStreamingInsightsProvider || !AnalysisSession || CachedWorldId == UINT64_MAX)
1008   Завершает вызов без значения
1011 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
1013 Объявляет — uint64 CurrentId = InContainerId;
1014 Цикл с условием — while (CurrentId != 0)
1016   Объявляет — uint64 ParentId = 0;
1017   Вызывает WorldStreamingInsightsProvider->ReadStreamingContainer(CachedWorldId, CurrentId, [&ParentId](const FStreamingContainerInfo& Info) { ParentId = Info.ParentId; })
1022   Если (ParentId == 0)
1024     Выходит из ближайшего цикла или switch — break;
1028   Если (const bool* Override = ContainerVisibilityOverrides.Find(ParentId))
1030     Если (!*Override)
1032       Выходит из ближайшего цикла или switch — break;
1038   Объявляет — TArray<uint64> VisibleSiblingsToProtect;
1039   Вызывает WorldStreamingInsightsProvider->EnumerateChildStreamingContainers(CachedWorldId, ParentId, [this, &VisibleSiblingsToProtect](const FStreamingContainerInfo& ChildInfo) { if (!ContainerVisibilityOverrides.Contains(ChildInfo.ContainerId) && ResolveContainerVisibility(ChildInfo.ContainerId)) { VisibleSiblingsToProtect.Add(ChildInfo.ContainerId); } })
1047   Вызывает ContainerVisibilityOverrides.Add(ParentId, false)
1049   Перебор — for (uint64 SiblingId : VisibleSiblingsToProtect)
1051     Вызывает ContainerVisibilityOverrides.Add(SiblingId, true)
1054   Записывает в CurrentId значение ParentId
1057 Операция — FilterChangeSerial++
```

<a id="sym-917775"></a>

## FWorldStreamingSpatialPlotViewExtender::PropagateContainerHiddenToAncestors::__anon71b0b20c1602

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 1018 · function

```
FWorldStreamingSpatialPlotViewExtender::PropagateContainerHiddenToAncestors::__anon71b0b20c1602(const FStreamingContainerInfo& Info)
```

Лямбда AST · строки 1018–1020

```
1017 Захват лямбды — [&ParentId]
1019 Записывает в ParentId значение Info.ParentId
```

<a id="sym-917776"></a>

## FWorldStreamingSpatialPlotViewExtender::PropagateContainerHiddenToAncestors::__anon71b0b20c1702

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 1040 · function

```
FWorldStreamingSpatialPlotViewExtender::PropagateContainerHiddenToAncestors::__anon71b0b20c1702(const FStreamingContainerInfo& ChildInfo)
```

Лямбда AST · строки 1040–1045

```
1039 Захват лямбды — [this, &VisibleSiblingsToProtect]
1041 Если (!ContainerVisibilityOverrides.Contains(ChildInfo.ContainerId) && ResolveContainerVisibility(ChildInfo.ContainerId))
1043   Вызывает VisibleSiblingsToProtect.Add(ChildInfo.ContainerId)
```

<a id="sym-917777"></a>

## FWorldStreamingSpatialPlotViewExtender::SetNewTagDefaultForGroup

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 1060 · function

```
void FWorldStreamingSpatialPlotViewExtender::SetNewTagDefaultForGroup(uint64 InGroupId,bool bInVisible)
```

AST · строки 1060–1064

```
1062 Вызывает NewTagDefaultPerGroup.Add(InGroupId, bInVisible)
1063 Операция — FilterChangeSerial++
```

<a id="sym-917778"></a>

## FWorldStreamingSpatialPlotViewExtender::GetNewTagDefaultForGroup

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 1066 · function

```
bool FWorldStreamingSpatialPlotViewExtender::GetNewTagDefaultForGroup(uint64 InGroupId) const
```

AST · строки 1066–1073

```
1068 Если (const bool* Default = NewTagDefaultPerGroup.Find(InGroupId))
1070   Возвращает *Default
1072 Возвращает true
```

<a id="sym-917779"></a>

## FWorldStreamingSpatialPlotViewExtender::GetProviderChangeSerial

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 1075 · function

```
uint32 FWorldStreamingSpatialPlotViewExtender::GetProviderChangeSerial() const
```

AST · строки 1075–1083

```
1077 Если (WorldStreamingInsightsProvider && AnalysisSession)
1079   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
1080   Возвращает WorldStreamingInsightsProvider->GetChangeSerial()
1082 Возвращает 0
```

<a id="sym-917780"></a>

## FWorldStreamingSpatialPlotViewExtender::GetWorldId

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 1085 · function

```
uint64 FWorldStreamingSpatialPlotViewExtender::GetWorldId() const
```

AST · строки 1085–1088

```
1087 Возвращает CachedWorldId
```

<a id="sym-917781"></a>

## FWorldStreamingSpatialPlotViewExtender::EnumerateRootContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 1090 · function

```
void FWorldStreamingSpatialPlotViewExtender::EnumerateRootContainers(TFunctionRef<void (const FStreamingContainerInfo &)> InCallback) const
```

AST · строки 1090–1097

```
1092 Если (WorldStreamingInsightsProvider && AnalysisSession && CachedWorldId != UINT64_MAX)
1094   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
1095   Вызывает WorldStreamingInsightsProvider->EnumerateRootStreamingContainers(CachedWorldId, InCallback)
```

<a id="sym-917782"></a>

## FWorldStreamingSpatialPlotViewExtender::EnumerateChildContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 1099 · function

```
void FWorldStreamingSpatialPlotViewExtender::EnumerateChildContainers(uint64 InContainerId,TFunctionRef<void (const FStreamingContainerInfo &)> InCallback) const
```

AST · строки 1099–1106

```
1101 Если (WorldStreamingInsightsProvider && AnalysisSession && CachedWorldId != UINT64_MAX)
1103   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
1104   Вызывает WorldStreamingInsightsProvider->EnumerateChildStreamingContainers(CachedWorldId, InContainerId, InCallback)
```

<a id="sym-917783"></a>

## FWorldStreamingSpatialPlotViewExtender::EnumerateContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 1108 · function

```
void FWorldStreamingSpatialPlotViewExtender::EnumerateContainers(TFunctionRef<void (const FStreamingContainerInfo &)> InCallback) const
```

AST · строки 1108–1115

```
1110 Если (WorldStreamingInsightsProvider && AnalysisSession && CachedWorldId != UINT64_MAX)
1112   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
1113   Вызывает WorldStreamingInsightsProvider->EnumerateStreamingContainers(CachedWorldId, InCallback)
```

<a id="sym-917784"></a>

## FWorldStreamingSpatialPlotViewExtender::EnumerateTagGroups

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 1117 · function

```
void FWorldStreamingSpatialPlotViewExtender::EnumerateTagGroups(TFunctionRef<void (const FStreamingTagGroup &)> InCallback) const
```

AST · строки 1117–1124

```
1119 Если (WorldStreamingInsightsProvider && AnalysisSession)
1121   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
1122   Вызывает WorldStreamingInsightsProvider->EnumerateStreamingTagGroups(InCallback)
```

<a id="sym-917785"></a>

## FWorldStreamingSpatialPlotViewExtender::EnumerateTagsInGroup

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 1126 · function

```
void FWorldStreamingSpatialPlotViewExtender::EnumerateTagsInGroup(uint64 InGroupId,TFunctionRef<void (const FStreamingTag &)> InCallback) const
```

AST · строки 1126–1133

```
1128 Если (WorldStreamingInsightsProvider && AnalysisSession)
1130   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
1131   Вызывает WorldStreamingInsightsProvider->EnumerateStreamingTagsInGroup(InGroupId, InCallback)
```

<a id="sym-917786"></a>

## FWorldStreamingSpatialPlotViewExtender::GetStreamingContainerCount

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 1135 · function

```
uint32 FWorldStreamingSpatialPlotViewExtender::GetStreamingContainerCount() const
```

AST · строки 1135–1143

```
1137 Если (WorldStreamingInsightsProvider && AnalysisSession && CachedWorldId != UINT64_MAX)
1139   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
1140   Возвращает WorldStreamingInsightsProvider->GetStreamingContainerCount(CachedWorldId)
1142 Возвращает 0
```

<a id="sym-917787"></a>

## FWorldStreamingSpatialPlotViewExtender::FindWorldAtTime

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 1145 · function

```
uint64 FWorldStreamingSpatialPlotViewExtender::FindWorldAtTime(double InTime) const
```

AST · строки 1145–1167

```
1147 Объявляет — uint64 WorldId = UINT64_MAX;
1149 Если (WorldStreamingInsightsProvider && AnalysisSession)
1151   Объявляет — bool bFoundWorld = false;
1153   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
1156   Вызывает WorldStreamingInsightsProvider->EnumerateStreamingWorldsAtTime(InTime, [&WorldId, &bFoundWorld](const FStreamingWorldInfo& WorldInfo) { if (!bFoundWorld) { WorldId = WorldInfo.WorldId; bFoundWorld = true; } })
1166 Возвращает WorldId
```

<a id="sym-917788"></a>

## FWorldStreamingSpatialPlotViewExtender::FindWorldAtTime::__anon71b0b20c1802

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 1157 · function

```
FWorldStreamingSpatialPlotViewExtender::FindWorldAtTime::__anon71b0b20c1802(const FStreamingWorldInfo& WorldInfo)
```

Лямбда AST · строки 1157–1163

```
1156 Захват лямбды — [&WorldId, &bFoundWorld]
1158 Если (!bFoundWorld)
1160   Записывает в WorldId значение WorldInfo.WorldId
1161   Записывает в bFoundWorld значение true
```

<a id="sym-917789"></a>

## FWorldStreamingSpatialPlotViewExtender::PassesTagFilter

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 1169 · function

```
bool FWorldStreamingSpatialPlotViewExtender::PassesTagFilter(const TArray<uint64> & InContainerTags,const TArray<uint64> & InKnownGroups) const
```

AST · строки 1169–1208

```
1171 Перебор — for (uint64 GroupId : InKnownGroups)
1173   Объявляет — bool bHasTagInGroup = false;
1174   Объявляет — bool bHasVisibleTagInGroup = false;
1176   Перебор — for (uint64 TagId : InContainerTags)
1178     Вызывает WorldStreamingInsightsProvider->ReadStreamingTag(TagId, [this, &GroupId, &bHasTagInGroup, &bHasVisibleTagInGroup](const FStreamingTag& Tag) { if (Tag.GroupId == GroupId) { bHasTagInGroup = true; if (IsTagVisible(Tag.TagId)) { bHasVisibleTagInGroup = true; } } })
1191   Если (bHasTagInGroup)
1193     Если (!bHasVisibleTagInGroup)
1195       Возвращает false
1198   Иначе
1200     Если (!IsUntaggedVisibleForGroup(GroupId))
1202       Возвращает false
1207 Возвращает true
```

<a id="sym-917790"></a>

## FWorldStreamingSpatialPlotViewExtender::PassesTagFilter::__anon71b0b20c1902

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 1179 · function

```
FWorldStreamingSpatialPlotViewExtender::PassesTagFilter::__anon71b0b20c1902(const FStreamingTag& Tag)
```

Лямбда AST · строки 1179–1188

```
1178 Захват лямбды — [this, &GroupId, &bHasTagInGroup, &bHasVisibleTagInGroup]
1180 Если (Tag.GroupId == GroupId)
1182   Записывает в bHasTagInGroup значение true
1183   Если (IsTagVisible(Tag.TagId))
1185     Записывает в bHasVisibleTagInGroup значение true
```

<a id="sym-917791"></a>

## FWorldStreamingSpatialPlotViewExtender::HasControlPanel

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 1210 · function

```
bool FWorldStreamingSpatialPlotViewExtender::HasControlPanel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1210–1213

```
1212 Возвращает true
```

<a id="sym-917792"></a>

## FWorldStreamingSpatialPlotViewExtender::CreateControlPanel

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 1215 · function

```
TSharedPtr<SWidget> FWorldStreamingSpatialPlotViewExtender::CreateControlPanel()
```

AST · строки 1215–1219

```
1217 Возвращает SNew(SWorldStreamingFilterPanel) .Extender(this)
```

<a id="sym-917793"></a>

## FWorldStreamingSpatialPlotViewExtender::RefreshVisibilityCacheIfNeeded

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 1221 · function

```
void FWorldStreamingSpatialPlotViewExtender::RefreshVisibilityCacheIfNeeded()
```

AST · строки 1221–1261

```
1223 Вызывает check(IsInGameThread())
1225 Если (!WorldStreamingInsightsProvider || !AnalysisSession)
1227   Вызывает ResolvedContainerVisibility.Empty()
1228   Вызывает ResolvedTagVisibility.Empty()
1229   Завершает вызов без значения
1232 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
1234 Объявляет — uint32 CurrentProviderSerial = WorldStreamingInsightsProvider->GetChangeSerial();
1235 Если (LastResolvedFilterChangeSerial == FilterChangeSerial && LastResolvedProviderChangeSerial == CurrentProviderSerial)
1237   Завершает вызов без значения
1241 Если (CachedWorldId != UINT64_MAX)
1243   Записывает в LastResolvedFilterChangeSerial значение FilterChangeSerial
1244   Записывает в LastResolvedProviderChangeSerial значение CurrentProviderSerial
1246   Вызывает ResolvedContainerVisibility.Empty()
1247   Вызывает WorldStreamingInsightsProvider->EnumerateStreamingContainers(CachedWorldId, [this](const FStreamingContainerInfo& ContainerInfo) { ResolvedContainerVisibility.Add(ContainerInfo.ContainerId, ResolveContainerVisibility(ContainerInfo.ContainerId)); })
1252   Вызывает ResolvedTagVisibility.Empty()
1253   Вызывает WorldStreamingInsightsProvider->EnumerateStreamingTagGroups([this](const FStreamingTagGroup& TagGroup) { WorldStreamingInsightsProvider->EnumerateStreamingTagsInGroup(TagGroup.GroupId, [this](const FStreamingTag& Tag) { ResolvedTagVisibility.Add(Tag.TagId, ResolveTagVisibility(Tag.TagId)); }); })
```

<a id="sym-917794"></a>

## FWorldStreamingSpatialPlotViewExtender::RefreshVisibilityCacheIfNeeded::__anon71b0b20c1a02

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 1248 · function

```
FWorldStreamingSpatialPlotViewExtender::RefreshVisibilityCacheIfNeeded::__anon71b0b20c1a02(const FStreamingContainerInfo& ContainerInfo)
```

Лямбда AST · строки 1248–1250

```
1247 Захват лямбды — [this]
1249 Вызывает ResolvedContainerVisibility.Add(ContainerInfo.ContainerId, ResolveContainerVisibility(ContainerInfo.ContainerId))
```

<a id="sym-917795"></a>

## FWorldStreamingSpatialPlotViewExtender::RefreshVisibilityCacheIfNeeded::__anon71b0b20c1b02

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 1254 · function

```
FWorldStreamingSpatialPlotViewExtender::RefreshVisibilityCacheIfNeeded::__anon71b0b20c1b02(const FStreamingTagGroup& TagGroup)
```

Лямбда AST · строки 1254–1259

```
1253 Захват лямбды — [this]
1255 Вызывает WorldStreamingInsightsProvider->EnumerateStreamingTagsInGroup(TagGroup.GroupId, [this](const FStreamingTag& Tag) { ResolvedTagVisibility.Add(Tag.TagId, ResolveTagVisibility(Tag.TagId)); })
```

<a id="sym-917796"></a>

## FWorldStreamingSpatialPlotViewExtender::RefreshVisibilityCacheIfNeeded::__anon71b0b20c1b02::__anon71b0b20c1c02

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.cpp, строка 1256 · function

```
FWorldStreamingSpatialPlotViewExtender::RefreshVisibilityCacheIfNeeded::__anon71b0b20c1b02::__anon71b0b20c1c02(const FStreamingTag& Tag)
```

Лямбда AST · строки 1256–1258

```
1255 Захват лямбды — [this]
1257 Вызывает ResolvedTagVisibility.Add(Tag.TagId, ResolveTagVisibility(Tag.TagId))
```

<a id="sym-917797"></a>

## IsMemoryVisualizationMode

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 25 · function

```
bool IsMemoryVisualizationMode(EStreamingVisualizationMode InMode)
```

AST · строки 25–30

```
27 Возвращает InMode == EStreamingVisualizationMode::MemoryTotal || InMode == EStreamingVisualizationMode::MemoryUnique || InMode == EStreamingVisualizationMode::MemoryShared
```

<a id="sym-917798"></a>

## UsesColorGradient

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 32 · function

```
bool UsesColorGradient(EStreamingVisualizationMode InMode)
```

AST · строки 32–35

```
34 Возвращает InMode == EStreamingVisualizationMode::Priority || IsMemoryVisualizationMode(InMode)
```

<a id="sym-917799"></a>

## FWorldStreamingSpatialPlotViewExtender::OnBeginSession

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 48 · prototype

```
void FWorldStreamingSpatialPlotViewExtender::OnBeginSession(const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0918.md#sym-917721)

Комментарий исходника

```
~ Begin ISpatialPlotViewExtender Interface
```

<a id="sym-917800"></a>

## FWorldStreamingSpatialPlotViewExtender::OnEndSession

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 49 · prototype

```
void FWorldStreamingSpatialPlotViewExtender::OnEndSession()
```

[Разбор связанной реализации](symbols-0918.md#sym-917722)

<a id="sym-917801"></a>

## FWorldStreamingSpatialPlotViewExtender::GetLayerName

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 51 · prototype

```
FName FWorldStreamingSpatialPlotViewExtender::GetLayerName() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917723)

<a id="sym-917802"></a>

## FWorldStreamingSpatialPlotViewExtender::GetLayerDisplayName

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 52 · prototype

```
FText FWorldStreamingSpatialPlotViewExtender::GetLayerDisplayName() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917724)

<a id="sym-917803"></a>

## FWorldStreamingSpatialPlotViewExtender::EnumerateRegions

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 54 · prototype

```
void FWorldStreamingSpatialPlotViewExtender::EnumerateRegions(TFunctionRef<void (const UE::Insights::SpatialProfiler::FSpatialPlotRegion &)> InCallback)
```

[Разбор связанной реализации](symbols-0918.md#sym-917725)

<a id="sym-917804"></a>

## FWorldStreamingSpatialPlotViewExtender::EnumerateMarkers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 55 · prototype

```
void FWorldStreamingSpatialPlotViewExtender::EnumerateMarkers(TFunctionRef<void (const UE::Insights::SpatialProfiler::FSpatialPlotMarker &)> InCallback)
```

[Разбор связанной реализации](symbols-0918.md#sym-917728)

<a id="sym-917805"></a>

## FWorldStreamingSpatialPlotViewExtender::GetLegend

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 57 · prototype

```
TOptional<UE::Insights::SpatialProfiler::FSpatialPlotLegend> FWorldStreamingSpatialPlotViewExtender::GetLegend() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917730)

<a id="sym-917806"></a>

## FWorldStreamingSpatialPlotViewExtender::AppendTooltip

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 59 · prototype

```
bool FWorldStreamingSpatialPlotViewExtender::AppendTooltip(FTooltipDrawState & InOutTooltip,const UE::Insights::SpatialProfiler::FSpatialPlotHitTestResult & InHitTestResult) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917731)

<a id="sym-917807"></a>

## FWorldStreamingSpatialPlotViewExtender::ExtendContextMenu

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 60 · prototype

```
bool FWorldStreamingSpatialPlotViewExtender::ExtendContextMenu(FMenuBuilder & InOutMenuBuilder,const UE::Insights::SpatialProfiler::FSpatialPlotHitTestResult & InHitTestResult) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917736)

<a id="sym-917808"></a>

## FWorldStreamingSpatialPlotViewExtender::Tick

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 62 · prototype

```
void FWorldStreamingSpatialPlotViewExtender::Tick(const UE::Insights::SpatialProfiler::FSpatialPlotViewExtenderTickParams & InTickParams)
```

[Разбор связанной реализации](symbols-0918.md#sym-917742)

<a id="sym-917809"></a>

## FWorldStreamingSpatialPlotViewExtender::GetChangeSerial

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 64 · prototype

```
uint32 FWorldStreamingSpatialPlotViewExtender::GetChangeSerial() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917743)

<a id="sym-917810"></a>

## FWorldStreamingSpatialPlotViewExtender::HasDataForSession

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 65 · prototype

```
bool FWorldStreamingSpatialPlotViewExtender::HasDataForSession(const TraceServices::IAnalysisSession & InAnalysisSession) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917744)

<a id="sym-917811"></a>

## FWorldStreamingSpatialPlotViewExtender::HasControlPanel

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 66 · prototype

```
bool FWorldStreamingSpatialPlotViewExtender::HasControlPanel() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917791)

<a id="sym-917812"></a>

## FWorldStreamingSpatialPlotViewExtender::CreateControlPanel

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 67 · prototype

```
TSharedPtr<SWidget> FWorldStreamingSpatialPlotViewExtender::CreateControlPanel()
```

[Разбор связанной реализации](symbols-0918.md#sym-917792)

<a id="sym-917813"></a>

## FWorldStreamingSpatialPlotViewExtender::SetContainerVisibility

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 71 · prototype

```
void FWorldStreamingSpatialPlotViewExtender::SetContainerVisibility(uint64 InContainerId,bool bInVisible)
```

[Разбор связанной реализации](symbols-0918.md#sym-917758)

Комментарий исходника

```
Filtering
```

<a id="sym-917814"></a>

## FWorldStreamingSpatialPlotViewExtender::ClearContainerOverride

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 72 · prototype

```
void FWorldStreamingSpatialPlotViewExtender::ClearContainerOverride(uint64 InContainerId)
```

[Разбор связанной реализации](symbols-0918.md#sym-917759)

<a id="sym-917815"></a>

## FWorldStreamingSpatialPlotViewExtender::ClearAllContainerOverrides

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 73 · prototype

```
void FWorldStreamingSpatialPlotViewExtender::ClearAllContainerOverrides()
```

[Разбор связанной реализации](symbols-0918.md#sym-917760)

<a id="sym-917816"></a>

## FWorldStreamingSpatialPlotViewExtender::HideAllRootContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 74 · prototype

```
void FWorldStreamingSpatialPlotViewExtender::HideAllRootContainers()
```

[Разбор связанной реализации](symbols-0918.md#sym-917761)

<a id="sym-917817"></a>

## FWorldStreamingSpatialPlotViewExtender::IsContainerVisible

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 75 · prototype

```
bool FWorldStreamingSpatialPlotViewExtender::IsContainerVisible(uint64 InContainerId) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917763)

<a id="sym-917818"></a>

## FWorldStreamingSpatialPlotViewExtender::SetTagVisibility

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 77 · prototype

```
void FWorldStreamingSpatialPlotViewExtender::SetTagVisibility(uint64 InTagId,bool bInVisible)
```

[Разбор связанной реализации](symbols-0918.md#sym-917766)

<a id="sym-917819"></a>

## FWorldStreamingSpatialPlotViewExtender::ClearTagOverride

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 78 · prototype

```
void FWorldStreamingSpatialPlotViewExtender::ClearTagOverride(uint64 InTagId)
```

[Разбор связанной реализации](symbols-0918.md#sym-917767)

<a id="sym-917820"></a>

## FWorldStreamingSpatialPlotViewExtender::SetUntaggedVisibility

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 79 · prototype

```
void FWorldStreamingSpatialPlotViewExtender::SetUntaggedVisibility(uint64 InGroupId,bool bInVisible)
```

[Разбор связанной реализации](symbols-0918.md#sym-917768)

<a id="sym-917821"></a>

## FWorldStreamingSpatialPlotViewExtender::ClearAllTagOverrides

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 80 · prototype

```
void FWorldStreamingSpatialPlotViewExtender::ClearAllTagOverrides()
```

[Разбор связанной реализации](symbols-0918.md#sym-917769)

<a id="sym-917822"></a>

## FWorldStreamingSpatialPlotViewExtender::IsTagVisible

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 81 · prototype

```
bool FWorldStreamingSpatialPlotViewExtender::IsTagVisible(uint64 InTagId) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917770)

<a id="sym-917823"></a>

## FWorldStreamingSpatialPlotViewExtender::IsUntaggedVisibleForGroup

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 82 · prototype

```
bool FWorldStreamingSpatialPlotViewExtender::IsUntaggedVisibleForGroup(uint64 InGroupId) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917773)

<a id="sym-917824"></a>

## FWorldStreamingSpatialPlotViewExtender::PropagateContainerHiddenToAncestors

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 84 · prototype

```
void FWorldStreamingSpatialPlotViewExtender::PropagateContainerHiddenToAncestors(uint64 InContainerId)
```

[Разбор связанной реализации](symbols-0918.md#sym-917774)

<a id="sym-917825"></a>

## FWorldStreamingSpatialPlotViewExtender::SetNewTagDefaultForGroup

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 85 · prototype

```
void FWorldStreamingSpatialPlotViewExtender::SetNewTagDefaultForGroup(uint64 InGroupId,bool bInVisible)
```

[Разбор связанной реализации](symbols-0918.md#sym-917777)

<a id="sym-917826"></a>

## FWorldStreamingSpatialPlotViewExtender::GetNewTagDefaultForGroup

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 86 · prototype

```
bool FWorldStreamingSpatialPlotViewExtender::GetNewTagDefaultForGroup(uint64 InGroupId) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917778)

<a id="sym-917827"></a>

## FWorldStreamingSpatialPlotViewExtender::GetProviderChangeSerial

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 88 · prototype

```
uint32 FWorldStreamingSpatialPlotViewExtender::GetProviderChangeSerial() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917779)

<a id="sym-917828"></a>

## FWorldStreamingSpatialPlotViewExtender::GetWorldId

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 89 · prototype

```
uint64 FWorldStreamingSpatialPlotViewExtender::GetWorldId() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917780)

<a id="sym-917829"></a>

## FWorldStreamingSpatialPlotViewExtender::EnumerateRootContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 90 · prototype

```
void FWorldStreamingSpatialPlotViewExtender::EnumerateRootContainers(TFunctionRef<void (const FStreamingContainerInfo &)> InCallback) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917781)

<a id="sym-917830"></a>

## FWorldStreamingSpatialPlotViewExtender::EnumerateChildContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 91 · prototype

```
void FWorldStreamingSpatialPlotViewExtender::EnumerateChildContainers(uint64 InContainerId,TFunctionRef<void (const FStreamingContainerInfo &)> InCallback) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917782)

<a id="sym-917831"></a>

## FWorldStreamingSpatialPlotViewExtender::EnumerateContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 92 · prototype

```
void FWorldStreamingSpatialPlotViewExtender::EnumerateContainers(TFunctionRef<void (const FStreamingContainerInfo &)> InCallback) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917783)

<a id="sym-917832"></a>

## FWorldStreamingSpatialPlotViewExtender::EnumerateTagGroups

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 93 · prototype

```
void FWorldStreamingSpatialPlotViewExtender::EnumerateTagGroups(TFunctionRef<void (const FStreamingTagGroup &)> InCallback) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917784)

<a id="sym-917833"></a>

## FWorldStreamingSpatialPlotViewExtender::EnumerateTagsInGroup

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 94 · prototype

```
void FWorldStreamingSpatialPlotViewExtender::EnumerateTagsInGroup(uint64 InGroupId,TFunctionRef<void (const FStreamingTag &)> InCallback) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917785)

<a id="sym-917834"></a>

## FWorldStreamingSpatialPlotViewExtender::GetStreamingContainerCount

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 95 · prototype

```
uint32 FWorldStreamingSpatialPlotViewExtender::GetStreamingContainerCount() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917786)

<a id="sym-917835"></a>

## FWorldStreamingSpatialPlotViewExtender::GetVisualizationMode

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 97 · prototype

```
EStreamingVisualizationMode FWorldStreamingSpatialPlotViewExtender::GetVisualizationMode() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917745)

<a id="sym-917836"></a>

## FWorldStreamingSpatialPlotViewExtender::SetVisualizationMode

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 98 · prototype

```
void FWorldStreamingSpatialPlotViewExtender::SetVisualizationMode(EStreamingVisualizationMode InMode)
```

[Разбор связанной реализации](symbols-0918.md#sym-917746)

<a id="sym-917837"></a>

## FWorldStreamingSpatialPlotViewExtender::GetPalette

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 100 · prototype

```
EStreamingPalette FWorldStreamingSpatialPlotViewExtender::GetPalette() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917747)

<a id="sym-917838"></a>

## FWorldStreamingSpatialPlotViewExtender::SetPalette

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 101 · prototype

```
void FWorldStreamingSpatialPlotViewExtender::SetPalette(EStreamingPalette InPalette)
```

[Разбор связанной реализации](symbols-0918.md#sym-917748)

<a id="sym-917839"></a>

## FWorldStreamingSpatialPlotViewExtender::IsFixedScaleEnabled

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 103 · prototype

```
bool FWorldStreamingSpatialPlotViewExtender::IsFixedScaleEnabled() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917749)

<a id="sym-917840"></a>

## FWorldStreamingSpatialPlotViewExtender::SetFixedScaleEnabled

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 104 · prototype

```
void FWorldStreamingSpatialPlotViewExtender::SetFixedScaleEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0918.md#sym-917750)

<a id="sym-917841"></a>

## FWorldStreamingSpatialPlotViewExtender::GetFixedScaleMax

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 105 · prototype

```
int32 FWorldStreamingSpatialPlotViewExtender::GetFixedScaleMax() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917751)

<a id="sym-917842"></a>

## FWorldStreamingSpatialPlotViewExtender::SetFixedScaleMax

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 106 · prototype

```
void FWorldStreamingSpatialPlotViewExtender::SetFixedScaleMax(int32 InMaxMiB)
```

[Разбор связанной реализации](symbols-0918.md#sym-917752)

<a id="sym-917843"></a>

## FWorldStreamingSpatialPlotViewExtender::GetAutoScaleMax

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 107 · prototype

```
int32 FWorldStreamingSpatialPlotViewExtender::GetAutoScaleMax(EStreamingVisualizationMode InMode) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917753)

<a id="sym-917844"></a>

## FWorldStreamingSpatialPlotViewExtender::HasMemorySource

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 110 · prototype

```
bool FWorldStreamingSpatialPlotViewExtender::HasMemorySource() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917754)

Комментарий исходника

```
Diagnostic passthroughs for estimation status.
```

<a id="sym-917845"></a>

## FWorldStreamingSpatialPlotViewExtender::IsMemorySourceReady

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 111 · prototype

```
bool FWorldStreamingSpatialPlotViewExtender::IsMemorySourceReady() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917755)

<a id="sym-917846"></a>

## FWorldStreamingSpatialPlotViewExtender::HasDependencyData

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 112 · prototype

```
bool FWorldStreamingSpatialPlotViewExtender::HasDependencyData() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917756)

<a id="sym-917847"></a>

## FWorldStreamingSpatialPlotViewExtender::HasPriorityData

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 113 · prototype

```
bool FWorldStreamingSpatialPlotViewExtender::HasPriorityData() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917757)

<a id="sym-917848"></a>

## FWorldStreamingSpatialPlotViewExtender::FindWorldAtTime

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 116 · prototype

```
uint64 FWorldStreamingSpatialPlotViewExtender::FindWorldAtTime(double InTime) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917787)

<a id="sym-917849"></a>

## FWorldStreamingSpatialPlotViewExtender::PassesTagFilter

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 117 · prototype

```
bool FWorldStreamingSpatialPlotViewExtender::PassesTagFilter(const TArray<uint64> & InContainerTags,const TArray<uint64> & InKnownGroups) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917789)

<a id="sym-917850"></a>

## FWorldStreamingSpatialPlotViewExtender::RefreshVisibilityCacheIfNeeded

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 134 · prototype

```
void FWorldStreamingSpatialPlotViewExtender::RefreshVisibilityCacheIfNeeded()
```

[Разбор связанной реализации](symbols-0918.md#sym-917793)

<a id="sym-917851"></a>

## FWorldStreamingSpatialPlotViewExtender::ResolveContainerVisibility

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 135 · prototype

```
bool FWorldStreamingSpatialPlotViewExtender::ResolveContainerVisibility(uint64 InContainerId) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917764)

<a id="sym-917852"></a>

## FWorldStreamingSpatialPlotViewExtender::ResolveTagVisibility

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingSpatialPlotViewExtender.h, строка 136 · prototype

```
bool FWorldStreamingSpatialPlotViewExtender::ResolveTagVisibility(uint64 InTagId) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917771)

<a id="sym-917853"></a>

## FWorldStreamingTimingViewExtender::OnBeginSession

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingTimingViewExtender.cpp, строка 9 · function

```
void FWorldStreamingTimingViewExtender::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 9–17

```
11 Если (!IsSessionSupported(InSession))
13   Завершает вызов без значения
16 Вызывает WorldStreamingTrack.Reset()
```

<a id="sym-917854"></a>

## FWorldStreamingTimingViewExtender::OnEndSession

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingTimingViewExtender.cpp, строка 19 · function

```
void FWorldStreamingTimingViewExtender::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 19–28

```
21 Если (!IsSessionSupported(InSession))
23   Завершает вызов без значения
26 Записывает в AnalysisSession значение nullptr
27 Вызывает WorldStreamingTrack.Reset()
```

<a id="sym-917855"></a>

## FWorldStreamingTimingViewExtender::Tick

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingTimingViewExtender.cpp, строка 30 · function

```
void FWorldStreamingTimingViewExtender::Tick(const UE::Insights::Timing::FTimingViewExtenderTickParams & InParams)
```

AST · строки 30–46

```
32 Если (!IsSessionSupported(InParams.Session))
34   Завершает вызов без значения
37 Записывает в AnalysisSession значение InParams.AnalysisSession
39 Если (AnalysisSession && !WorldStreamingTrack)
41   Записывает в WorldStreamingTrack значение MakeShared<FWorldStreamingTrack>(*this)
42   Вызывает WorldStreamingTrack->SetOrder(FTimingTrackOrder::First)
43   Вызывает WorldStreamingTrack->SetVisibilityFlag(true)
44   Вызывает InParams.Session.AddScrollableTrack(WorldStreamingTrack)
```

<a id="sym-917856"></a>

## FWorldStreamingTimingViewExtender::GetAnalysisSession

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingTimingViewExtender.cpp, строка 48 · function

```
const TraceServices::IAnalysisSession * FWorldStreamingTimingViewExtender::GetAnalysisSession() const
```

AST · строки 48–51

```
50 Возвращает AnalysisSession
```

<a id="sym-917857"></a>

## FWorldStreamingTimingViewExtender::IsSessionSupported

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingTimingViewExtender.cpp, строка 53 · function

```
bool FWorldStreamingTimingViewExtender::IsSessionSupported(UE::Insights::Timing::ITimingViewSession & InSession) const
```

AST · строки 53–56

```
55 Возвращает InSession.GetName() == UE::Insights::SpatialProfiler::SpatialProfilerTabId
```

<a id="sym-917858"></a>

## FWorldStreamingTimingViewExtender::OnBeginSession

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingTimingViewExtender.h, строка 12 · prototype

```
void FWorldStreamingTimingViewExtender::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0918.md#sym-917853)

<a id="sym-917859"></a>

## FWorldStreamingTimingViewExtender::OnEndSession

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingTimingViewExtender.h, строка 13 · prototype

```
void FWorldStreamingTimingViewExtender::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0918.md#sym-917854)

<a id="sym-917860"></a>

## FWorldStreamingTimingViewExtender::Tick

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingTimingViewExtender.h, строка 14 · prototype

```
void FWorldStreamingTimingViewExtender::Tick(const UE::Insights::Timing::FTimingViewExtenderTickParams & InParams)
```

[Разбор связанной реализации](symbols-0918.md#sym-917855)

<a id="sym-917861"></a>

## FWorldStreamingTimingViewExtender::GetAnalysisSession

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingTimingViewExtender.h, строка 16 · prototype

```
const TraceServices::IAnalysisSession * FWorldStreamingTimingViewExtender::GetAnalysisSession() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917856)

<a id="sym-917862"></a>

## FWorldStreamingTimingViewExtender::IsSessionSupported

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingTimingViewExtender.h, строка 19 · prototype

```
bool FWorldStreamingTimingViewExtender::IsSessionSupported(UE::Insights::Timing::ITimingViewSession & InSession) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917857)

<a id="sym-917863"></a>

## GetNetModeLabel

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingTrack.cpp, строка 9 · function

```
const TCHAR * GetNetModeLabel(EStreamingWorldNetMode InNetMode)
```

AST · строки 9–24

```
11 Выбор ветви — switch (InNetMode)
13   Ветка EStreamingWorldNetMode::Standalone
14     Возвращает TEXT("Standalone")
15   Ветка EStreamingWorldNetMode::DedicatedServer
16     Возвращает TEXT("Dedicated Server")
17   Ветка EStreamingWorldNetMode::ListenServer
18     Возвращает TEXT("Listen Server")
19   Ветка EStreamingWorldNetMode::Client
20     Возвращает TEXT("Client")
21   Ветка default
22     Возвращает TEXT("Unknown")
```

<a id="sym-917864"></a>

## FWorldStreamingTrack::FWorldStreamingTrack

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingTrack.cpp, строка 26 · function

```
FWorldStreamingTrack::FWorldStreamingTrack(FWorldStreamingTimingViewExtender & InExtender)
```

AST · строки 26–30

```
27 Инициализирует — : FTimingEventsTrack("Streaming World") , Extender(InExtender)
29 Пустое тело функции.
```

<a id="sym-917865"></a>

## FWorldStreamingTrack::BuildDrawState

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingTrack.cpp, строка 32 · function

```
void FWorldStreamingTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 32–120

```
34 Объявляет — const TraceServices::IAnalysisSession* Session = Extender.GetAnalysisSession();
35 Если (!Session)
37   Завершает вызов без значения
40 Если (const IWorldStreamingInsightsProvider* WorldStreamingProvider = ReadWorldStreamingInsightsProvider(*Session))
42   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*Session);
45   Объявляет — TArray<FStreamingWorldInfo> SortedWorlds;
46   Вызывает WorldStreamingProvider->EnumerateStreamingWorlds([&SortedWorlds](const FStreamingWorldInfo& World) { SortedWorlds.Add(World); })
50   Вызывает SortedWorlds.Sort([](const FStreamingWorldInfo& A, const FStreamingWorldInfo& B) { return A.StartTime < B.StartTime; })
55   Объявляет — TArray<double> DepthEndTimes;
57   Перебор — for (const FStreamingWorldInfo& StreamingWorld : SortedWorlds)
60     Объявляет — TMap<uint64, TArray<FStreamingSourceInfo>> SourcesById;
61     Объявляет — TArray<uint64> UniqueSourceIds;
62     Вызывает WorldStreamingProvider->EnumerateStreamingSources(StreamingWorld.WorldId, [&SourcesById, &UniqueSourceIds](const FStreamingSourceInfo& Source) { if (Source.StartTime != DBL_MAX) { if (!SourcesById.Contains(Source.SourceId)) { UniqueSourceIds.Add(Source.SourceId); } SourcesById.FindOrAdd(Source.SourceId).Add(Source); } })
73     Объявляет — const int32 BlockHeight = 1 + UniqueSourceIds.Num();
76     Объявляет — int32 BaseDepth = 0;
77     Цикл с условием — while (BaseDepth + BlockHeight <= DepthEndTimes.Num())
79       Объявляет — bool bBlockFits = true;
80       Цикл — for (int32 DepthIndex = BaseDepth; DepthIndex < BaseDepth + BlockHeight; DepthIndex++)
82         Если (DepthEndTimes[DepthIndex] > StreamingWorld.StartTime)
84           Записывает в bBlockFits значение false
85           Записывает в BaseDepth значение DepthIndex + 1
86           Выходит из ближайшего цикла или switch — break;
89       Если (bBlockFits)
91         Выходит из ближайшего цикла или switch — break;
95     Объявляет — const FString WorldLabel = FString::Printf(TEXT("%s (%s)"), StreamingWorld.MapName, GetNetModeLabel(StreamingWorld.NetMode));
96     Вызывает Builder.AddEvent(StreamingWorld.StartTime, StreamingWorld.EndTime, BaseDepth, *WorldLabel)
98     Объявляет — int32 SourceDepth = BaseDepth + 1;
99     Перебор — for (uint64 SourceId : UniqueSourceIds)
101       Объявляет — const TArray<FStreamingSourceInfo>& Activations = SourcesById[SourceId];
102       Перебор — for (const FStreamingSourceInfo& Activation : Activations)
104         Объявляет — double SourceEndTime = FMath::Min(Activation.EndTime, StreamingWorld.EndTime);
105         Вызывает Builder.AddEvent(Activation.StartTime, SourceEndTime, SourceDepth, Activation.Name)
107       Операция — SourceDepth++
110     Цикл с условием — while (DepthEndTimes.Num() < BaseDepth + BlockHeight)
112       Вызывает DepthEndTimes.Add(0.0)
114     Цикл — for (int32 DepthIndex = BaseDepth; DepthIndex < BaseDepth + BlockHeight; DepthIndex++)
116       Записывает в DepthEndTimes[DepthIndex] значение StreamingWorld.EndTime
```

<a id="sym-917866"></a>

## FWorldStreamingTrack::BuildDrawState::__anonff9b8fba0102

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingTrack.cpp, строка 47 · function

```
FWorldStreamingTrack::BuildDrawState::__anonff9b8fba0102(const FStreamingWorldInfo& World)
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [&SortedWorlds]
48 Вызывает SortedWorlds.Add(World)
```

<a id="sym-917867"></a>

## FWorldStreamingTrack::BuildDrawState::__anonff9b8fba0202

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingTrack.cpp, строка 51 · function

```
FWorldStreamingTrack::BuildDrawState::__anonff9b8fba0202(const FStreamingWorldInfo& A, const FStreamingWorldInfo& B)
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — []
52 Возвращает A.StartTime < B.StartTime
```

<a id="sym-917868"></a>

## FWorldStreamingTrack::BuildDrawState::__anonff9b8fba0302

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingTrack.cpp, строка 63 · function

```
FWorldStreamingTrack::BuildDrawState::__anonff9b8fba0302(const FStreamingSourceInfo& Source)
```

Лямбда AST · строки 63–72

```
62 Захват лямбды — [&SourcesById, &UniqueSourceIds]
64 Если (Source.StartTime != DBL_MAX)
66   Если (!SourcesById.Contains(Source.SourceId))
68     Вызывает UniqueSourceIds.Add(Source.SourceId)
70   Вызывает SourcesById.FindOrAdd(Source.SourceId).Add(Source)
```

<a id="sym-917869"></a>

## FWorldStreamingTrack::FWorldStreamingTrack

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingTrack.h, строка 12 · prototype

```
FWorldStreamingTrack::FWorldStreamingTrack(FWorldStreamingTimingViewExtender & InExtender)
```

[Разбор связанной реализации](symbols-0918.md#sym-917864)

<a id="sym-917870"></a>

## FWorldStreamingTrack::~FWorldStreamingTrack

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingTrack.h, строка 13 · prototype

```
FWorldStreamingTrack::~FWorldStreamingTrack()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-917871"></a>

## FWorldStreamingTrack::BuildDrawState

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/ViewModels/WorldStreamingTrack.h, строка 15 · prototype

```
void FWorldStreamingTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0918.md#sym-917865)

<a id="sym-917872"></a>

## GetVisualizationModeDisplayText

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 25 · function

```
FText GetVisualizationModeDisplayText(EStreamingVisualizationMode Mode)
```

AST · строки 25–36

```
27 Выбор ветви — switch (Mode)
29   Ветка EStreamingVisualizationMode::State
29     Возвращает LOCTEXT("ModeState", "State")
30   Ветка EStreamingVisualizationMode::Priority
30     Возвращает LOCTEXT("ModePriority", "Priority")
31   Ветка EStreamingVisualizationMode::MemoryTotal
31     Возвращает LOCTEXT("ModeMemoryTotal", "Memory (Total)")
32   Ветка EStreamingVisualizationMode::MemoryUnique
32     Возвращает LOCTEXT("ModeMemoryUnique", "Memory (Unique)")
33   Ветка EStreamingVisualizationMode::MemoryShared
33     Возвращает LOCTEXT("ModeMemoryShared", "Memory (Shared)")
35 Возвращает FText::GetEmpty()
```

<a id="sym-917873"></a>

## SWorldStreamingFilterPanel::Construct

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 38 · function

```
void SWorldStreamingFilterPanel::Construct(const FArguments & InArgs)
```

AST · строки 38–446

```
40 Записывает в Extender значение InArgs._Extender
42 Вызывает VisualizationModeOptions.Add(MakeShared<EStreamingVisualizationMode>(EStreamingVisualizationMode::State))
43 Вызывает VisualizationModeOptions.Add(MakeShared<EStreamingVisualizationMode>(EStreamingVisualizationMode::Priority))
44 Вызывает VisualizationModeOptions.Add(MakeShared<EStreamingVisualizationMode>(EStreamingVisualizationMode::MemoryTotal))
45 Вызывает VisualizationModeOptions.Add(MakeShared<EStreamingVisualizationMode>(EStreamingVisualizationMode::MemoryUnique))
46 Вызывает VisualizationModeOptions.Add(MakeShared<EStreamingVisualizationMode>(EStreamingVisualizationMode::MemoryShared))
48 Записывает в ContainerTreeView значение SNew(STreeView<TSharedPtr<FContainerTreeItem>>) .SelectionMode(ESelectionMode::None) .TreeItemsSource(&ContainerTreeRoots) .OnGenerateRow(this, &SWorldStreamingFilterPanel::ContainerTree_OnGenerateRow) .OnGetChildren(this, &SWorldStreamingFilterPanel::ContainerTree_OnGetChildren)
54 Записывает в TagTreeView значение SNew(STreeView<TSharedPtr<FTagTreeItem>>) .SelectionMode(ESelectionMode::None) .TreeItemsSource(&TagTreeRoots) .OnGenerateRow(this, &SWorldStreamingFilterPanel::TagTree_OnGenerateRow) .OnGetChildren(this, &SWorldStreamingFilterPanel::TagTree_OnGetChildren)
60 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("Visualization", "Visualization")) .Font(FAppStyle::GetFontStyle("NormalFontBold")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SComboBox<TSharedPtr<EStreamingVisualizationMode>>) .OptionsSource(&VisualizationModeOptions) .OnGenerateWidget(this, &SWorldStreamingFilterPanel::GenerateVisualizationModeWidget) .OnSelectionChanged(this, &SWorldStreamingFilterPanel::OnVisualizationModeSelected) .Content() [ SNew(STextBlock) .Text(this, &SWorldStreamingFilterPanel::GetVisualizationModeLabel) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 2.0f) [ SNew(SHorizontalBox) .IsEnabled_Lambda([this]() { return UsesColorGradient(Extender->GetVisualizationMode()); }) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("Palette", "Palette")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SSegmentedControl<EStreamingPalette>) .OnValueChanged_Lambda([this](EStreamingPalette InValue) { Extender->SetPalette(InValue); }) .Value_Lambda([this]() { return Extender->GetPalette(); }) + SSegmentedControl<EStreamingPalette>::Slot(EStreamingPalette::Viridis) .Text(LOCTEXT("PaletteViridis", "Viridis")) .ToolTip(LOCTEXT("PaletteViridisToolTip", "Perceptually uniform purple-teal-yellow colormap. Colorblind-friendly.")) + SSegmentedControl<EStreamingPalette>::Slot(EStreamingPalette::Inferno) .Text(LOCTEXT("PaletteInferno", "Inferno")) .ToolTip(LOCTEXT("PaletteInfernoToolTip", "Black-red-orange-yellow colormap. High contrast for outlier detection.")) + SSegmentedControl<EStreamingPalette>::Slot(EStreamingPalette::Grayscale) .Text(LOCTEXT("PaletteGrayscale", "Grayscale")) .ToolTip(LOCTEXT("PaletteGrayscaleToolTip", "Luminance-only ramp. Maximum accessibility.")) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(16.0f, 2.0f, 4.0f, 2.0f) [ SNew(SHorizontalBox) .Visibility_Lambda([this]() { return IsMemoryVisualizationMode(Extender->GetVisualizationMode()) ? EVisibility::Visible : EVisibility::Collapsed; }) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked_Lambda([this]() { return Extender->IsFixedScaleEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { const bool bEnabled = (State == ECheckBoxState::Checked); Extender->SetFixedScaleEnabled(bEnabled); if (bEnabled && Extender->GetFixedScaleMax() == 0) { Extender->SetFixedScaleMax(FMath::Max(1, Extender->GetAutoScaleMax(Extender->GetVisualizationMode()))); } }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("FixedScale", "Fixed Scale:")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SNumericEntryBox<int32>) .IsEnabled_Lambda([this]() { return Extender->IsFixedScaleEnabled(); }) .Value_Lambda([this]() -> TOptional<int32> { const int32 Max = Extender->GetFixedScaleMax(); return Max > 0 ? Max : TOptional<int32>(); }) .OnValueCommitted_Lambda([this](int32 InValue, ETextCommit::Type) { Extender->SetFixedScaleMax(FMath::Max(1, InValue)); }) .MinValue(1) .AllowSpin(false) .MinDesiredValueWidth(40.0f) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("FixedScaleUnit", "MiB")) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 2.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Visibility(this, &SWorldStreamingFilterPanel::GetMemoryWarningVisibility) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(UE::Insights::FInsightsCoreStyle::GetBrush("TreeViewBanner.WarningIcon")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("MemoryDataWarning", "Allocation data or dependency data not available. Recapture with -trace=WorldStreaming,WorldStreamingDependencies,memalloc,metadata,assetmetadata")) .AutoWrapText(true) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(16.0f, 2.0f, 4.0f, 2.0f) [ SNew(STextBlock) .Visibility(this, &SWorldStreamingFilterPanel::GetMemoryComputingVisibility) .Text(LOCTEXT("ComputingMemory", "Computing memory estimates...")) .ColorAndOpacity(FLinearColor(0.5f, 0.5f, 0.5f)) ] + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 2.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Visibility(this, &SWorldStreamingFilterPanel::GetPriorityWarningVisibility) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(UE::Insights::FInsightsCoreStyle::GetBrush("TreeViewBanner.WarningIcon")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("PriorityDataWarning", "Priority data not available. Recapture with -trace=WorldStreaming,WorldStreamingPriority")) .AutoWrapText(true) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f, 0.0f, 2.0f) [ SNew(SSeparator) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SSplitter) .Orientation(Orient_Vertical) + SSplitter::Slot() .Value(0.6f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 2.0f) [ SNew(STextBlock) .Text(LOCTEXT("ContainerHierarchy", "Container Hierarchy")) .Font(FAppStyle::GetFontStyle("NormalFontBold")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SSearchBox) .HintText(LOCTEXT("ContainerSearchHint", "Filter containers...")) .OnTextChanged_Lambda([this](const FText& InText) { const bool bWasFiltering = !ContainerFilterText.IsEmpty(); ContainerFilterText = InText.ToString(); const bool bIsFiltering = !ContainerFilterText.IsEmpty(); if (!bWasFiltering && bIsFiltering) { PreFilterExpandedIds.Reset(); TArray<TSharedPtr<FContainerTreeItem>> Stack(ContainerTreeRoots); while (Stack.Num() > 0) { TSharedPtr<FContainerTreeItem> Item = Stack.Pop(); if (ContainerTreeView->IsItemExpanded(Item)) { PreFilterExpandedIds.Add(Item->ContainerId); } Stack.Append(Item->Children); } bHasPreFilterExpansion = true; } RebuildContainerTree(); }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text_Lambda([this]() { if (ContainerFilterText.IsEmpty()) { return FText::GetEmpty(); } return FText::Format(LOCTEXT("SearchMatchCount", "{0} / {1}"), FText::AsNumber(SearchMatchCount), FText::AsNumber(SearchTotalCount)); }) .ColorAndOpacity(FSlateColor(FLinearColor(0.5f, 0.5f, 0.5f))) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 2.0f, 0.0f) [ SNew(SButton) .Text(LOCTEXT("ShowAll", "Show All")) .OnClicked_Raw(this, &SWorldStreamingFilterPanel::OnShowAllContainers) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 2.0f, 0.0f) [ SNew(SButton) .Text(LOCTEXT("HideAll", "Hide All")) .OnClicked_Raw(this, &SWorldStreamingFilterPanel::OnHideAllContainers) ] + SHorizontalBox::Slot() .FillWidth(1.0f) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 2.0f, 0.0f) [ SNew(SButton) .Text(LOCTEXT("Expand", "Expand")) .OnClicked_Raw(this, &SWorldStreamingFilterPanel::OnExpandAllContainers) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("Collapse", "Collapse")) .OnClicked_Raw(this, &SWorldStreamingFilterPanel::OnCollapseAllContainers) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ ContainerTreeView.ToSharedRef() ] ] + SSplitter::Slot() .Value(0.4f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 2.0f) [ SNew(STextBlock) .Text(LOCTEXT("Tags", "Tags")) .Font(FAppStyle::GetFontStyle("NormalFontBold")) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ TagTreeView.ToSharedRef() ] ] ] ]
```

<a id="sym-917874"></a>

## SWorldStreamingFilterPanel::Construct::__anon4ce39ca60102

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 101 · function

```
SWorldStreamingFilterPanel::Construct::__anon4ce39ca60102()
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — [this]
102 Возвращает UsesColorGradient(Extender->GetVisualizationMode())
```

<a id="sym-917875"></a>

## SWorldStreamingFilterPanel::Construct::__anon4ce39ca60202

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 120 · function

```
SWorldStreamingFilterPanel::Construct::__anon4ce39ca60202(EStreamingPalette InValue)
```

Лямбда AST · строки 120–122

```
119 Захват лямбды — [this]
121 Вызывает Extender->SetPalette(InValue)
```

<a id="sym-917876"></a>

## SWorldStreamingFilterPanel::Construct::__anon4ce39ca60302

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 124 · function

```
SWorldStreamingFilterPanel::Construct::__anon4ce39ca60302()
```

Лямбда AST · строки 124–126

```
123 Захват лямбды — [this]
125 Возвращает Extender->GetPalette()
```

<a id="sym-917877"></a>

## SWorldStreamingFilterPanel::Construct::__anon4ce39ca60402

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 148 · function

```
SWorldStreamingFilterPanel::Construct::__anon4ce39ca60402()
```

Лямбда AST · строки 148–152

```
147 Захват лямбды — [this]
149 Возвращает IsMemoryVisualizationMode(Extender->GetVisualizationMode()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-917878"></a>

## SWorldStreamingFilterPanel::Construct::__anon4ce39ca60502

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 160 · function

```
SWorldStreamingFilterPanel::Construct::__anon4ce39ca60502()
```

Лямбда AST · строки 160–162

```
159 Захват лямбды — [this]
161 Возвращает Extender->IsFixedScaleEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-917879"></a>

## SWorldStreamingFilterPanel::Construct::__anon4ce39ca60602

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 164 · function

```
SWorldStreamingFilterPanel::Construct::__anon4ce39ca60602(ECheckBoxState State)
```

Лямбда AST · строки 164–171

```
163 Захват лямбды — [this]
165 Объявляет — const bool bEnabled = (State == ECheckBoxState::Checked);
166 Вызывает Extender->SetFixedScaleEnabled(bEnabled)
167 Если (bEnabled && Extender->GetFixedScaleMax() == 0)
169   Вызывает Extender->SetFixedScaleMax(FMath::Max(1, Extender->GetAutoScaleMax(Extender->GetVisualizationMode())))
```

<a id="sym-917880"></a>

## SWorldStreamingFilterPanel::Construct::__anon4ce39ca60702

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 190 · function

```
SWorldStreamingFilterPanel::Construct::__anon4ce39ca60702()
```

Лямбда AST · строки 190–192

```
189 Захват лямбды — [this]
191 Возвращает Extender->IsFixedScaleEnabled()
```

<a id="sym-917881"></a>

## SWorldStreamingFilterPanel::Construct::__anon4ce39ca60802

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 194 · function

```
TOptional<int32> SWorldStreamingFilterPanel::Construct::__anon4ce39ca60802()
```

Лямбда AST · строки 194–197

```
193 Захват лямбды — [this]
195 Объявляет — const int32 Max = Extender->GetFixedScaleMax();
196 Возвращает Max > 0 ? Max : TOptional<int32>()
```

<a id="sym-917882"></a>

## SWorldStreamingFilterPanel::Construct::__anon4ce39ca60902

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 199 · function

```
SWorldStreamingFilterPanel::Construct::__anon4ce39ca60902(int32 InValue, ETextCommit::Type)
```

Лямбда AST · строки 199–201

```
198 Захват лямбды — [this]
200 Вызывает Extender->SetFixedScaleMax(FMath::Max(1, InValue))
```

<a id="sym-917883"></a>

## SWorldStreamingFilterPanel::Construct::__anon4ce39ca60a02

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 328 · function

```
SWorldStreamingFilterPanel::Construct::__anon4ce39ca60a02(const FText& InText)
```

Лямбда AST · строки 328–350

```
327 Захват лямбды — [this]
329 Объявляет — const bool bWasFiltering = !ContainerFilterText.IsEmpty();
330 Записывает в ContainerFilterText значение InText.ToString()
331 Объявляет — const bool bIsFiltering = !ContainerFilterText.IsEmpty();
333 Если (!bWasFiltering && bIsFiltering)
335   Вызывает PreFilterExpandedIds.Reset()
336   Объявляет — TArray<TSharedPtr<FContainerTreeItem>> Stack(ContainerTreeRoots);
337   Цикл с условием — while (Stack.Num() > 0)
339     Объявляет — TSharedPtr<FContainerTreeItem> Item = Stack.Pop();
340     Если (ContainerTreeView->IsItemExpanded(Item))
342       Вызывает PreFilterExpandedIds.Add(Item->ContainerId)
344     Вызывает Stack.Append(Item->Children)
346   Записывает в bHasPreFilterExpansion значение true
349 Вызывает RebuildContainerTree()
```

<a id="sym-917884"></a>

## SWorldStreamingFilterPanel::Construct::__anon4ce39ca60b02

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 360 · function

```
SWorldStreamingFilterPanel::Construct::__anon4ce39ca60b02()
```

Лямбда AST · строки 360–367

```
359 Захват лямбды — [this]
361 Если (ContainerFilterText.IsEmpty())
363   Возвращает FText::GetEmpty()
365 Возвращает FText::Format(LOCTEXT("SearchMatchCount", "{0} / {1}"), FText::AsNumber(SearchMatchCount), FText::AsNumber(SearchTotalCount))
```

<a id="sym-917885"></a>

## SWorldStreamingFilterPanel::Tick

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 450 · function

```
void SWorldStreamingFilterPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 450–499

```
452 Объявляет — uint64 WorldId = Extender->GetWorldId();
453 Объявляет — bool bWorldChanged = (WorldId != CachedWorldId);
454 Если (bWorldChanged)
456   Записывает в CachedWorldId значение WorldId
458   Записывает в CachedContainerCount значение 0
459   Записывает в CachedTagGroupCount значение 0
460   Записывает в CachedTagCount значение 0
461   Записывает в bTagTreeNeedsDefaultExpansion значение true
463   Записывает в bHasPreFilterExpansion значение false
464   Вызывает PreFilterExpandedIds.Reset()
468 Объявляет — uint32 ProviderChangeSerial = Extender->GetProviderChangeSerial();
469 Если (ProviderChangeSerial == CachedProviderChangeSerial && !bWorldChanged)
471   Завершает вызов без значения
473 Записывает в CachedProviderChangeSerial значение ProviderChangeSerial
475 Объявляет — uint32 ContainerCount = Extender->GetStreamingContainerCount();
476 Если (ContainerCount != CachedContainerCount)
478   Записывает в CachedContainerCount значение ContainerCount
479   Вызывает RebuildContainerTree()
482 Объявляет — uint32 TagGroupCount = 0;
483 Объявляет — uint32 TagCount = 0;
484 Вызывает Extender->EnumerateTagGroups([this, &TagGroupCount, &TagCount](const FStreamingTagGroup& TagGroup) { TagGroupCount++; Extender->EnumerateTagsInGroup(TagGroup.GroupId, [&TagCount](const FStreamingTag&) { TagCount++; }); })
493 Если (TagGroupCount != CachedTagGroupCount || TagCount != CachedTagCount)
495   Записывает в CachedTagGroupCount значение TagGroupCount
496   Записывает в CachedTagCount значение TagCount
497   Вызывает RebuildTagTree()
```

<a id="sym-917886"></a>

## SWorldStreamingFilterPanel::Tick::__anon4ce39ca60c02

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 485 · function

```
SWorldStreamingFilterPanel::Tick::__anon4ce39ca60c02(const FStreamingTagGroup& TagGroup)
```

Лямбда AST · строки 485–491

```
484 Захват лямбды — [this, &TagGroupCount, &TagCount]
486 Операция — TagGroupCount++
487 Вызывает Extender->EnumerateTagsInGroup(TagGroup.GroupId, [&TagCount](const FStreamingTag&) { TagCount++; })
```

<a id="sym-917887"></a>

## SWorldStreamingFilterPanel::Tick::__anon4ce39ca60c02::__anon4ce39ca60d02

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 488 · function

```
SWorldStreamingFilterPanel::Tick::__anon4ce39ca60c02::__anon4ce39ca60d02(const FStreamingTag&)
```

Лямбда AST · строки 488–490

```
487 Захват лямбды — [&TagCount]
489 Операция — TagCount++
```

<a id="sym-917888"></a>

## BuildContainerTreeItem

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 505 · function

```
TSharedPtr<FContainerTreeItem> BuildContainerTreeItem(FWorldStreamingSpatialPlotViewExtender * InExtender,const FStreamingContainerInfo & InContainerInfo,const FString & InFilterText,int32 & InOutTotalNonVirtualCount)
```

AST · строки 505–553

```
507 Объявляет — TSharedPtr<FContainerTreeItem> Item = MakeShared<FContainerTreeItem>();
508 Записывает в Item->ContainerId значение InContainerInfo.ContainerId
509 Записывает в Item->Name значение InContainerInfo.Name
510 Записывает в Item->bIsVirtual значение !InContainerInfo.Bounds.IsSet()
513 Если (!Item->bIsVirtual)
515   Операция — InOutTotalNonVirtualCount++
518 Вызывает InExtender->EnumerateChildContainers(InContainerInfo.ContainerId, [InExtender, &Item, &InFilterText, &InOutTotalNonVirtualCount](const FStreamingContainerInfo& ChildInfo) { TSharedPtr<FContainerTreeItem> Child = BuildContainerTreeItem(InExtender, ChildInfo, InFilterText, InOutTotalNonVirtualCount); if (Child.IsValid()) { Item->Children.Add(Child); } })
527 Вызывает Item->Children.Sort([](const TSharedPtr<FContainerTreeItem>& A, const TSharedPtr<FContainerTreeItem>& B) { return FCString::Stricmp(*A->Name, *B->Name) < 0; })
532 Записывает в Item->RealDescendantCount значение 0
533 Перебор — for (const TSharedPtr<FContainerTreeItem>& Child : Item->Children)
535   Если (!Child->bIsVirtual)
537     Операция — Item->RealDescendantCount++
539   Обновляет Item->RealDescendantCount операцией += с Child->RealDescendantCount
543 Если (!InFilterText.IsEmpty())
545   Объявляет — bool bNameMatches = FCString::Stristr(*Item->Name, *InFilterText) != nullptr;
546   Если (!bNameMatches && Item->Children.Num() == 0)
548     Возвращает nullptr
552 Возвращает Item
```

<a id="sym-917889"></a>

## BuildContainerTreeItem::__anon4ce39ca60e02

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 519 · function

```
BuildContainerTreeItem::__anon4ce39ca60e02(const FStreamingContainerInfo& ChildInfo)
```

Лямбда AST · строки 519–525

```
518 Захват лямбды — [InExtender, &Item, &InFilterText, &InOutTotalNonVirtualCount]
520 Объявляет — TSharedPtr<FContainerTreeItem> Child = BuildContainerTreeItem(InExtender, ChildInfo, InFilterText, InOutTotalNonVirtualCount);
521 Если (Child.IsValid())
523   Вызывает Item->Children.Add(Child)
```

<a id="sym-917890"></a>

## BuildContainerTreeItem::__anon4ce39ca60f02

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 528 · function

```
BuildContainerTreeItem::__anon4ce39ca60f02(const TSharedPtr<FContainerTreeItem>& A, const TSharedPtr<FContainerTreeItem>& B)
```

Лямбда AST · строки 528–530

```
527 Захват лямбды — []
529 Возвращает FCString::Stricmp(*A->Name, *B->Name) < 0
```

<a id="sym-917891"></a>

## CountNameMatches

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 556 · function

```
int32 CountNameMatches(const TArray<TSharedPtr<FContainerTreeItem>> & InRoots,const FString & InFilterText)
```

AST · строки 556–575

```
558 Если (InFilterText.IsEmpty())
560   Возвращает 0
563 Объявляет — int32 Count = 0;
564 Объявляет — TArray<TSharedPtr<FContainerTreeItem>> Stack(InRoots);
565 Цикл с условием — while (Stack.Num() > 0)
567   Объявляет — TSharedPtr<FContainerTreeItem> Item = Stack.Pop();
568   Если (!Item->bIsVirtual && FCString::Stristr(*Item->Name, *InFilterText) != nullptr)
570     Операция — Count++
572   Вызывает Stack.Append(Item->Children)
574 Возвращает Count
```

<a id="sym-917892"></a>

## SWorldStreamingFilterPanel::RebuildContainerTree

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 577 · function

```
void SWorldStreamingFilterPanel::RebuildContainerTree()
```

AST · строки 577–650

```
579 Объявляет — const bool bIsFiltering = !ContainerFilterText.IsEmpty();
583 Объявляет — TSet<uint64> ExpandedIds;
584 Если (!bIsFiltering && !bHasPreFilterExpansion)
586   Объявляет — TArray<TSharedPtr<FContainerTreeItem>> Stack(ContainerTreeRoots);
587   Цикл с условием — while (Stack.Num() > 0)
589     Объявляет — TSharedPtr<FContainerTreeItem> Item = Stack.Pop();
590     Если (ContainerTreeView->IsItemExpanded(Item))
592       Вызывает ExpandedIds.Add(Item->ContainerId)
594     Вызывает Stack.Append(Item->Children)
598 Вызывает ContainerTreeRoots.Empty()
600 Объявляет — int32 TotalNonVirtualCount = 0;
601 Объявляет — const uint64 WorldId = Extender->GetWorldId();
602 Вызывает Extender->EnumerateRootContainers([this, &TotalNonVirtualCount, WorldId](const FStreamingContainerInfo& ContainerInfo) { // The persistent-level container has ContainerId == WorldId. It's reachable via the spatial-plot context menu; no value listing it here (no children, not filterable). if (ContainerInfo.ContainerId == WorldId) { return; } TSharedPtr<FContainerTreeItem> Root = BuildContainerTreeItem(Extender, ContainerInfo, ContainerFilterText, TotalNonVirtualCount); if (Root.IsValid()) { ContainerTreeRoots.Add(Root); } })
617 Вызывает ContainerTreeRoots.Sort([](const TSharedPtr<FContainerTreeItem>& A, const TSharedPtr<FContainerTreeItem>& B) { return FCString::Stricmp(*A->Name, *B->Name) < 0; })
622 Записывает в SearchTotalCount значение TotalNonVirtualCount
623 Записывает в SearchMatchCount значение CountNameMatches(ContainerTreeRoots, ContainerFilterText)
625 Объявляет — TArray<TSharedPtr<FContainerTreeItem>> Stack(ContainerTreeRoots);
626 Цикл с условием — while (Stack.Num() > 0)
628   Объявляет — TSharedPtr<FContainerTreeItem> Item = Stack.Pop();
629   Если (bIsFiltering)
631     Вызывает ContainerTreeView->SetItemExpansion(Item, true)
633   Иначе
633     Если (bHasPreFilterExpansion)
635       Вызывает ContainerTreeView->SetItemExpansion(Item, PreFilterExpandedIds.Contains(Item->ContainerId))
637     Иначе
637       Если (ExpandedIds.Contains(Item->ContainerId))
639         Вызывает ContainerTreeView->SetItemExpansion(Item, true)
641   Вызывает Stack.Append(Item->Children)
644 Если (!bIsFiltering && bHasPreFilterExpansion)
646   Записывает в bHasPreFilterExpansion значение false
649 Вызывает ContainerTreeView->RequestTreeRefresh()
```

<a id="sym-917893"></a>

## SWorldStreamingFilterPanel::RebuildContainerTree::__anon4ce39ca61002

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 603 · function

```
SWorldStreamingFilterPanel::RebuildContainerTree::__anon4ce39ca61002(const FStreamingContainerInfo& ContainerInfo)
```

Лямбда AST · строки 603–615

```
602 Захват лямбды — [this, &TotalNonVirtualCount, WorldId]
605 Если (ContainerInfo.ContainerId == WorldId)
607   Завершает вызов без значения
610 Объявляет — TSharedPtr<FContainerTreeItem> Root = BuildContainerTreeItem(Extender, ContainerInfo, ContainerFilterText, TotalNonVirtualCount);
611 Если (Root.IsValid())
613   Вызывает ContainerTreeRoots.Add(Root)
```

<a id="sym-917894"></a>

## SWorldStreamingFilterPanel::RebuildContainerTree::__anon4ce39ca61102

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 618 · function

```
SWorldStreamingFilterPanel::RebuildContainerTree::__anon4ce39ca61102(const TSharedPtr<FContainerTreeItem>& A, const TSharedPtr<FContainerTreeItem>& B)
```

Лямбда AST · строки 618–620

```
617 Захват лямбды — []
619 Возвращает FCString::Stricmp(*A->Name, *B->Name) < 0
```

<a id="sym-917895"></a>

## SWorldStreamingFilterPanel::ContainerTree_OnGenerateRow

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 652 · function

```
TSharedRef<ITableRow> SWorldStreamingFilterPanel::ContainerTree_OnGenerateRow(TSharedPtr<FContainerTreeItem> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 652–701

```
654 Объявляет — const bool bIsVirtual = InItem->bIsVirtual;
655 Объявляет — const FSlateColor TextColor = bIsVirtual ? FSlateColor(FLinearColor(0.5f, 0.5f, 0.5f)) : FSlateColor::UseForeground();
656 Объявляет — const FSlateFontInfo Font = bIsVirtual ? FAppStyle::GetFontStyle("ItalicFont") : FAppStyle::GetFontStyle("NormalFont");
658 Возвращает SNew(STableRow<TSharedPtr<FContainerTreeItem>>, InOwnerTable) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked(this, &SWorldStreamingFilterPanel::ContainerTree_GetCheckState, InItem) .OnCheckStateChanged(this, &SWorldStreamingFilterPanel::ContainerTree_OnCheckStateChanged, InItem) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SNew(STextBlock) .Text(FText::FromString(InItem->Name)) .ToolTipText(FText::FromString(InItem->Name)) .Font(Font) .ColorAndOpacity(TextColor) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SNew(STextBlock) .Text_Lambda([Item = InItem]() { if (Item->bIsVirtual || Item->Children.Num() > 0) { return FText::Format(LOCTEXT("CountFormat", "({0})"), FText::AsNumber(Item->RealDescendantCount)); } return FText::GetEmpty(); }) .ColorAndOpacity(FSlateColor(FLinearColor(0.5f, 0.5f, 0.5f))) ] ]
```

<a id="sym-917896"></a>

## SWorldStreamingFilterPanel::ContainerTree_OnGenerateRow::__anon4ce39ca61202

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 691 · function

```
SWorldStreamingFilterPanel::ContainerTree_OnGenerateRow::__anon4ce39ca61202()
```

Лямбда AST · строки 691–697

```
690 Захват лямбды — [Item = InItem]
692 Если (Item->bIsVirtual || Item->Children.Num() > 0)
694   Возвращает FText::Format(LOCTEXT("CountFormat", "({0})"), FText::AsNumber(Item->RealDescendantCount))
696 Возвращает FText::GetEmpty()
```

<a id="sym-917897"></a>

## SWorldStreamingFilterPanel::ContainerTree_OnGetChildren

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 703 · function

```
void SWorldStreamingFilterPanel::ContainerTree_OnGetChildren(TSharedPtr<FContainerTreeItem> InItem,TArray<TSharedPtr<FContainerTreeItem>> & OutChildren)
```

Выполняет присваивание OutChildren из InItem->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 703–706

```
705 Записывает в OutChildren значение InItem->Children
```

<a id="sym-917898"></a>

## SWorldStreamingFilterPanel::ContainerTree_GetCheckState

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 708 · function

```
ECheckBoxState SWorldStreamingFilterPanel::ContainerTree_GetCheckState(TSharedPtr<FContainerTreeItem> InItem) const
```

AST · строки 708–758

```
710 Если (InItem->Children.Num() == 0)
712   Возвращает Extender->IsContainerVisible(InItem->ContainerId) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
715 Объявляет — int32 NumChecked = 0;
716 Объявляет — int32 NumUnchecked = 0;
718 Объявляет — TArray<TSharedPtr<FContainerTreeItem>> Stack;
719 Вызывает Stack.Append(InItem->Children)
720 Цикл с условием — while (Stack.Num() > 0)
722   Объявляет — TSharedPtr<FContainerTreeItem> Current = Stack.Pop();
723   Если (Current->Children.Num() == 0)
725     Если (Extender->IsContainerVisible(Current->ContainerId))
727       Операция — NumChecked++
729     Иначе
731       Операция — NumUnchecked++
734     Если (NumChecked > 0 && NumUnchecked > 0)
736       Возвращает ECheckBoxState::Undetermined
739   Иначе
741     Вызывает Stack.Append(Current->Children)
745 Если (NumChecked == 0 && NumUnchecked == 0)
747   Возвращает ECheckBoxState::Checked
749 Если (NumChecked == 0)
751   Возвращает ECheckBoxState::Unchecked
753 Если (NumUnchecked == 0)
755   Возвращает ECheckBoxState::Checked
757 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-917899"></a>

## SWorldStreamingFilterPanel::ContainerTree_OnCheckStateChanged

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 760 · function

```
void SWorldStreamingFilterPanel::ContainerTree_OnCheckStateChanged(ECheckBoxState InNewState,TSharedPtr<FContainerTreeItem> InItem)
```

AST · строки 760–770

```
762 Объявляет — ECheckBoxState CurrentState = ContainerTree_GetCheckState(InItem);
763 Объявляет — bool bNewVisible = (CurrentState == ECheckBoxState::Unchecked);
764 Вызывает ContainerTree_SetVisibilityRecursive(InItem, bNewVisible)
766 Если (!bNewVisible)
768   Вызывает Extender->PropagateContainerHiddenToAncestors(InItem->ContainerId)
```

<a id="sym-917900"></a>

## SWorldStreamingFilterPanel::ContainerTree_SetVisibilityRecursive

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 772 · function

```
void SWorldStreamingFilterPanel::ContainerTree_SetVisibilityRecursive(TSharedPtr<FContainerTreeItem> InItem,bool bInVisible)
```

AST · строки 772–782

```
776 Вызывает Extender->SetContainerVisibility(InItem->ContainerId, bInVisible)
778 Перебор — for (const TSharedPtr<FContainerTreeItem>& Child : InItem->Children)
780   Вызывает ContainerTree_ClearOverridesRecursive(Child)
```

<a id="sym-917901"></a>

## SWorldStreamingFilterPanel::ContainerTree_ClearOverridesRecursive

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 784 · function

```
void SWorldStreamingFilterPanel::ContainerTree_ClearOverridesRecursive(TSharedPtr<FContainerTreeItem> InItem)
```

AST · строки 784–791

```
786 Вызывает Extender->ClearContainerOverride(InItem->ContainerId)
787 Перебор — for (const TSharedPtr<FContainerTreeItem>& Child : InItem->Children)
789   Вызывает ContainerTree_ClearOverridesRecursive(Child)
```

<a id="sym-917902"></a>

## SWorldStreamingFilterPanel::OnShowAllContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 793 · function

```
FReply SWorldStreamingFilterPanel::OnShowAllContainers()
```

AST · строки 793–797

```
795 Вызывает Extender->ClearAllContainerOverrides()
796 Возвращает FReply::Handled()
```

<a id="sym-917903"></a>

## SWorldStreamingFilterPanel::OnHideAllContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 799 · function

```
FReply SWorldStreamingFilterPanel::OnHideAllContainers()
```

AST · строки 799–803

```
801 Вызывает Extender->HideAllRootContainers()
802 Возвращает FReply::Handled()
```

<a id="sym-917904"></a>

## SWorldStreamingFilterPanel::OnExpandAllContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 805 · function

```
FReply SWorldStreamingFilterPanel::OnExpandAllContainers()
```

AST · строки 805–812

```
807 Перебор — for (const TSharedPtr<FContainerTreeItem>& Root : ContainerTreeRoots)
809   Вызывает ExpandContainerTreeRecursive(Root, true)
811 Возвращает FReply::Handled()
```

<a id="sym-917905"></a>

## SWorldStreamingFilterPanel::OnCollapseAllContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 814 · function

```
FReply SWorldStreamingFilterPanel::OnCollapseAllContainers()
```

AST · строки 814–821

```
816 Перебор — for (const TSharedPtr<FContainerTreeItem>& Root : ContainerTreeRoots)
818   Вызывает ExpandContainerTreeRecursive(Root, false)
820 Возвращает FReply::Handled()
```

<a id="sym-917906"></a>

## SWorldStreamingFilterPanel::ExpandContainerTreeRecursive

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 823 · function

```
void SWorldStreamingFilterPanel::ExpandContainerTreeRecursive(TSharedPtr<FContainerTreeItem> InItem,bool bInExpand)
```

AST · строки 823–830

```
825 Вызывает ContainerTreeView->SetItemExpansion(InItem, bInExpand)
826 Перебор — for (const TSharedPtr<FContainerTreeItem>& Child : InItem->Children)
828   Вызывает ExpandContainerTreeRecursive(Child, bInExpand)
```

<a id="sym-917907"></a>

## SortTagTreeItemChildren

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 836 · function

```
void SortTagTreeItemChildren(TArray<TSharedPtr<FTagTreeItem>> & InOutChildren)
```

AST · строки 836–850

```
838 Вызывает InOutChildren.Sort([](const TSharedPtr<FTagTreeItem>& A, const TSharedPtr<FTagTreeItem>& B) { return FCString::Stricmp(*A->Name, *B->Name) < 0; })
843 Перебор — for (const TSharedPtr<FTagTreeItem>& Child : InOutChildren)
845   Если (Child->Children.Num() > 0)
847     Вызывает SortTagTreeItemChildren(Child->Children)
```

<a id="sym-917908"></a>

## SortTagTreeItemChildren::__anon4ce39ca61302

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 839 · function

```
SortTagTreeItemChildren::__anon4ce39ca61302(const TSharedPtr<FTagTreeItem>& A, const TSharedPtr<FTagTreeItem>& B)
```

Лямбда AST · строки 839–841

```
838 Захват лямбды — []
840 Возвращает FCString::Stricmp(*A->Name, *B->Name) < 0
```

<a id="sym-917909"></a>

## SWorldStreamingFilterPanel::RebuildTagTree

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 852 · function

```
void SWorldStreamingFilterPanel::RebuildTagTree()
```

AST · строки 852–981

```
854 Объявляет — TSet<uint64> ExpandedIds;
855 Объявляет — TArray<TSharedPtr<FTagTreeItem>> Stack(TagTreeRoots);
856 Цикл с условием — while (Stack.Num() > 0)
858   Объявляет — TSharedPtr<FTagTreeItem> Item = Stack.Pop();
859   Если (TagTreeView->IsItemExpanded(Item))
861     Вызывает ExpandedIds.Add(Item->Id)
863   Вызывает Stack.Append(Item->Children)
866 Вызывает TagTreeRoots.Empty()
868 Объявляет — TMap<uint64, int32> TagContainerCounts;
870 Вызывает Extender->EnumerateContainers([this, &TagContainerCounts](const FStreamingContainerInfo& ContainerInfo) { for (uint64 TagId : ContainerInfo.Tags) { TagContainerCounts.FindOrAdd(TagId, 0)++; } })
878 Вызывает Extender->EnumerateTagGroups([this, &TagContainerCounts](const FStreamingTagGroup& TagGroup) { TSharedPtr<FTagTreeItem> GroupItem = MakeShared<FTagTreeItem>(); GroupItem->Kind = FTagTreeItem::EKind::Group; GroupItem->Id = TagGroup.GroupId; GroupItem->GroupId = TagGroup.GroupId; GroupItem->Name = TagGroup.Name; GroupItem->ContainerCount = 0; TMap<uint64, TArray<TSharedPtr<FTagTreeItem>>> TagsByParent; TMap<uint64, TSharedPtr<FTagTreeItem>> TagItemsById; Extender->EnumerateTagsInGroup(TagGroup.GroupId, [&TagGroup, &TagContainerCounts, &TagItemsById, &TagsByParent](const FStreamingTag& StreamingTag) { TSharedPtr<FTagTreeItem> TagItem = MakeShared<FTagTreeItem>(); TagItem->Kind = FTagTreeItem::EKind::Tag; TagItem->Id = StreamingTag.TagId; TagItem->GroupId = TagGroup.GroupId; TagItem->Name = StreamingTag.Name; TagItem->ContainerCount = TagContainerCounts.FindRef(StreamingTag.TagId); TagItemsById.Add(StreamingTag.TagId, TagItem); TagsByParent.FindOrAdd(StreamingTag.ParentId).Add(TagItem); }); int32 UntaggedCount = 0; Extender->EnumerateContainers([&TagItemsById, &UntaggedCount](const FStreamingContainerInfo& ContainerInfo) { bool bHasTagInGroup = false; for (uint64 TagId : ContainerInfo.Tags) { if (TagItemsById.Contains(TagId)) { bHasTagInGroup = true; break; } } if (!bHasTagInGroup) { UntaggedCount++; } }); for (auto& Pair : TagsByParent) { if (Pair.Key == 0) { for (const TSharedPtr<FTagTreeItem>& TagItem : Pair.Value) { GroupItem->Children.Add(TagItem); } } else { TSharedPtr<FTagTreeItem>* ParentPtr = TagItemsById.Find(Pair.Key); if (ParentPtr) { for (const TSharedPtr<FTagTreeItem>& TagItem : Pair.Value) { (*ParentPtr)->Children.Add(TagItem); } } } } // Sort before inserting the Untagged pseudo-item so it stays pinned at index 0. SortTagTreeItemChildren(GroupItem->Children); TSharedPtr<FTagTreeItem> UntaggedItem = MakeShared<FTagTreeItem>(); UntaggedItem->Kind = FTagTreeItem::EKind::Untagged; UntaggedItem->Id = TagGroup.GroupId; UntaggedItem->GroupId = TagGroup.GroupId; UntaggedItem->Name = TagGroup.UntaggedLabel; UntaggedItem->ContainerCount = UntaggedCount; GroupItem->Children.Insert(UntaggedItem, 0); for (const TSharedPtr<FTagTreeItem>& Child : GroupItem->Children) { GroupItem->ContainerCount += Child->ContainerCount; } TagTreeRoots.Add(GroupItem); })
963 Записывает в Stack значение TagTreeRoots
964 Цикл с условием — while (Stack.Num() > 0)
966   Объявляет — TSharedPtr<FTagTreeItem> Item = Stack.Pop();
967   Объявляет — const bool bShouldExpand = bTagTreeNeedsDefaultExpansion ? (Item->Kind == FTagTreeItem::EKind::Group) : ExpandedIds.Contains(Item->Id);
968   Если (bShouldExpand)
970     Вызывает TagTreeView->SetItemExpansion(Item, true)
972   Вызывает Stack.Append(Item->Children)
975 Если (TagTreeRoots.Num() > 0)
977   Записывает в bTagTreeNeedsDefaultExpansion значение false
980 Вызывает TagTreeView->RequestTreeRefresh()
```

<a id="sym-917910"></a>

## SWorldStreamingFilterPanel::RebuildTagTree::__anon4ce39ca61402

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 871 · function

```
SWorldStreamingFilterPanel::RebuildTagTree::__anon4ce39ca61402(const FStreamingContainerInfo& ContainerInfo)
```

Лямбда AST · строки 871–876

```
870 Захват лямбды — [this, &TagContainerCounts]
872 Перебор — for (uint64 TagId : ContainerInfo.Tags)
874   Операция — TagContainerCounts.FindOrAdd(TagId, 0)++
```

<a id="sym-917911"></a>

## SWorldStreamingFilterPanel::RebuildTagTree::__anon4ce39ca61502

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 879 · function

```
SWorldStreamingFilterPanel::RebuildTagTree::__anon4ce39ca61502(const FStreamingTagGroup& TagGroup)
```

Лямбда AST · строки 879–961

```
878 Захват лямбды — [this, &TagContainerCounts]
880 Объявляет — TSharedPtr<FTagTreeItem> GroupItem = MakeShared<FTagTreeItem>();
881 Записывает в GroupItem->Kind значение FTagTreeItem::EKind::Group
882 Записывает в GroupItem->Id значение TagGroup.GroupId
883 Записывает в GroupItem->GroupId значение TagGroup.GroupId
884 Записывает в GroupItem->Name значение TagGroup.Name
885 Записывает в GroupItem->ContainerCount значение 0
887 Объявляет — TMap<uint64, TArray<TSharedPtr<FTagTreeItem>>> TagsByParent;
888 Объявляет — TMap<uint64, TSharedPtr<FTagTreeItem>> TagItemsById;
890 Вызывает Extender->EnumerateTagsInGroup(TagGroup.GroupId, [&TagGroup, &TagContainerCounts, &TagItemsById, &TagsByParent](const FStreamingTag& StreamingTag) { TSharedPtr<FTagTreeItem> TagItem = MakeShared<FTagTreeItem>(); TagItem->Kind = FTagTreeItem::EKind::Tag; TagItem->Id = StreamingTag.TagId; TagItem->GroupId = TagGroup.GroupId; TagItem->Name = StreamingTag.Name; TagItem->ContainerCount = TagContainerCounts.FindRef(StreamingTag.TagId); TagItemsById.Add(StreamingTag.TagId, TagItem); TagsByParent.FindOrAdd(StreamingTag.ParentId).Add(TagItem); })
903 Объявляет — int32 UntaggedCount = 0;
904 Вызывает Extender->EnumerateContainers([&TagItemsById, &UntaggedCount](const FStreamingContainerInfo& ContainerInfo) { bool bHasTagInGroup = false; for (uint64 TagId : ContainerInfo.Tags) { if (TagItemsById.Contains(TagId)) { bHasTagInGroup = true; break; } } if (!bHasTagInGroup) { UntaggedCount++; } })
921 Перебор — for (auto& Pair : TagsByParent)
923   Если (Pair.Key == 0)
925     Перебор — for (const TSharedPtr<FTagTreeItem>& TagItem : Pair.Value)
927       Вызывает GroupItem->Children.Add(TagItem)
930   Иначе
932     Объявляет — TSharedPtr<FTagTreeItem>* ParentPtr = TagItemsById.Find(Pair.Key);
933     Если (ParentPtr)
935       Перебор — for (const TSharedPtr<FTagTreeItem>& TagItem : Pair.Value)
937         Вызывает (*ParentPtr)->Children.Add(TagItem)
944 Вызывает SortTagTreeItemChildren(GroupItem->Children)
946 Объявляет — TSharedPtr<FTagTreeItem> UntaggedItem = MakeShared<FTagTreeItem>();
947 Записывает в UntaggedItem->Kind значение FTagTreeItem::EKind::Untagged
948 Записывает в UntaggedItem->Id значение TagGroup.GroupId
949 Записывает в UntaggedItem->GroupId значение TagGroup.GroupId
950 Записывает в UntaggedItem->Name значение TagGroup.UntaggedLabel
951 Записывает в UntaggedItem->ContainerCount значение UntaggedCount
953 Вызывает GroupItem->Children.Insert(UntaggedItem, 0)
955 Перебор — for (const TSharedPtr<FTagTreeItem>& Child : GroupItem->Children)
957   Обновляет GroupItem->ContainerCount операцией += с Child->ContainerCount
960 Вызывает TagTreeRoots.Add(GroupItem)
```

<a id="sym-917912"></a>

## SWorldStreamingFilterPanel::RebuildTagTree::__anon4ce39ca61502::__anon4ce39ca61602

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 891 · function

```
SWorldStreamingFilterPanel::RebuildTagTree::__anon4ce39ca61502::__anon4ce39ca61602(const FStreamingTag& StreamingTag)
```

Лямбда AST · строки 891–901

```
890 Захват лямбды — [&TagGroup, &TagContainerCounts, &TagItemsById, &TagsByParent]
892 Объявляет — TSharedPtr<FTagTreeItem> TagItem = MakeShared<FTagTreeItem>();
893 Записывает в TagItem->Kind значение FTagTreeItem::EKind::Tag
894 Записывает в TagItem->Id значение StreamingTag.TagId
895 Записывает в TagItem->GroupId значение TagGroup.GroupId
896 Записывает в TagItem->Name значение StreamingTag.Name
897 Записывает в TagItem->ContainerCount значение TagContainerCounts.FindRef(StreamingTag.TagId)
899 Вызывает TagItemsById.Add(StreamingTag.TagId, TagItem)
900 Вызывает TagsByParent.FindOrAdd(StreamingTag.ParentId).Add(TagItem)
```

<a id="sym-917913"></a>

## SWorldStreamingFilterPanel::RebuildTagTree::__anon4ce39ca61502::__anon4ce39ca61702

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 905 · function

```
SWorldStreamingFilterPanel::RebuildTagTree::__anon4ce39ca61502::__anon4ce39ca61702(const FStreamingContainerInfo& ContainerInfo)
```

Лямбда AST · строки 905–919

```
904 Захват лямбды — [&TagItemsById, &UntaggedCount]
906 Объявляет — bool bHasTagInGroup = false;
907 Перебор — for (uint64 TagId : ContainerInfo.Tags)
909   Если (TagItemsById.Contains(TagId))
911     Записывает в bHasTagInGroup значение true
912     Выходит из ближайшего цикла или switch — break;
915 Если (!bHasTagInGroup)
917   Операция — UntaggedCount++
```

<a id="sym-917914"></a>

## SWorldStreamingFilterPanel::TagTree_OnGenerateRow

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 983 · function

```
TSharedRef<ITableRow> SWorldStreamingFilterPanel::TagTree_OnGenerateRow(TSharedPtr<FTagTreeItem> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 983–1025

```
985 Объявляет — const bool bIsDimmed = (InItem->Kind == FTagTreeItem::EKind::Untagged);
986 Объявляет — const FSlateColor TextColor = bIsDimmed ? FSlateColor(FLinearColor(0.5f, 0.5f, 0.5f)) : FSlateColor::UseForeground();
987 Объявляет — const FSlateFontInfo Font = bIsDimmed ? FAppStyle::GetFontStyle("ItalicFont") : (InItem->Kind == FTagTreeItem::EKind::Group ? FAppStyle::GetFontStyle("NormalFontBold") : FAppStyle::GetFontStyle("NormalFont"));
989 Возвращает SNew(STableRow<TSharedPtr<FTagTreeItem>>, InOwnerTable) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked(this, &SWorldStreamingFilterPanel::TagTree_GetCheckState, InItem) .OnCheckStateChanged(this, &SWorldStreamingFilterPanel::TagTree_OnCheckStateChanged, InItem) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SNew(STextBlock) .Text(FText::FromString(InItem->Name)) .ToolTipText(FText::FromString(InItem->Name)) .Font(Font) .ColorAndOpacity(TextColor) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("TagCountFormat", "({0})"), FText::AsNumber(InItem->ContainerCount))) .ColorAndOpacity(FSlateColor(FLinearColor(0.5f, 0.5f, 0.5f))) ] ]
```

<a id="sym-917915"></a>

## SWorldStreamingFilterPanel::TagTree_OnGetChildren

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 1027 · function

```
void SWorldStreamingFilterPanel::TagTree_OnGetChildren(TSharedPtr<FTagTreeItem> InItem,TArray<TSharedPtr<FTagTreeItem>> & OutChildren)
```

Выполняет присваивание OutChildren из InItem->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1027–1030

```
1029 Записывает в OutChildren значение InItem->Children
```

<a id="sym-917916"></a>

## SWorldStreamingFilterPanel::TagTree_GetCheckState

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 1032 · function

```
ECheckBoxState SWorldStreamingFilterPanel::TagTree_GetCheckState(TSharedPtr<FTagTreeItem> InItem) const
```

AST · строки 1032–1085

```
1034 Если (InItem->Kind == FTagTreeItem::EKind::Untagged)
1036   Возвращает Extender->IsUntaggedVisibleForGroup(InItem->GroupId) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
1039 Если (InItem->Kind == FTagTreeItem::EKind::Tag && InItem->Children.Num() == 0)
1041   Возвращает Extender->IsTagVisible(InItem->Id) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
1045 Объявляет — int32 NumChecked = 0;
1046 Объявляет — int32 NumUnchecked = 0;
1048 Объявляет — TArray<TSharedPtr<FTagTreeItem>> Stack;
1049 Вызывает Stack.Append(InItem->Children)
1050 Цикл с условием — while (Stack.Num() > 0)
1052   Объявляет — TSharedPtr<FTagTreeItem> Current = Stack.Pop();
1053   Если (Current->Children.Num() == 0 || Current->Kind == FTagTreeItem::EKind::Untagged)
1055     Объявляет — ECheckBoxState State = TagTree_GetCheckState(Current);
1056     Если (State == ECheckBoxState::Checked)
1058       Операция — NumChecked++
1060     Иначе
1062       Операция — NumUnchecked++
1065     Если (NumChecked > 0 && NumUnchecked > 0)
1067       Возвращает ECheckBoxState::Undetermined
1070   Иначе
1072     Вызывает Stack.Append(Current->Children)
1076 Если (NumChecked == 0)
1078   Возвращает ECheckBoxState::Unchecked
1080 Если (NumUnchecked == 0)
1082   Возвращает ECheckBoxState::Checked
1084 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-917917"></a>

## SWorldStreamingFilterPanel::TagTree_OnCheckStateChanged

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 1087 · function

```
void SWorldStreamingFilterPanel::TagTree_OnCheckStateChanged(ECheckBoxState InNewState,TSharedPtr<FTagTreeItem> InItem)
```

AST · строки 1087–1097

```
1089 Объявляет — ECheckBoxState CurrentState = TagTree_GetCheckState(InItem);
1090 Объявляет — bool bNewVisible = (CurrentState == ECheckBoxState::Unchecked);
1091 Вызывает TagTree_SetVisibilityRecursive(InItem, bNewVisible)
1093 Если (InItem->Kind != FTagTreeItem::EKind::Untagged)
1095   Вызывает Extender->SetNewTagDefaultForGroup(InItem->GroupId, bNewVisible)
```

<a id="sym-917918"></a>

## SWorldStreamingFilterPanel::TagTree_SetVisibilityRecursive

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 1099 · function

```
void SWorldStreamingFilterPanel::TagTree_SetVisibilityRecursive(TSharedPtr<FTagTreeItem> InItem,bool bInVisible)
```

AST · строки 1099–1120

```
1101 Если (InItem->Kind == FTagTreeItem::EKind::Untagged)
1103   Вызывает Extender->SetUntaggedVisibility(InItem->GroupId, bInVisible)
1105 Иначе
1105   Если (InItem->Kind == FTagTreeItem::EKind::Tag)
1107     Вызывает Extender->SetTagVisibility(InItem->Id, bInVisible)
1108     Перебор — for (const TSharedPtr<FTagTreeItem>& Child : InItem->Children)
1110       Вызывает TagTree_ClearOverridesRecursive(Child)
1113   Иначе
1113     Если (InItem->Kind == FTagTreeItem::EKind::Group)
1115       Перебор — for (const TSharedPtr<FTagTreeItem>& Child : InItem->Children)
1117         Вызывает TagTree_SetVisibilityRecursive(Child, bInVisible)
```

<a id="sym-917919"></a>

## SWorldStreamingFilterPanel::TagTree_ClearOverridesRecursive

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 1122 · function

```
void SWorldStreamingFilterPanel::TagTree_ClearOverridesRecursive(TSharedPtr<FTagTreeItem> InItem)
```

AST · строки 1122–1132

```
1124 Если (InItem->Kind == FTagTreeItem::EKind::Tag)
1126   Вызывает Extender->ClearTagOverride(InItem->Id)
1128 Перебор — for (const TSharedPtr<FTagTreeItem>& Child : InItem->Children)
1130   Вызывает TagTree_ClearOverridesRecursive(Child)
```

<a id="sym-917920"></a>

## SWorldStreamingFilterPanel::GenerateVisualizationModeWidget

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 1138 · function

```
TSharedRef<SWidget> SWorldStreamingFilterPanel::GenerateVisualizationModeWidget(TSharedPtr<EStreamingVisualizationMode> InMode)
```

AST · строки 1138–1142

```
1140 Возвращает SNew(STextBlock) .Text(GetVisualizationModeDisplayText(*InMode))
```

<a id="sym-917921"></a>

## SWorldStreamingFilterPanel::OnVisualizationModeSelected

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 1144 · function

```
void SWorldStreamingFilterPanel::OnVisualizationModeSelected(TSharedPtr<EStreamingVisualizationMode> InMode,ESelectInfo::Type InSelectInfo)
```

AST · строки 1144–1150

```
1146 Если (InMode.IsValid())
1148   Вызывает Extender->SetVisualizationMode(*InMode)
```

<a id="sym-917922"></a>

## SWorldStreamingFilterPanel::GetVisualizationModeLabel

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 1152 · function

```
FText SWorldStreamingFilterPanel::GetVisualizationModeLabel() const
```

AST · строки 1152–1155

```
1154 Возвращает GetVisualizationModeDisplayText(Extender->GetVisualizationMode())
```

<a id="sym-917923"></a>

## SWorldStreamingFilterPanel::GetMemoryWarningVisibility

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 1161 · function

```
EVisibility SWorldStreamingFilterPanel::GetMemoryWarningVisibility() const
```

AST · строки 1161–1184

```
1163 Если (Extender->GetVisualizationMode() < EStreamingVisualizationMode::MemoryTotal)
1165   Возвращает EVisibility::Collapsed
1168 Если (!Extender->HasMemorySource())
1170   Возвращает EVisibility::Visible
1173 Если (!Extender->IsMemorySourceReady())
1175   Возвращает EVisibility::Collapsed
1178 Если (!Extender->HasDependencyData())
1180   Возвращает EVisibility::Visible
1183 Возвращает EVisibility::Collapsed
```

<a id="sym-917924"></a>

## SWorldStreamingFilterPanel::GetMemoryComputingVisibility

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 1186 · function

```
EVisibility SWorldStreamingFilterPanel::GetMemoryComputingVisibility() const
```

AST · строки 1186–1204

```
1188 Если (Extender->GetVisualizationMode() < EStreamingVisualizationMode::MemoryTotal)
1190   Возвращает EVisibility::Collapsed
1193 Если (!Extender->HasMemorySource())
1195   Возвращает EVisibility::Collapsed
1198 Если (!Extender->IsMemorySourceReady())
1200   Возвращает EVisibility::Visible
1203 Возвращает EVisibility::Collapsed
```

<a id="sym-917925"></a>

## SWorldStreamingFilterPanel::GetPriorityWarningVisibility

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.cpp, строка 1206 · function

```
EVisibility SWorldStreamingFilterPanel::GetPriorityWarningVisibility() const
```

AST · строки 1206–1219

```
1208 Если (Extender->GetVisualizationMode() != EStreamingVisualizationMode::Priority)
1210   Возвращает EVisibility::Collapsed
1213 Если (!Extender->HasPriorityData())
1215   Возвращает EVisibility::Visible
1218 Возвращает EVisibility::Collapsed
```

<a id="sym-917926"></a>

## SWorldStreamingFilterPanel::SLATE_BEGIN_ARGS

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 46 · function

```
SWorldStreamingFilterPanel::SLATE_BEGIN_ARGS(SWorldStreamingFilterPanel)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-917927"></a>

## SWorldStreamingFilterPanel::SLATE_ARGUMENT

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 47 · prototype

```
SWorldStreamingFilterPanel::SLATE_ARGUMENT(FWorldStreamingSpatialPlotViewExtender *,Extender)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-917928"></a>

## SWorldStreamingFilterPanel::Tick

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 53 · prototype

```
void SWorldStreamingFilterPanel::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0918.md#sym-917885)

<a id="sym-917929"></a>

## SWorldStreamingFilterPanel::RebuildContainerTree

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 56 · prototype

```
void SWorldStreamingFilterPanel::RebuildContainerTree()
```

[Разбор связанной реализации](symbols-0918.md#sym-917892)

Комментарий исходника

```
Container tree
```

<a id="sym-917930"></a>

## SWorldStreamingFilterPanel::ContainerTree_OnGenerateRow

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 57 · prototype

```
TSharedRef<ITableRow> SWorldStreamingFilterPanel::ContainerTree_OnGenerateRow(TSharedPtr<FContainerTreeItem> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0918.md#sym-917895)

<a id="sym-917931"></a>

## SWorldStreamingFilterPanel::ContainerTree_OnGetChildren

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 58 · prototype

```
void SWorldStreamingFilterPanel::ContainerTree_OnGetChildren(TSharedPtr<FContainerTreeItem> InItem,TArray<TSharedPtr<FContainerTreeItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-0918.md#sym-917897)

<a id="sym-917932"></a>

## SWorldStreamingFilterPanel::ContainerTree_GetCheckState

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 59 · prototype

```
ECheckBoxState SWorldStreamingFilterPanel::ContainerTree_GetCheckState(TSharedPtr<FContainerTreeItem> InItem) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917898)

<a id="sym-917933"></a>

## SWorldStreamingFilterPanel::ContainerTree_OnCheckStateChanged

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 60 · prototype

```
void SWorldStreamingFilterPanel::ContainerTree_OnCheckStateChanged(ECheckBoxState InNewState,TSharedPtr<FContainerTreeItem> InItem)
```

[Разбор связанной реализации](symbols-0918.md#sym-917899)

<a id="sym-917934"></a>

## SWorldStreamingFilterPanel::ContainerTree_SetVisibilityRecursive

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 61 · prototype

```
void SWorldStreamingFilterPanel::ContainerTree_SetVisibilityRecursive(TSharedPtr<FContainerTreeItem> InItem,bool bInVisible)
```

[Разбор связанной реализации](symbols-0918.md#sym-917900)

<a id="sym-917935"></a>

## SWorldStreamingFilterPanel::ContainerTree_ClearOverridesRecursive

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 62 · prototype

```
void SWorldStreamingFilterPanel::ContainerTree_ClearOverridesRecursive(TSharedPtr<FContainerTreeItem> InItem)
```

[Разбор связанной реализации](symbols-0918.md#sym-917901)

<a id="sym-917936"></a>

## SWorldStreamingFilterPanel::OnShowAllContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 64 · prototype

```
FReply SWorldStreamingFilterPanel::OnShowAllContainers()
```

[Разбор связанной реализации](symbols-0918.md#sym-917902)

<a id="sym-917937"></a>

## SWorldStreamingFilterPanel::OnHideAllContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 65 · prototype

```
FReply SWorldStreamingFilterPanel::OnHideAllContainers()
```

[Разбор связанной реализации](symbols-0918.md#sym-917903)

<a id="sym-917938"></a>

## SWorldStreamingFilterPanel::OnExpandAllContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 66 · prototype

```
FReply SWorldStreamingFilterPanel::OnExpandAllContainers()
```

[Разбор связанной реализации](symbols-0918.md#sym-917904)

<a id="sym-917939"></a>

## SWorldStreamingFilterPanel::OnCollapseAllContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 67 · prototype

```
FReply SWorldStreamingFilterPanel::OnCollapseAllContainers()
```

[Разбор связанной реализации](symbols-0918.md#sym-917905)

<a id="sym-917940"></a>

## SWorldStreamingFilterPanel::ExpandContainerTreeRecursive

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 68 · prototype

```
void SWorldStreamingFilterPanel::ExpandContainerTreeRecursive(TSharedPtr<FContainerTreeItem> InItem,bool bInExpand)
```

[Разбор связанной реализации](symbols-0918.md#sym-917906)

<a id="sym-917941"></a>

## SWorldStreamingFilterPanel::RebuildTagTree

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 71 · prototype

```
void SWorldStreamingFilterPanel::RebuildTagTree()
```

[Разбор связанной реализации](symbols-0918.md#sym-917909)

Комментарий исходника

```
Tag tree
```

<a id="sym-917942"></a>

## SWorldStreamingFilterPanel::TagTree_OnGenerateRow

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 72 · prototype

```
TSharedRef<ITableRow> SWorldStreamingFilterPanel::TagTree_OnGenerateRow(TSharedPtr<FTagTreeItem> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0918.md#sym-917914)

<a id="sym-917943"></a>

## SWorldStreamingFilterPanel::TagTree_OnGetChildren

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 73 · prototype

```
void SWorldStreamingFilterPanel::TagTree_OnGetChildren(TSharedPtr<FTagTreeItem> InItem,TArray<TSharedPtr<FTagTreeItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-0918.md#sym-917915)

<a id="sym-917944"></a>

## SWorldStreamingFilterPanel::TagTree_GetCheckState

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 74 · prototype

```
ECheckBoxState SWorldStreamingFilterPanel::TagTree_GetCheckState(TSharedPtr<FTagTreeItem> InItem) const
```

[Разбор связанной реализации](symbols-0918.md#sym-917916)

<a id="sym-917945"></a>

## SWorldStreamingFilterPanel::TagTree_OnCheckStateChanged

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 75 · prototype

```
void SWorldStreamingFilterPanel::TagTree_OnCheckStateChanged(ECheckBoxState InNewState,TSharedPtr<FTagTreeItem> InItem)
```

[Разбор связанной реализации](symbols-0918.md#sym-917917)

<a id="sym-917946"></a>

## SWorldStreamingFilterPanel::TagTree_SetVisibilityRecursive

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 76 · prototype

```
void SWorldStreamingFilterPanel::TagTree_SetVisibilityRecursive(TSharedPtr<FTagTreeItem> InItem,bool bInVisible)
```

[Разбор связанной реализации](symbols-0918.md#sym-917918)

<a id="sym-917947"></a>

## SWorldStreamingFilterPanel::TagTree_ClearOverridesRecursive

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 77 · prototype

```
void SWorldStreamingFilterPanel::TagTree_ClearOverridesRecursive(TSharedPtr<FTagTreeItem> InItem)
```

[Разбор связанной реализации](symbols-0918.md#sym-917919)

<a id="sym-917948"></a>

## SWorldStreamingFilterPanel::GenerateVisualizationModeWidget

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 80 · prototype

```
TSharedRef<SWidget> SWorldStreamingFilterPanel::GenerateVisualizationModeWidget(TSharedPtr<EStreamingVisualizationMode> InMode)
```

[Разбор связанной реализации](symbols-0918.md#sym-917920)

Комментарий исходника

```
Visualization mode combo box
```

<a id="sym-917949"></a>

## SWorldStreamingFilterPanel::OnVisualizationModeSelected

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 81 · prototype

```
void SWorldStreamingFilterPanel::OnVisualizationModeSelected(TSharedPtr<EStreamingVisualizationMode> InMode,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0918.md#sym-917921)

<a id="sym-917950"></a>

## SWorldStreamingFilterPanel::GetVisualizationModeLabel

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 82 · prototype

```
FText SWorldStreamingFilterPanel::GetVisualizationModeLabel() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917922)

<a id="sym-917951"></a>

## SWorldStreamingFilterPanel::GetMemoryWarningVisibility

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 109 · prototype

```
EVisibility SWorldStreamingFilterPanel::GetMemoryWarningVisibility() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917923)

Комментарий исходника

```
Memory estimation status - evaluated every frame by Slate via method binding.
```

<a id="sym-917952"></a>

## SWorldStreamingFilterPanel::GetMemoryComputingVisibility

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 110 · prototype

```
EVisibility SWorldStreamingFilterPanel::GetMemoryComputingVisibility() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917924)

<a id="sym-917953"></a>

## SWorldStreamingFilterPanel::GetPriorityWarningVisibility

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/Widgets/SWorldStreamingFilterPanel.h, строка 111 · prototype

```
EVisibility SWorldStreamingFilterPanel::GetPriorityWarningVisibility() const
```

[Разбор связанной реализации](symbols-0918.md#sym-917925)

<a id="sym-917954"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/WorldStreamingInsightsLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWorldStreamingInsights,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-917955"></a>

## DEFINE_LOG_CATEGORY

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/WorldStreamingInsightsModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogWorldStreamingInsights)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-917956"></a>

## FWorldStreamingInsightsModule::Get

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/WorldStreamingInsightsModule.cpp, строка 10 · function

```
FWorldStreamingInsightsModule & FWorldStreamingInsightsModule::Get()
```

Границы Ctags · строки 10–13

```
12 Возвращает FModuleManager::LoadModuleChecked<FWorldStreamingInsightsModule>("WorldStreamingInsights")
```

<a id="sym-917957"></a>

## FWorldStreamingInsightsModule::StartupModule

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/WorldStreamingInsightsModule.cpp, строка 15 · function

```
void FWorldStreamingInsightsModule::StartupModule()
```

AST · строки 15–20

```
17 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &TraceModule)
18 Вызывает IModularFeatures::Get().RegisterModularFeature(UE::Insights::SpatialProfiler::SpatialPlotViewExtenderFeatureName, &SpatialPlotViewExtender)
19 Вызывает IModularFeatures::Get().RegisterModularFeature(UE::Insights::Timing::TimingViewExtenderFeatureName, &TimingViewExtender)
```

<a id="sym-917958"></a>

## FWorldStreamingInsightsModule::ShutdownModule

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/WorldStreamingInsightsModule.cpp, строка 22 · function

```
void FWorldStreamingInsightsModule::ShutdownModule()
```

AST · строки 22–27

```
24 Вызывает IModularFeatures::Get().UnregisterModularFeature(UE::Insights::Timing::TimingViewExtenderFeatureName, &TimingViewExtender)
25 Вызывает IModularFeatures::Get().UnregisterModularFeature(UE::Insights::SpatialProfiler::SpatialPlotViewExtenderFeatureName, &SpatialPlotViewExtender)
26 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &TraceModule)
```

<a id="sym-917959"></a>

## IMPLEMENT_MODULE

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/WorldStreamingInsightsModule.cpp, строка 29 · prototype

```
IMPLEMENT_MODULE(FWorldStreamingInsightsModule,WorldStreamingInsights)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-917960"></a>

## FWorldStreamingInsightsModule::Get

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/WorldStreamingInsightsModule.h, строка 13 · prototype

```
FWorldStreamingInsightsModule & FWorldStreamingInsightsModule::Get()
```

[Разбор связанной реализации](symbols-0918.md#sym-917956)

<a id="sym-917961"></a>

## FWorldStreamingInsightsModule::StartupModule

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/WorldStreamingInsightsModule.h, строка 15 · prototype

```
void FWorldStreamingInsightsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0918.md#sym-917957)

<a id="sym-917962"></a>

## FWorldStreamingInsightsModule::ShutdownModule

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/WorldStreamingInsightsModule.h, строка 16 · prototype

```
void FWorldStreamingInsightsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0918.md#sym-917958)

<a id="sym-917963"></a>

## FWorldStreamingInsightsTraceModule::GetModuleInfo

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/WorldStreamingInsightsTraceModule.cpp, строка 10 · function

```
void FWorldStreamingInsightsTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

AST · строки 10–14

```
12 Записывает в OutModuleInfo.Name значение ModuleName
13 Записывает в OutModuleInfo.DisplayName значение TEXT("WorldStreaming")
```

<a id="sym-917964"></a>

## FWorldStreamingInsightsTraceModule::OnAnalysisBegin

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/WorldStreamingInsightsTraceModule.cpp, строка 16 · function

```
void FWorldStreamingInsightsTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & InSession)
```

AST · строки 16–21

```
18 Объявляет — TSharedPtr<FWorldStreamingInsightsProvider> Provider = MakeShared<FWorldStreamingInsightsProvider>(InSession);
19 Вызывает InSession.AddProvider(GetWorldStreamingInsightsProviderName(), Provider)
20 Вызывает InSession.AddAnalyzer(new FWorldStreamingInsightsAnalyzer(InSession, *Provider))
```

<a id="sym-917965"></a>

## FWorldStreamingInsightsTraceModule::GetLoggers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/WorldStreamingInsightsTraceModule.cpp, строка 23 · function

```
void FWorldStreamingInsightsTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

AST · строки 23–26

```
25 Вызывает OutLoggers.Add(TEXT("WorldStreaming"))
```

<a id="sym-917966"></a>

## FWorldStreamingInsightsTraceModule::GenerateReports

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/WorldStreamingInsightsTraceModule.cpp, строка 28 · function

```
void FWorldStreamingInsightsTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-917967"></a>

## FWorldStreamingInsightsTraceModule::GetModuleInfo

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/WorldStreamingInsightsTraceModule.h, строка 11 · prototype

```
void FWorldStreamingInsightsTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0918.md#sym-917963)

Комментарий исходника

```
~ Begin TraceServices::IModule interface
```

<a id="sym-917968"></a>

## FWorldStreamingInsightsTraceModule::OnAnalysisBegin

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/WorldStreamingInsightsTraceModule.h, строка 12 · prototype

```
void FWorldStreamingInsightsTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0918.md#sym-917964)

<a id="sym-917969"></a>

## FWorldStreamingInsightsTraceModule::GetLoggers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/WorldStreamingInsightsTraceModule.h, строка 13 · prototype

```
void FWorldStreamingInsightsTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0918.md#sym-917965)

<a id="sym-917970"></a>

## FWorldStreamingInsightsTraceModule::GenerateReports

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/WorldStreamingInsightsTraceModule.h, строка 14 · prototype

```
void FWorldStreamingInsightsTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

[Разбор связанной реализации](symbols-0918.md#sym-917966)

<a id="sym-917971"></a>

## FWorldStreamingInsightsTraceModule::GetCommandLineArgument

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Private/WorldStreamingInsightsTraceModule.h, строка 15 · function

```
const TCHAR * FWorldStreamingInsightsTraceModule::GetCommandLineArgument()
```

Возвращает результат TEXT с аргументами "worldstreamingtrace". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает TEXT("worldstreamingtrace")
```

<a id="sym-917972"></a>

## IWorldStreamingInsightsProvider::GetChangeSerial

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Public/IWorldStreamingInsightsProvider.h, строка 99 · prototype

```
uint32 IWorldStreamingInsightsProvider::GetChangeSerial() const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917973"></a>

## IWorldStreamingInsightsProvider::GetStreamingWorldCount

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Public/IWorldStreamingInsightsProvider.h, строка 101 · prototype

```
uint32 IWorldStreamingInsightsProvider::GetStreamingWorldCount() const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917974"></a>

## IWorldStreamingInsightsProvider::EnumerateStreamingWorlds

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Public/IWorldStreamingInsightsProvider.h, строка 102 · prototype

```
void IWorldStreamingInsightsProvider::EnumerateStreamingWorlds(TFunctionRef<void (const FStreamingWorldInfo &)> InCallback) const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917975"></a>

## IWorldStreamingInsightsProvider::EnumerateStreamingWorldsAtTime

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Public/IWorldStreamingInsightsProvider.h, строка 103 · prototype

```
void IWorldStreamingInsightsProvider::EnumerateStreamingWorldsAtTime(double InTime,TFunctionRef<void (const FStreamingWorldInfo &)> InCallback) const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917976"></a>

## IWorldStreamingInsightsProvider::ReadStreamingWorld

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Public/IWorldStreamingInsightsProvider.h, строка 104 · prototype

```
bool IWorldStreamingInsightsProvider::ReadStreamingWorld(uint64 InWorldId,TFunctionRef<void (const FStreamingWorldInfo &)> InCallback) const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917977"></a>

## IWorldStreamingInsightsProvider::GetStreamingContainerCount

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Public/IWorldStreamingInsightsProvider.h, строка 106 · prototype

```
uint32 IWorldStreamingInsightsProvider::GetStreamingContainerCount(uint64 InWorldId) const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917978"></a>

## IWorldStreamingInsightsProvider::EnumerateStreamingContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Public/IWorldStreamingInsightsProvider.h, строка 107 · prototype

```
void IWorldStreamingInsightsProvider::EnumerateStreamingContainers(uint64 InWorldId,TFunctionRef<void (const FStreamingContainerInfo &)> InCallback) const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917979"></a>

## IWorldStreamingInsightsProvider::ReadStreamingContainer

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Public/IWorldStreamingInsightsProvider.h, строка 108 · prototype

```
bool IWorldStreamingInsightsProvider::ReadStreamingContainer(uint64 InWorldId,uint64 InContainerId,TFunctionRef<void (const FStreamingContainerInfo &)> InCallback) const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917980"></a>

## IWorldStreamingInsightsProvider::EnumerateChildStreamingContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Public/IWorldStreamingInsightsProvider.h, строка 109 · prototype

```
void IWorldStreamingInsightsProvider::EnumerateChildStreamingContainers(uint64 InWorldId,uint64 InContainerId,TFunctionRef<void (const FStreamingContainerInfo &)> InCallback) const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917981"></a>

## IWorldStreamingInsightsProvider::EnumerateRootStreamingContainers

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Public/IWorldStreamingInsightsProvider.h, строка 110 · prototype

```
void IWorldStreamingInsightsProvider::EnumerateRootStreamingContainers(uint64 InWorldId,TFunctionRef<void (const FStreamingContainerInfo &)> InCallback) const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917982"></a>

## IWorldStreamingInsightsProvider::EnumerateStreamingContainerStateChanges

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Public/IWorldStreamingInsightsProvider.h, строка 112 · prototype

```
void IWorldStreamingInsightsProvider::EnumerateStreamingContainerStateChanges(uint64 InWorldId,uint64 InContainerId,double InStartTime,double InEndTime,TFunctionRef<void (const FStreamingContainerStateChange &)> InCallback) const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917983"></a>

## IWorldStreamingInsightsProvider::GetStreamingContainerStateAtTime

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Public/IWorldStreamingInsightsProvider.h, строка 113 · prototype

```
EStreamingContainerState IWorldStreamingInsightsProvider::GetStreamingContainerStateAtTime(uint64 InWorldId,uint64 InContainerId,double InTime) const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917984"></a>

## IWorldStreamingInsightsProvider::GetStreamingContainerPriorityAtTime

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Public/IWorldStreamingInsightsProvider.h, строка 115 · prototype

```
float IWorldStreamingInsightsProvider::GetStreamingContainerPriorityAtTime(uint64 InWorldId,uint64 InContainerId,double InTime) const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917985"></a>

## IWorldStreamingInsightsProvider::EnumerateStreamingSources

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Public/IWorldStreamingInsightsProvider.h, строка 117 · prototype

```
void IWorldStreamingInsightsProvider::EnumerateStreamingSources(uint64 InWorldId,TFunctionRef<void (const FStreamingSourceInfo &)> InCallback) const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917986"></a>

## IWorldStreamingInsightsProvider::EnumerateStreamingSourcesAtTime

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Public/IWorldStreamingInsightsProvider.h, строка 118 · prototype

```
void IWorldStreamingInsightsProvider::EnumerateStreamingSourcesAtTime(uint64 InWorldId,double InTime,TFunctionRef<void (const FStreamingSourceInfo &)> InCallback) const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917987"></a>

## IWorldStreamingInsightsProvider::ReadStreamingSourceAtTime

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Public/IWorldStreamingInsightsProvider.h, строка 119 · prototype

```
bool IWorldStreamingInsightsProvider::ReadStreamingSourceAtTime(uint64 InWorldId,uint64 InSourceId,double InTime,TFunctionRef<void (const FStreamingSourceInfo &)> InCallback) const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917988"></a>

## IWorldStreamingInsightsProvider::EnumerateStreamingSourceUpdates

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Public/IWorldStreamingInsightsProvider.h, строка 121 · prototype

```
void IWorldStreamingInsightsProvider::EnumerateStreamingSourceUpdates(uint64 InWorldId,uint64 InSourceId,double InStartTime,double InEndTime,TFunctionRef<void (const FStreamingSourceUpdate &)> InCallback) const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917989"></a>

## IWorldStreamingInsightsProvider::GetStreamingSourceLocationAtTime

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Public/IWorldStreamingInsightsProvider.h, строка 122 · prototype

```
FVector IWorldStreamingInsightsProvider::GetStreamingSourceLocationAtTime(uint64 InWorldId,uint64 InSourceId,double InTime) const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917990"></a>

## IWorldStreamingInsightsProvider::EnumerateStreamingTagGroups

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Public/IWorldStreamingInsightsProvider.h, строка 124 · prototype

```
void IWorldStreamingInsightsProvider::EnumerateStreamingTagGroups(TFunctionRef<void (const FStreamingTagGroup &)> InCallback) const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917991"></a>

## IWorldStreamingInsightsProvider::ReadStreamingTagGroup

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Public/IWorldStreamingInsightsProvider.h, строка 125 · prototype

```
bool IWorldStreamingInsightsProvider::ReadStreamingTagGroup(uint64 InGroupId,TFunctionRef<void (const FStreamingTagGroup &)> InCallback) const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917992"></a>

## IWorldStreamingInsightsProvider::EnumerateStreamingTagsInGroup

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Public/IWorldStreamingInsightsProvider.h, строка 127 · prototype

```
void IWorldStreamingInsightsProvider::EnumerateStreamingTagsInGroup(uint64 InGroupId,TFunctionRef<void (const FStreamingTag &)> InCallback) const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917993"></a>

## IWorldStreamingInsightsProvider::ReadStreamingTag

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Public/IWorldStreamingInsightsProvider.h, строка 128 · prototype

```
bool IWorldStreamingInsightsProvider::ReadStreamingTag(uint64 InTagId,TFunctionRef<void (const FStreamingTag &)> InCallback) const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917994"></a>

## IWorldStreamingInsightsProvider::GetPackageName

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Public/IWorldStreamingInsightsProvider.h, строка 130 · prototype

```
const TCHAR * IWorldStreamingInsightsProvider::GetPackageName(uint64 InPackageId) const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-917995"></a>

## GetWorldStreamingInsightsProviderName

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Public/IWorldStreamingInsightsProvider.h, строка 134 · prototype

```
GetWorldStreamingInsightsProviderName()
```

Реализация для этой записи пока не установлена.

<a id="sym-917996"></a>

## ReadWorldStreamingInsightsProvider

Plugins/WorldStreamingInsights/Source/WorldStreamingInsights/Public/IWorldStreamingInsightsProvider.h, строка 136 · prototype

```
ReadWorldStreamingInsightsProvider(const TraceServices::IAnalysisSession & InSession)
```

Реализация для этой записи пока не установлена.

<a id="sym-917997"></a>

## GetControlWorkerBinariesPath

Plugins/XGEController/Source/Private/XGEControllerModule.cpp, строка 38 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FString GetControlWorkerBinariesPath()
```

AST · строки 38–41

```
40 Возвращает FPaths::EngineDir() / TEXT("Binaries/Win64/")
```

<a id="sym-917998"></a>

## GetControlWorkerExePath

Plugins/XGEController/Source/Private/XGEControllerModule.cpp, строка 43 · function

```
FString GetControlWorkerExePath()
```

AST · строки 43–46

```
45 Возвращает FPaths::EngineDir() / TEXT("Binaries/Win64/") / XGE_CONTROL_WORKER_FILENAME
```

<a id="sym-917999"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/XGEController/Source/Private/XGEControllerModule.cpp, строка 52 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogXGEController,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-918000"></a>

## XGEControllerVariables::__anon0303f9b60102

Plugins/XGEController/Source/Private/XGEControllerModule.cpp, строка 82 · function

```
void XGEControllerVariables::__anon0303f9b60102(IConsoleVariable* )
```

Лямбда AST · строки 82–88

```
81 Захват лямбды — []
84 Если (GShaderCompilingManager)
86   Вызывает GShaderCompilingManager->OnDistributedShaderCompilingChanged()
```

