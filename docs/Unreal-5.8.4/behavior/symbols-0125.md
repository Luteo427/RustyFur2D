# Записи 124001–125000

[По модулям](README.md) · [Предыдущий том](symbols-0124.md) · [Следующий том](symbols-0126.md)

<a id="sym-124001"></a>

## UE::ChooserEditor::FChooserRowDetails::MakeInstance

Plugins/Chooser/Source/ChooserEditor/Private/ChooserDetails.h, строка 54 · function

```
TSharedRef<IDetailCustomization> UE::ChooserEditor::FChooserRowDetails::MakeInstance()
```

AST · строки 54–57

```
56 Возвращает MakeShareable( new FChooserRowDetails() )
```

<a id="sym-124002"></a>

## UE::ChooserEditor::FChooserRowDetails::CustomizeDetails

Plugins/Chooser/Source/ChooserEditor/Private/ChooserDetails.h, строка 60 · prototype

```
void UE::ChooserEditor::FChooserRowDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0124.md#sym-123992)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-124003"></a>

## UE::ChooserEditor::FChooserColumnDetails::FChooserColumnDetails

Plugins/Chooser/Source/ChooserEditor/Private/ChooserDetails.h, строка 66 · function

```
UE::ChooserEditor::FChooserColumnDetails::FChooserColumnDetails()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-124004"></a>

## UE::ChooserEditor::FChooserColumnDetails::~FChooserColumnDetails

Plugins/Chooser/Source/ChooserEditor/Private/ChooserDetails.h, строка 67 · prototype

```
UE::ChooserEditor::FChooserColumnDetails::~FChooserColumnDetails()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-124005"></a>

## UE::ChooserEditor::FChooserColumnDetails::MakeInstance

Plugins/Chooser/Source/ChooserEditor/Private/ChooserDetails.h, строка 69 · function

```
TSharedRef<IDetailCustomization> UE::ChooserEditor::FChooserColumnDetails::MakeInstance()
```

AST · строки 69–72

```
71 Возвращает MakeShareable( new FChooserColumnDetails() )
```

<a id="sym-124006"></a>

## UE::ChooserEditor::FChooserColumnDetails::CustomizeDetails

Plugins/Chooser/Source/ChooserEditor/Private/ChooserDetails.h, строка 75 · prototype

```
void UE::ChooserEditor::FChooserColumnDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0124.md#sym-123993)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-124007"></a>

## UE::ChooserEditor::FEnumChangedListener::PostChange

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorModule.cpp, строка 47 · function

```
void UE::ChooserEditor::FEnumChangedListener::PostChange(const UUserDefinedEnum * Changed,FEnumEditorUtils::EEnumEditorChangeInfo ChangedType)
```

AST · строки 47–61

```
50 Цикл — for (TObjectIterator<UChooserTable> It; It; ++It)
52   Объявляет — UChooserTable* Chooser = *It;
53   Перебор — for (FInstancedStruct& ColumnData : Chooser->ColumnsStructs)
55     Если (FEnumColumnBase* EnumColumn = ColumnData.GetMutablePtr<FEnumColumnBase>())
57       Вызывает EnumColumn->EnumChanged(Changed)
```

<a id="sym-124008"></a>

## UE::ChooserEditor::FChooserEditorModule::CreateChooserTableViewModel

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorModule.cpp, строка 63 · function

```
TSharedPtr<IChooserTableViewModel> UE::ChooserEditor::FChooserEditorModule::CreateChooserTableViewModel(UChooserTable * ChooserTable)
```

AST · строки 63–66

```
65 Возвращает MakeShared<FChooserTableViewModel>(ChooserTable)
```

<a id="sym-124009"></a>

## UE::ChooserEditor::FChooserEditorModule::CreateChooserTableView

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorModule.cpp, строка 68 · function

```
TSharedPtr<SWidget> UE::ChooserEditor::FChooserEditorModule::CreateChooserTableView(TSharedPtr<IChooserTableViewModel> ViewModel,TSharedPtr<FUICommandList> CommandList)
```

AST · строки 68–71

```
70 Возвращает SNew(SChooserTableWidget).ViewModel(ViewModel).Commands(CommandList)
```

<a id="sym-124010"></a>

## UE::ChooserEditor::RegisterChooserToolbar

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorModule.cpp, строка 74 · function

```
void UE::ChooserEditor::RegisterChooserToolbar()
```

AST · строки 74–130

```
76 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
77 Объявляет — UToolMenu* ToolBar;
78 Объявляет — FName ParentName = NAME_None;
79 Если (ToolMenus->IsMenuRegistered(IChooserTableViewModel::ChooserToolbarName))
81   Записывает в ToolBar значение ToolMenus->ExtendMenu(IChooserTableViewModel::ChooserToolbarName)
83 Иначе
85   Записывает в ToolBar значение UToolMenus::Get()->RegisterMenu(IChooserTableViewModel::ChooserToolbarName, ParentName, EMultiBoxType::SlimHorizontalToolBar)
88 Объявляет — const FChooserTableEditorCommands& Commands = FChooserTableEditorCommands::Get();
89 Объявляет — FToolMenuSection& Section = ToolBar->AddSection("Chooser", TAttribute<FText>());
90 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.EditChooserSettings, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon("EditorStyle", "FullBlueprintEditor.EditGlobalOptions")))
96 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton(Commands.AutoPopulateAll))
99 Вызывает Section.AddDynamicEntry("DebuggingCommands", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { UChooserEditorToolMenuContext* Context = InSection.FindContext<UChooserEditorToolMenuContext>(); if (Context) { if (TSharedPtr<UE::ChooserEditor::IChooserTableViewModel> ViewModel = Context->ViewModel.Pin()) { InSection.AddEntry(FToolMenuEntry::InitComboButton( "SelectDebugTarget", FToolUIActionChoice(), FNewToolMenuDelegate::CreateLambda([ViewModel](UToolMenu* InToolMenu) { static_cast<FChooserTableViewModel*>(ViewModel.Get() )->MakeDebugTargetMenu(InToolMenu); }), TAttribute<FText>::CreateLambda([ViewModel]() { UChooserTable* Chooser = ViewModel->GetRootChooser(); if (Chooser->HasDebugTarget()) { return FText::FromString(Chooser->GetDebugTargetName()); } else { return Chooser->GetEnableDebugTesting() ? LOCTEXT("Manual Testing", "Manual Testing") : LOCTEXT("Debug Target", "Debug Target"); } }), LOCTEXT("Debug Target Tooltip", "Select an object that has recently been the context object for this chooser to visualize the selection results"))); } } }))
```

<a id="sym-124011"></a>

## UE::ChooserEditor::RegisterChooserToolbar::__anone2348c9c0102

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorModule.cpp, строка 100 · function

```
UE::ChooserEditor::RegisterChooserToolbar::__anone2348c9c0102(FToolMenuSection& InSection)
```

Лямбда AST · строки 100–128

```
99 Захват лямбды — []
101 Объявляет — UChooserEditorToolMenuContext* Context = InSection.FindContext<UChooserEditorToolMenuContext>();
103 Если (Context)
105   Если (TSharedPtr<UE::ChooserEditor::IChooserTableViewModel> ViewModel = Context->ViewModel.Pin())
107     Вызывает InSection.AddEntry(FToolMenuEntry::InitComboButton( "SelectDebugTarget", FToolUIActionChoice(), FNewToolMenuDelegate::CreateLambda([ViewModel](UToolMenu* InToolMenu) { static_cast<FChooserTableViewModel*>(ViewModel.Get() )->MakeDebugTargetMenu(InToolMenu); }), TAttribute<FText>::CreateLambda([ViewModel]() { UChooserTable* Chooser = ViewModel->GetRootChooser(); if (Chooser->HasDebugTarget()) { return FText::FromString(Chooser->GetDebugTargetName()); } else { return Chooser->GetEnableDebugTesting() ? LOCTEXT("Manual Testing", "Manual Testing") : LOCTEXT("Debug Target", "Debug Target"); } }), LOCTEXT("Debug Target Tooltip", "Select an object that has recently been the context object for this chooser to visualize the selection results")))
```

<a id="sym-124012"></a>

## UE::ChooserEditor::RegisterChooserToolbar::__anone2348c9c0102::__anone2348c9c0202

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorModule.cpp, строка 110 · function

```
UE::ChooserEditor::RegisterChooserToolbar::__anone2348c9c0102::__anone2348c9c0202(UToolMenu* InToolMenu)
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — [ViewModel]
111 Вызывает static_cast<FChooserTableViewModel*>(ViewModel.Get() )->MakeDebugTargetMenu(InToolMenu)
```

<a id="sym-124013"></a>

## UE::ChooserEditor::RegisterChooserToolbar::__anone2348c9c0102::__anone2348c9c0302

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorModule.cpp, строка 114 · function

```
UE::ChooserEditor::RegisterChooserToolbar::__anone2348c9c0102::__anone2348c9c0302()
```

Лямбда AST · строки 114–124

```
113 Захват лямбды — [ViewModel]
115 Объявляет — UChooserTable* Chooser = ViewModel->GetRootChooser();
116 Если (Chooser->HasDebugTarget())
118   Возвращает FText::FromString(Chooser->GetDebugTargetName())
120 Иначе
122   Возвращает Chooser->GetEnableDebugTesting() ? LOCTEXT("Manual Testing", "Manual Testing") : LOCTEXT("Debug Target", "Debug Target")
```

<a id="sym-124014"></a>

## UE::ChooserEditor::FChooserEditorModule::StartupModule

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorModule.cpp, строка 132 · function

```
void UE::ChooserEditor::FChooserEditorModule::StartupModule()
```

AST · строки 132–173

```
134 Вызывает FChooserEditorStyle::Initialize()
136 Вызывает FChooserTableEditor::RegisterWidgets()
137 Вызывает RegisterGameplayTagWidgets()
138 Вызывает RegisterGameplayTagQueryWidgets()
139 Вызывает RegisterFloatDistanceWidgets()
140 Вызывает RegisterFloatRangeWidgets()
141 Вызывает RegisterOutputFloatWidgets()
142 Вызывает RegisterBoolWidgets()
143 Вызывает RegisterEnumWidgets()
144 Вызывает RegisterMultiEnumWidgets()
145 Вызывает RegisterOutputEnumWidgets()
146 Вызывает RegisterNameWidgets()
147 Вызывает RegisterOutputNameWidgets()
148 Вызывает RegisterObjectWidgets()
149 Вызывает RegisterObjectClassWidgets()
150 Вызывает RegisterOutputObjectWidgets()
151 Вызывает RegisterStructWidgets()
152 Вызывает RegisterRandomizeWidgets()
154 Вызывает FChooserTableEditorCommands::Register()
156 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
158 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("FloatProperty", FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<FFrameTimeCustomization>(); }), MakeShared<FFrameTimePropertyTypeIdentifier>())
159 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FAnimCurveOverride::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<FCurveOverrideCustomization>(); }))
160 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FAnimCurveOverrideList::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<FCurveOverrideListCustomization>(); }))
161 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FChooserPropertyBinding::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<FPropertyAccessChainCustomization>(); }))
162 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FChooserEnumPropertyBinding::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<FPropertyAccessChainCustomization>(); }))
163 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FChooserObjectPropertyBinding::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<FPropertyAccessChainCustomization>(); }))
164 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FChooserStructPropertyBinding::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<FPropertyAccessChainCustomization>(); }))
166 Вызывает IModularFeatures::Get().RegisterModularFeature( IRewindDebuggerExtension::ModularFeatureName, &RewindDebuggerChooser)
167 Вызывает IModularFeatures::Get().RegisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &GChoosersTrackCreator)
168 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &ChooserTraceModule)
170 Вызывает FEnumEditorUtils::FEnumEditorManager::Get().AddListener(&EnumChanged)
172 Вызывает RegisterChooserToolbar()
```

<a id="sym-124015"></a>

## UE::ChooserEditor::FChooserEditorModule::StartupModule::__anone2348c9c0402

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorModule.cpp, строка 158 · function

```
UE::ChooserEditor::FChooserEditorModule::StartupModule::__anone2348c9c0402
```

Лямбда AST · строки 158–158

```
158 Захват лямбды — []
158 Возвращает MakeShared<FFrameTimeCustomization>()
```

<a id="sym-124016"></a>

## UE::ChooserEditor::FChooserEditorModule::StartupModule::__anone2348c9c0502

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorModule.cpp, строка 159 · function

```
UE::ChooserEditor::FChooserEditorModule::StartupModule::__anone2348c9c0502
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — []
159 Возвращает MakeShared<FCurveOverrideCustomization>()
```

<a id="sym-124017"></a>

## UE::ChooserEditor::FChooserEditorModule::StartupModule::__anone2348c9c0602

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorModule.cpp, строка 160 · function

```
UE::ChooserEditor::FChooserEditorModule::StartupModule::__anone2348c9c0602
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — []
160 Возвращает MakeShared<FCurveOverrideListCustomization>()
```

<a id="sym-124018"></a>

## UE::ChooserEditor::FChooserEditorModule::StartupModule::__anone2348c9c0702

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorModule.cpp, строка 161 · function

```
UE::ChooserEditor::FChooserEditorModule::StartupModule::__anone2348c9c0702
```

Лямбда AST · строки 161–161

```
161 Захват лямбды — []
161 Возвращает MakeShared<FPropertyAccessChainCustomization>()
```

<a id="sym-124019"></a>

## UE::ChooserEditor::FChooserEditorModule::StartupModule::__anone2348c9c0802

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorModule.cpp, строка 162 · function

```
UE::ChooserEditor::FChooserEditorModule::StartupModule::__anone2348c9c0802
```

Лямбда AST · строки 162–162

```
162 Захват лямбды — []
162 Возвращает MakeShared<FPropertyAccessChainCustomization>()
```

<a id="sym-124020"></a>

## UE::ChooserEditor::FChooserEditorModule::StartupModule::__anone2348c9c0902

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorModule.cpp, строка 163 · function

```
UE::ChooserEditor::FChooserEditorModule::StartupModule::__anone2348c9c0902
```

Лямбда AST · строки 163–163

```
163 Захват лямбды — []
163 Возвращает MakeShared<FPropertyAccessChainCustomization>()
```

<a id="sym-124021"></a>

## UE::ChooserEditor::FChooserEditorModule::StartupModule::__anone2348c9c0a02

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorModule.cpp, строка 164 · function

```
UE::ChooserEditor::FChooserEditorModule::StartupModule::__anone2348c9c0a02
```

Лямбда AST · строки 164–164

```
164 Захват лямбды — []
164 Возвращает MakeShared<FPropertyAccessChainCustomization>()
```

<a id="sym-124022"></a>

## UE::ChooserEditor::FChooserEditorModule::ShutdownModule

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorModule.cpp, строка 175 · function

```
void UE::ChooserEditor::FChooserEditorModule::ShutdownModule()
```

AST · строки 175–185

```
177 Вызывает IModularFeatures::Get().UnregisterModularFeature( IRewindDebuggerExtension::ModularFeatureName, &RewindDebuggerChooser)
178 Вызывает IModularFeatures::Get().UnregisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &GChoosersTrackCreator)
179 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &ChooserTraceModule)
180 Вызывает FChooserTableEditorCommands::Unregister()
182 Вызывает FChooserEditorStyle::Shutdown()
184 Вызывает FEnumEditorUtils::FEnumEditorManager::Get().RemoveListener(&EnumChanged)
```

<a id="sym-124023"></a>

## IMPLEMENT_MODULE

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorModule.cpp, строка 189 · prototype

```
IMPLEMENT_MODULE(UE::ChooserEditor::FChooserEditorModule,ChooserEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-124024"></a>

## UE::ChooserEditor::FEnumChangedListener::PostChange

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorModule.h, строка 20 · prototype

```
void UE::ChooserEditor::FEnumChangedListener::PostChange(const UUserDefinedEnum * Changed,FEnumEditorUtils::EEnumEditorChangeInfo ChangedType)
```

[Разбор связанной реализации](symbols-0125.md#sym-124007)

<a id="sym-124025"></a>

## UE::ChooserEditor::FEnumChangedListener::PreChange

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorModule.h, строка 21 · function

```
void UE::ChooserEditor::FEnumChangedListener::PreChange(const UUserDefinedEnum * Changed,FEnumEditorUtils::EEnumEditorChangeInfo ChangedType)
```

Границы Ctags · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-124026"></a>

## UE::ChooserEditor::FChooserEditorModule::CreateChooserTableViewModel

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorModule.h, строка 27 · prototype

```
TSharedPtr<IChooserTableViewModel> UE::ChooserEditor::FChooserEditorModule::CreateChooserTableViewModel(UChooserTable * ChooserTable)
```

[Разбор связанной реализации](symbols-0125.md#sym-124008)

<a id="sym-124027"></a>

## UE::ChooserEditor::FChooserEditorModule::CreateChooserTableView

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorModule.h, строка 28 · prototype

```
TSharedPtr<SWidget> UE::ChooserEditor::FChooserEditorModule::CreateChooserTableView(TSharedPtr<IChooserTableViewModel> ViewModel,TSharedPtr<FUICommandList> CommandList)
```

[Разбор связанной реализации](symbols-0125.md#sym-124009)

<a id="sym-124028"></a>

## UE::ChooserEditor::FChooserEditorModule::StartupModule

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorModule.h, строка 31 · prototype

```
void UE::ChooserEditor::FChooserEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0125.md#sym-124014)

<a id="sym-124029"></a>

## UE::ChooserEditor::FChooserEditorModule::ShutdownModule

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorModule.h, строка 32 · prototype

```
void UE::ChooserEditor::FChooserEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0125.md#sym-124022)

<a id="sym-124030"></a>

## UChooserEditorSettings::UChooserEditorSettings

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorSettings.cpp, строка 8 · function

```
UChooserEditorSettings::UChooserEditorSettings()
```

AST · строки 8–14

```
10 Вызывает FCoreDelegates::OnPreExit.AddLambda([]() { Get().SaveConfig(); })
```

<a id="sym-124031"></a>

## UChooserEditorSettings::UChooserEditorSettings::__anon73c5bf070102

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorSettings.cpp, строка 11 · function

```
UChooserEditorSettings::UChooserEditorSettings::__anon73c5bf070102()
```

Лямбда AST · строки 11–13

```
10 Захват лямбды — []
12 Вызывает Get().SaveConfig()
```

<a id="sym-124032"></a>

## UChooserEditorSettings::GetSectionText

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorSettings.cpp, строка 18 · function

```
FText UChooserEditorSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "Chooser", "ChooserEditorSettingsName", "Chooser Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает NSLOCTEXT("Chooser", "ChooserEditorSettingsName", "Chooser Editor")
```

<a id="sym-124033"></a>

## UChooserEditorSettings::GetSectionDescription

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorSettings.cpp, строка 23 · function

```
FText UChooserEditorSettings::GetSectionDescription() const
```

Возвращает результат NSLOCTEXT с аргументами "Chooser", "ChooserEditorSettingsDesc", "Configure options for the Chooser Plugin.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает NSLOCTEXT("Chooser", "ChooserEditorSettingsDesc", "Configure options for the Chooser Plugin.")
```

<a id="sym-124034"></a>

## UChooserEditorSettings::GetCategoryName

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorSettings.cpp, строка 30 · function

```
FName UChooserEditorSettings::GetCategoryName() const
```

AST · строки 30–33

```
32 Возвращает FName(TEXT("Plugins"))
```

<a id="sym-124035"></a>

## UChooserEditorSettings::Get

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorSettings.cpp, строка 35 · function

```
UChooserEditorSettings & UChooserEditorSettings::Get()
```

Границы Ctags с фрагментами · строки 35–41

```
37 Объявляет — UChooserEditorSettings* MutableCDO = GetMutableDefault<UChooserEditorSettings>();
38 Операция — check(MutableCDO != nullptr) return *MutableCDO
```

<a id="sym-124036"></a>

## UChooserEditorSettings::UChooserEditorSettings

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorSettings.h, строка 17 · prototype

```
UChooserEditorSettings::UChooserEditorSettings()
```

[Разбор связанной реализации](symbols-0125.md#sym-124030)

<a id="sym-124037"></a>

## UChooserEditorSettings::GetSectionText

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorSettings.h, строка 20 · prototype

```
FText UChooserEditorSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124032)

<a id="sym-124038"></a>

## UChooserEditorSettings::GetSectionDescription

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorSettings.h, строка 21 · prototype

```
FText UChooserEditorSettings::GetSectionDescription() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124033)

<a id="sym-124039"></a>

## UChooserEditorSettings::GetCategoryName

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorSettings.h, строка 24 · prototype

```
FName UChooserEditorSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124034)

<a id="sym-124040"></a>

## UChooserEditorSettings::Get

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorSettings.h, строка 31 · prototype

```
UChooserEditorSettings & UChooserEditorSettings::Get()
```

[Разбор связанной реализации](symbols-0125.md#sym-124035)

Комментарий исходника

```
Get Mutable CDO of UChooserEditorSettings
```

<a id="sym-124041"></a>

## UE::ChooserEditor::FChooserEditorStyle::FChooserEditorStyle

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorStyle.cpp, строка 15 · function

```
UE::ChooserEditor::FChooserEditorStyle::FChooserEditorStyle()
```

AST · строки 15–34

```
15 Инициализирует — : FSlateStyleSet("ChooserEditorStyle")
18 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
19 Объявляет — const FVector2D Icon24x24(24.0f, 24.0f);
21 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Chooser/Content"))
22 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT(""))
25 Вызывает Set("ChooserEditor.ChooserTableIconLarge", new IMAGE_BRUSH_SVG("ChooserIcon_24", Icon24x24))
28 Вызывает Set("ChooserEditor.ChooserTableIconSmall", new IMAGE_BRUSH_SVG("Chooser", Icon16x16))
30 Вызывает Set("ChooserEditor.FallbackIcon", new IMAGE_BRUSH_SVG("Fallback", Icon16x16))
33 Вызывает Set("ChooserEditor.NestedChooserIcon", new IMAGE_BRUSH_SVG("NestedChooser", Icon16x16))
```

<a id="sym-124042"></a>

## UE::ChooserEditor::FChooserEditorStyle::Initialize

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorStyle.cpp, строка 36 · function

```
void UE::ChooserEditor::FChooserEditorStyle::Initialize()
```

AST · строки 36–43

```
38 Если (!StyleInstance.IsValid())
40   Записывает в StyleInstance значение MakeShared<FChooserEditorStyle>()
41   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-124043"></a>

## UE::ChooserEditor::FChooserEditorStyle::Shutdown

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorStyle.cpp, строка 45 · function

```
void UE::ChooserEditor::FChooserEditorStyle::Shutdown()
```

AST · строки 45–50

```
47 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
48 Вызывает ensure(StyleInstance.IsUnique())
49 Вызывает StyleInstance.Reset()
```

<a id="sym-124044"></a>

## UE::ChooserEditor::FChooserEditorStyle::Get

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorStyle.cpp, строка 52 · function

```
const ISlateStyle & UE::ChooserEditor::FChooserEditorStyle::Get()
```

Границы Ctags · строки 52–55

```
54 Возвращает *StyleInstance
```

<a id="sym-124045"></a>

## UE::ChooserEditor::CreateAssetWidget

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.cpp, строка 31 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateAssetWidget(bool bReadOnly,UObject * TransactionObject,void * Value,UClass * ResultBaseClass,FChooserWidgetValueChanged ValueChanged)
```

AST · строки 31–62

```
33 Объявляет — FAssetChooser* DIAsset = static_cast<FAssetChooser*>(Value);
35 Объявляет — UObject* Asset = DIAsset->Asset;
37 Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
38 Вызывает AssetReferenceFilterContext.AddReferencingAssets({&TransactionObject, 1})
39 Объявляет — TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = GEditor ? GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext) : nullptr;
42 Возвращает SNew(SObjectPropertyEntryBox) .IsEnabled(!bReadOnly) .AllowedClass(ResultBaseClass ? ResultBaseClass : UObject::StaticClass()) .ObjectPath_Lambda([DIAsset](){ return DIAsset->Asset ? DIAsset->Asset.GetPath() : "";}) .bOnlyRecognizeOnDragEnter(true) .OnObjectChanged_Lambda([TransactionObject, DIAsset, ValueChanged](const FAssetData& AssetData) { const FScopedTransaction Transaction(LOCTEXT("Edit Asset", "Edit Asset")); TransactionObject->Modify(true); DIAsset->Asset = AssetData.GetAsset(); ValueChanged.ExecuteIfBound(); }) .OnShouldFilterAsset_Lambda([AssetReferenceFilter](const FAssetData& AssetData) { if (AssetReferenceFilter.IsValid()) { return !AssetReferenceFilter->PassesFilter(AssetData); } return false; })
```

<a id="sym-124046"></a>

## UE::ChooserEditor::CreateAssetWidget::__anon6775358d0102

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.cpp, строка 45 · function

```
UE::ChooserEditor::CreateAssetWidget::__anon6775358d0102()
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — [DIAsset]
45 Возвращает DIAsset->Asset ? DIAsset->Asset.GetPath() : ""
```

<a id="sym-124047"></a>

## UE::ChooserEditor::CreateAssetWidget::__anon6775358d0202

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.cpp, строка 48 · function

```
UE::ChooserEditor::CreateAssetWidget::__anon6775358d0202(const FAssetData& AssetData)
```

Лямбда AST · строки 48–53

```
47 Захват лямбды — [TransactionObject, DIAsset, ValueChanged]
49 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Edit Asset", "Edit Asset"));
50 Вызывает TransactionObject->Modify(true)
51 Записывает в DIAsset->Asset значение AssetData.GetAsset()
52 Вызывает ValueChanged.ExecuteIfBound()
```

<a id="sym-124048"></a>

## UE::ChooserEditor::CreateAssetWidget::__anon6775358d0302

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.cpp, строка 55 · function

```
UE::ChooserEditor::CreateAssetWidget::__anon6775358d0302(const FAssetData& AssetData)
```

Лямбда AST · строки 55–61

```
54 Захват лямбды — [AssetReferenceFilter]
56 Если (AssetReferenceFilter.IsValid())
58   Возвращает !AssetReferenceFilter->PassesFilter(AssetData)
60 Возвращает false
```

<a id="sym-124049"></a>

## UE::ChooserEditor::CreateSoftAssetWidget

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.cpp, строка 64 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateSoftAssetWidget(bool bReadOnly,UObject * TransactionObject,void * Value,UClass * ResultBaseClass,FChooserWidgetValueChanged ValueChanged)
```

AST · строки 64–91

```
66 Объявляет — FSoftAssetChooser* DIAsset = static_cast<FSoftAssetChooser*>(Value);
68 Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
69 Вызывает AssetReferenceFilterContext.AddReferencingAssets({&TransactionObject, 1})
70 Объявляет — TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = GEditor ? GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext) : nullptr;
72 Возвращает SNew(SObjectPropertyEntryBox) .IsEnabled(!bReadOnly) .AllowedClass(ResultBaseClass ? ResultBaseClass : UObject::StaticClass()) .ObjectPath_Lambda([DIAsset](){ return DIAsset->Asset.ToSoftObjectPath().ToString(); }) .OnObjectChanged_Lambda([TransactionObject, DIAsset, ValueChanged](const FAssetData& AssetData) { const FScopedTransaction Transaction(LOCTEXT("Edit Asset", "Edit Asset")); TransactionObject->Modify(true); DIAsset->Asset = AssetData.GetAsset(); ValueChanged.ExecuteIfBound(); }) .OnShouldFilterAsset_Lambda([AssetReferenceFilter](const FAssetData& AssetData) { if (AssetReferenceFilter.IsValid()) { return !AssetReferenceFilter->PassesFilter(AssetData); } return false; })
```

<a id="sym-124050"></a>

## UE::ChooserEditor::CreateSoftAssetWidget::__anon6775358d0402

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.cpp, строка 75 · function

```
UE::ChooserEditor::CreateSoftAssetWidget::__anon6775358d0402()
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — [DIAsset]
75 Возвращает DIAsset->Asset.ToSoftObjectPath().ToString()
```

<a id="sym-124051"></a>

## UE::ChooserEditor::CreateSoftAssetWidget::__anon6775358d0502

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.cpp, строка 77 · function

```
UE::ChooserEditor::CreateSoftAssetWidget::__anon6775358d0502(const FAssetData& AssetData)
```

Лямбда AST · строки 77–82

```
76 Захват лямбды — [TransactionObject, DIAsset, ValueChanged]
78 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Edit Asset", "Edit Asset"));
79 Вызывает TransactionObject->Modify(true)
80 Записывает в DIAsset->Asset значение AssetData.GetAsset()
81 Вызывает ValueChanged.ExecuteIfBound()
```

<a id="sym-124052"></a>

## UE::ChooserEditor::CreateSoftAssetWidget::__anon6775358d0602

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.cpp, строка 84 · function

```
UE::ChooserEditor::CreateSoftAssetWidget::__anon6775358d0602(const FAssetData& AssetData)
```

Лямбда AST · строки 84–90

```
83 Захват лямбды — [AssetReferenceFilter]
85 Если (AssetReferenceFilter.IsValid())
87   Возвращает !AssetReferenceFilter->PassesFilter(AssetData)
89 Возвращает false
```

<a id="sym-124053"></a>

## UE::ChooserEditor::CreateClassWidget

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.cpp, строка 93 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateClassWidget(bool bReadOnly,UObject * TransactionObject,void * Value,UClass * ResultBaseClass,FChooserWidgetValueChanged ValueChanged)
```

AST · строки 93–113

```
95 Объявляет — FClassChooser* ClassChooser = static_cast<FClassChooser*>(Value);
97 Объявляет — UClass* Class = ClassChooser->Class;
100 Возвращает SNew(SClassPropertyEntryBox) .IsEnabled(!bReadOnly) .MetaClass(ResultBaseClass ? ResultBaseClass : UObject::StaticClass()) .SelectedClass_Lambda([ClassChooser]() { return ClassChooser->Class; }) .OnSetClass_Lambda([TransactionObject, ClassChooser](const UClass* SelectedClass) { const FScopedTransaction Transaction(LOCTEXT("Edit Class", "Edit Class")); TransactionObject->Modify(true); ClassChooser->Class = const_cast<UClass*>(SelectedClass); })
```

<a id="sym-124054"></a>

## UE::ChooserEditor::CreateClassWidget::__anon6775358d0702

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.cpp, строка 104 · function

```
UE::ChooserEditor::CreateClassWidget::__anon6775358d0702()
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — [ClassChooser]
105 Возвращает ClassChooser->Class
```

<a id="sym-124055"></a>

## UE::ChooserEditor::CreateClassWidget::__anon6775358d0802

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.cpp, строка 108 · function

```
UE::ChooserEditor::CreateClassWidget::__anon6775358d0802(const UClass* SelectedClass)
```

Лямбда AST · строки 108–112

```
107 Захват лямбды — [TransactionObject, ClassChooser]
109 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Edit Class", "Edit Class"));
110 Вызывает TransactionObject->Modify(true)
111 Записывает в ClassChooser->Class значение const_cast<UClass*>(SelectedClass)
```

<a id="sym-124056"></a>

## UE::ChooserEditor::CreateEvaluateChooserWidget

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.cpp, строка 115 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateEvaluateChooserWidget(bool bReadOnly,UObject * TransactionObject,void * Value,UClass * ResultBaseClass,FChooserWidgetValueChanged ValueChanged)
```

AST · строки 115–160

```
117 Объявляет — FEvaluateChooser* EvaluateChooser = static_cast<FEvaluateChooser*>(Value);
119 Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
120 Вызывает AssetReferenceFilterContext.AddReferencingAssets({&TransactionObject, 1})
121 Объявляет — TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = GEditor ? GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext) : nullptr;
123 Возвращает SNew(SObjectPropertyEntryBox) .IsEnabled(!bReadOnly) .AllowedClass(UChooserTable::StaticClass()) .bOnlyRecognizeOnDragEnter(true) .ObjectPath_Lambda([EvaluateChooser](){ return EvaluateChooser->Chooser ? EvaluateChooser->Chooser.GetPath() : "";}) .OnShouldFilterAsset_Lambda([ResultBaseClass, AssetReferenceFilter](const FAssetData& InAssetData) { if (AssetReferenceFilter.IsValid()) { if (!AssetReferenceFilter->PassesFilter(InAssetData)) { // filter for assets outside the current plugin scope etc. return true; } } if (ResultBaseClass == nullptr) { return false; } if (InAssetData.IsInstanceOf(UChooserTable::StaticClass())) { if (UChooserTable* Chooser = Cast<UChooserTable>(InAssetData.GetAsset())) { UChooserTable* ContextOwner = Chooser->GetRootChooser(); return !(ContextOwner->OutputObjectType && ContextOwner->OutputObjectType->IsChildOf(ResultBaseClass)); } } return true; }) .OnObjectChanged_Lambda([TransactionObject, EvaluateChooser, ValueChanged](const FAssetData& AssetData) { const FScopedTransaction Transaction(LOCTEXT("Edit Chooser", "Edit Chooser")); TransactionObject->Modify(true); EvaluateChooser->Chooser = Cast<UChooserTable>(AssetData.GetAsset()); ValueChanged.ExecuteIfBound(); })
```

<a id="sym-124057"></a>

## UE::ChooserEditor::CreateEvaluateChooserWidget::__anon6775358d0902

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.cpp, строка 127 · function

```
UE::ChooserEditor::CreateEvaluateChooserWidget::__anon6775358d0902()
```

Лямбда AST · строки 127–127

```
127 Захват лямбды — [EvaluateChooser]
127 Возвращает EvaluateChooser->Chooser ? EvaluateChooser->Chooser.GetPath() : ""
```

<a id="sym-124058"></a>

## UE::ChooserEditor::CreateEvaluateChooserWidget::__anon6775358d0a02

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.cpp, строка 129 · function

```
UE::ChooserEditor::CreateEvaluateChooserWidget::__anon6775358d0a02(const FAssetData& InAssetData)
```

Лямбда AST · строки 129–152

```
128 Захват лямбды — [ResultBaseClass, AssetReferenceFilter]
130 Если (AssetReferenceFilter.IsValid())
132   Если (!AssetReferenceFilter->PassesFilter(InAssetData))
135     Возвращает true
139 Если (ResultBaseClass == nullptr)
141   Возвращает false
143 Если (InAssetData.IsInstanceOf(UChooserTable::StaticClass()))
145   Если (UChooserTable* Chooser = Cast<UChooserTable>(InAssetData.GetAsset()))
147     Объявляет — UChooserTable* ContextOwner = Chooser->GetRootChooser();
148     Возвращает !(ContextOwner->OutputObjectType && ContextOwner->OutputObjectType->IsChildOf(ResultBaseClass))
151 Возвращает true
```

<a id="sym-124059"></a>

## UE::ChooserEditor::CreateEvaluateChooserWidget::__anon6775358d0b02

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.cpp, строка 154 · function

```
UE::ChooserEditor::CreateEvaluateChooserWidget::__anon6775358d0b02(const FAssetData& AssetData)
```

Лямбда AST · строки 154–159

```
153 Захват лямбды — [TransactionObject, EvaluateChooser, ValueChanged]
155 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Edit Chooser", "Edit Chooser"));
156 Вызывает TransactionObject->Modify(true)
157 Записывает в EvaluateChooser->Chooser значение Cast<UChooserTable>(AssetData.GetAsset())
158 Вызывает ValueChanged.ExecuteIfBound()
```

<a id="sym-124060"></a>

## UE::ChooserEditor::CreateNestedChooserWidget

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.cpp, строка 162 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateNestedChooserWidget(bool bReadOnly,UObject * TransactionObject,void * Value,UClass * ResultBaseClass,FChooserWidgetValueChanged ValueChanged,IChooserTableWidgetInterface * ChooserWidgetInterface)
```

AST · строки 162–347

```
164 Объявляет — FNestedChooser* NestedChooser = static_cast<FNestedChooser*>(Value);
166 Объявляет — TSharedRef<SComboButton> Button = SNew(SComboButton) .ContentPadding(0) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth() [ SNew(SImage).Image(FChooserEditorStyle::Get().GetBrush("ChooserEditor.NestedChooserIcon")) ] + SHorizontalBox::Slot().FillWidth(1.0).Padding(2) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([NestedChooser]() { if (NestedChooser->Chooser) { return FText::FromString(NestedChooser->Chooser->GetName()); } else { return LOCTEXT("None", "None"); } }) ] ];
193 Вызывает Button->SetOnGetMenuContent( FOnGetContent::CreateLambda( [ Button, NestedChooser, TransactionObject]() { FMenuBuilder MenuBuilder(true, nullptr); MenuBuilder.BeginSection(NAME_None, LOCTEXT("Nested Chooser", "Nested Chooser")); { MenuBuilder.AddMenuEntry( LOCTEXT("None", "None"), LOCTEXT("NewNestedChooser_Tooltip", "Create a new Chooser Table embedded in this asset, and reference it"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([Button, NestedChooser, TransactionObject]() { const FScopedTransaction Transaction(LOCTEXT("Clear Nested Chooser", "Clear Nested Chooser")); TransactionObject->Modify(true); Button->SetIsOpen(false); NestedChooser->Chooser = nullptr; }))); MenuBuilder.AddMenuEntry( LOCTEXT("New Nested Chooser", "New Nested Chooser"), LOCTEXT("NewNestedChooser_Tooltip", "Create a new Chooser Table embedded in this asset, and reference it"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([Button, NestedChooser, TransactionObject]() { Button->SetIsOpen(false); TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(LOCTEXT("NewNestedChooserLabel", "New Chooser Name")) .OnTextCommitted_Lambda([NestedChooser, TransactionObject](FText InText, ETextCommit::Type InCommitType) { if (InCommitType == ETextCommit::OnEnter) { FSlateApplication::Get().DismissAllMenus(); FName NewChooserName = FName(InText.ToString()); UChooserTable* ParentChooser = Cast<UChooserTable>(TransactionObject); UChooserTable* RootChooser = nullptr; if (NewChooserName == NAME_None || FindObject<UObject>(TransactionObject, NewChooserName.ToString())) { NewChooserName = MakeUniqueObjectName(TransactionObject, UChooserTable::StaticClass(), NewChooserName); } UChooserTable* NewChooser = NewObject<UChooserTable>(TransactionObject, UChooserTable::StaticClass(), NewChooserName, RF_Transactional); const FScopedTransaction Transaction(LOCTEXT("Assign New Nested Chooser", "Assign New Nested Chooser")); TransactionObject->Modify(); NestedChooser->Chooser = NewChooser; if (ParentChooser) { RootChooser = ParentChooser->GetRootChooser(); } if (RootChooser) { NestedChooser->Chooser->RootChooser = RootChooser; RootChooser->Modify(); RootChooser->AddNestedObject(NestedChooser->Chooser); if (IAssetRegistry* AssetRegistry = IAssetRegistry::Get()) { // this causes the UAF workspace outliner to refresh AssetRegistry->AssetUpdateTags(RootChooser, EAssetRegistryTagsCaller::Fast); } } } }); FSlateApplication& SlateApp = FSlateApplication::Get(); SlateApp.PushMenu( SlateApp.GetInteractiveTopLevelWindows()[0], FWidgetPath(), TextEntry, SlateApp.GetCursorPos(), FPopupTransitionEffect::TypeInPopup ); }))); MenuBuilder.AddSubMenu(LOCTEXT("Select Existing", "Select Existing"), LOCTEXT("SelectExisting_Tooltip", "Select Existing Embedded UChooserTable from this asset"), FNewMenuDelegate::CreateLambda([Button, NestedChooser, TransactionObject](FMenuBuilder& SubMenuBuilder) { SubMenuBuilder.BeginSection("Existing", LOCTEXT("Existing Choosers", "Existing Choosers")); UChooserTable* OuterChooser = Cast<UChooserTable>(TransactionObject); UChooserTable* RootTable = nullptr; if (OuterChooser) { RootTable = OuterChooser->GetRootChooser(); for (UObject* Object : RootTable->NestedObjects) { if (UChooserTable* Chooser = Cast<UChooserTable>(Object)) { // exclude the main chooser if (Chooser != RootTable) { SubMenuBuilder.AddMenuEntry( FText::FromString(Chooser->GetName()), LOCTEXT("AddExistingObjectTooltip", "Add a reference to this existing Chooser Table."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([Chooser, Button, NestedChooser, TransactionObject]() { const FScopedTransaction Transaction(LOCTEXT("Set Nested Chooser", "Set Nested Chooser")); TransactionObject->Modify(true); Button->SetIsOpen(false); NestedChooser->Chooser = Chooser; }))); } } } } })); } return MenuBuilder.MakeWidget(); }) )
317 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot().FillWidth(1.0) [ Button ] + SHorizontalBox::Slot().AutoWidth() [ SNew(SButton) .Text(LOCTEXT("Edit","Edit")) .OnClicked_Lambda([NestedChooser, TransactionObject, ChooserWidgetInterface]() { if (NestedChooser->Chooser) { if (ChooserWidgetInterface) { ChooserWidgetInterface->OpenObject(NestedChooser->Chooser); } else { UObject* RootChooser = TransactionObject->GetPackage()->FindAssetInPackage(); IAssetEditorInstance* Editor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(RootChooser, false); if (Editor) { Editor->FocusWindow(NestedChooser->Chooser); } } } return FReply::Handled(); }) ]
```

<a id="sym-124061"></a>

## UE::ChooserEditor::CreateNestedChooserWidget::__anon6775358d0c02

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.cpp, строка 180 · function

```
UE::ChooserEditor::CreateNestedChooserWidget::__anon6775358d0c02()
```

Лямбда AST · строки 180–189

```
179 Захват лямбды — [NestedChooser]
181 Если (NestedChooser->Chooser)
183   Возвращает FText::FromString(NestedChooser->Chooser->GetName())
185 Иначе
187   Возвращает LOCTEXT("None", "None")
```

<a id="sym-124062"></a>

## UE::ChooserEditor::CreateNestedChooserWidget::__anon6775358d0d02

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.cpp, строка 196 · function

```
UE::ChooserEditor::CreateNestedChooserWidget::__anon6775358d0d02()
```

Лямбда AST · строки 196–314

```
195 Захват лямбды — [ Button, NestedChooser, TransactionObject]
197 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
199 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("Nested Chooser", "Nested Chooser"))
201 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("None", "None"), LOCTEXT("NewNestedChooser_Tooltip", "Create a new Chooser Table embedded in this asset, and reference it"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([Button, NestedChooser, TransactionObject]() { const FScopedTransaction Transaction(LOCTEXT("Clear Nested Chooser", "Clear Nested Chooser")); TransactionObject->Modify(true); Button->SetIsOpen(false); NestedChooser->Chooser = nullptr; })))
213 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("New Nested Chooser", "New Nested Chooser"), LOCTEXT("NewNestedChooser_Tooltip", "Create a new Chooser Table embedded in this asset, and reference it"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([Button, NestedChooser, TransactionObject]() { Button->SetIsOpen(false); TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(LOCTEXT("NewNestedChooserLabel", "New Chooser Name")) .OnTextCommitted_Lambda([NestedChooser, TransactionObject](FText InText, ETextCommit::Type InCommitType) { if (InCommitType == ETextCommit::OnEnter) { FSlateApplication::Get().DismissAllMenus(); FName NewChooserName = FName(InText.ToString()); UChooserTable* ParentChooser = Cast<UChooserTable>(TransactionObject); UChooserTable* RootChooser = nullptr; if (NewChooserName == NAME_None || FindObject<UObject>(TransactionObject, NewChooserName.ToString())) { NewChooserName = MakeUniqueObjectName(TransactionObject, UChooserTable::StaticClass(), NewChooserName); } UChooserTable* NewChooser = NewObject<UChooserTable>(TransactionObject, UChooserTable::StaticClass(), NewChooserName, RF_Transactional); const FScopedTransaction Transaction(LOCTEXT("Assign New Nested Chooser", "Assign New Nested Chooser")); TransactionObject->Modify(); NestedChooser->Chooser = NewChooser; if (ParentChooser) { RootChooser = ParentChooser->GetRootChooser(); } if (RootChooser) { NestedChooser->Chooser->RootChooser = RootChooser; RootChooser->Modify(); RootChooser->AddNestedObject(NestedChooser->Chooser); if (IAssetRegistry* AssetRegistry = IAssetRegistry::Get()) { // this causes the UAF workspace outliner to refresh AssetRegistry->AssetUpdateTags(RootChooser, EAssetRegistryTagsCaller::Fast); } } } }); FSlateApplication& SlateApp = FSlateApplication::Get(); SlateApp.PushMenu( SlateApp.GetInteractiveTopLevelWindows()[0], FWidgetPath(), TextEntry, SlateApp.GetCursorPos(), FPopupTransitionEffect::TypeInPopup ); })))
275 Вызывает MenuBuilder.AddSubMenu(LOCTEXT("Select Existing", "Select Existing"), LOCTEXT("SelectExisting_Tooltip", "Select Existing Embedded UChooserTable from this asset"), FNewMenuDelegate::CreateLambda([Button, NestedChooser, TransactionObject](FMenuBuilder& SubMenuBuilder) { SubMenuBuilder.BeginSection("Existing", LOCTEXT("Existing Choosers", "Existing Choosers")); UChooserTable* OuterChooser = Cast<UChooserTable>(TransactionObject); UChooserTable* RootTable = nullptr; if (OuterChooser) { RootTable = OuterChooser->GetRootChooser(); for (UObject* Object : RootTable->NestedObjects) { if (UChooserTable* Chooser = Cast<UChooserTable>(Object)) { // exclude the main chooser if (Chooser != RootTable) { SubMenuBuilder.AddMenuEntry( FText::FromString(Chooser->GetName()), LOCTEXT("AddExistingObjectTooltip", "Add a reference to this existing Chooser Table."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([Chooser, Button, NestedChooser, TransactionObject]() { const FScopedTransaction Transaction(LOCTEXT("Set Nested Chooser", "Set Nested Chooser")); TransactionObject->Modify(true); Button->SetIsOpen(false); NestedChooser->Chooser = Chooser; }))); } } } } }))
312 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-124063"></a>

## UE::ChooserEditor::CreateNestedChooserWidget::__anon6775358d0d02::__anon6775358d0e02

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.cpp, строка 206 · function

```
UE::ChooserEditor::CreateNestedChooserWidget::__anon6775358d0d02::__anon6775358d0e02()
```

Лямбда AST · строки 206–211

```
205 Захват лямбды — [Button, NestedChooser, TransactionObject]
207 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Clear Nested Chooser", "Clear Nested Chooser"));
208 Вызывает TransactionObject->Modify(true)
209 Вызывает Button->SetIsOpen(false)
210 Записывает в NestedChooser->Chooser значение nullptr
```

<a id="sym-124064"></a>

## UE::ChooserEditor::CreateNestedChooserWidget::__anon6775358d0d02::__anon6775358d0f02

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.cpp, строка 218 · function

```
UE::ChooserEditor::CreateNestedChooserWidget::__anon6775358d0d02::__anon6775358d0f02()
```

Лямбда AST · строки 218–273

```
217 Захват лямбды — [Button, NestedChooser, TransactionObject]
219 Вызывает Button->SetIsOpen(false)
221 Объявляет — TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(LOCTEXT("NewNestedChooserLabel", "New Chooser Name")) .OnTextCommitted_Lambda([NestedChooser, TransactionObject](FText InText, ETextCommit::Type InCommitType) { if (InCommitType == ETextCommit::OnEnter) { FSlateApplication::Get().DismissAllMenus(); FName NewChooserName = FName(InText.ToString()); UChooserTable* ParentChooser = Cast<UChooserTable>(TransactionObject); UChooserTable* RootChooser = nullptr; if (NewChooserName == NAME_None || FindObject<UObject>(TransactionObject, NewChooserName.ToString())) { NewChooserName = MakeUniqueObjectName(TransactionObject, UChooserTable::StaticClass(), NewChooserName); } UChooserTable* NewChooser = NewObject<UChooserTable>(TransactionObject, UChooserTable::StaticClass(), NewChooserName, RF_Transactional); const FScopedTransaction Transaction(LOCTEXT("Assign New Nested Chooser", "Assign New Nested Chooser")); TransactionObject->Modify(); NestedChooser->Chooser = NewChooser; if (ParentChooser) { RootChooser = ParentChooser->GetRootChooser(); } if (RootChooser) { NestedChooser->Chooser->RootChooser = RootChooser; RootChooser->Modify(); RootChooser->AddNestedObject(NestedChooser->Chooser); if (IAssetRegistry* AssetRegistry = IAssetRegistry::Get()) { // this causes the UAF workspace outliner to refresh AssetRegistry->AssetUpdateTags(RootChooser, EAssetRegistryTagsCaller::Fast); } } } });
265 Объявляет — FSlateApplication& SlateApp = FSlateApplication::Get();
266 Вызывает SlateApp.PushMenu( SlateApp.GetInteractiveTopLevelWindows()[0], FWidgetPath(), TextEntry, SlateApp.GetCursorPos(), FPopupTransitionEffect::TypeInPopup )
```

<a id="sym-124065"></a>

## UE::ChooserEditor::CreateNestedChooserWidget::__anon6775358d0d02::__anon6775358d0f02::__anon6775358d1002

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.cpp, строка 225 · function

```
UE::ChooserEditor::CreateNestedChooserWidget::__anon6775358d0d02::__anon6775358d0f02::__anon6775358d1002(FText InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 225–263

```
224 Захват лямбды — [NestedChooser, TransactionObject]
226 Если (InCommitType == ETextCommit::OnEnter)
228   Вызывает FSlateApplication::Get().DismissAllMenus()
229   Объявляет — FName NewChooserName = FName(InText.ToString());
230   Объявляет — UChooserTable* ParentChooser = Cast<UChooserTable>(TransactionObject);
231   Объявляет — UChooserTable* RootChooser = nullptr;
233   Если (NewChooserName == NAME_None || FindObject<UObject>(TransactionObject, NewChooserName.ToString()))
235     Записывает в NewChooserName значение MakeUniqueObjectName(TransactionObject, UChooserTable::StaticClass(), NewChooserName)
238   Объявляет — UChooserTable* NewChooser = NewObject<UChooserTable>(TransactionObject, UChooserTable::StaticClass(), NewChooserName, RF_Transactional);
240   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Assign New Nested Chooser", "Assign New Nested Chooser"));
242   Вызывает TransactionObject->Modify()
243   Записывает в NestedChooser->Chooser значение NewChooser
245   Если (ParentChooser)
247     Записывает в RootChooser значение ParentChooser->GetRootChooser()
250   Если (RootChooser)
252     Записывает в NestedChooser->Chooser->RootChooser значение RootChooser
253     Вызывает RootChooser->Modify()
254     Вызывает RootChooser->AddNestedObject(NestedChooser->Chooser)
256     Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
259       Вызывает AssetRegistry->AssetUpdateTags(RootChooser, EAssetRegistryTagsCaller::Fast)
```

<a id="sym-124066"></a>

## UE::ChooserEditor::CreateNestedChooserWidget::__anon6775358d0d02::__anon6775358d1102

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.cpp, строка 278 · function

```
UE::ChooserEditor::CreateNestedChooserWidget::__anon6775358d0d02::__anon6775358d1102(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 278–306

```
277 Захват лямбды — [Button, NestedChooser, TransactionObject]
279 Вызывает SubMenuBuilder.BeginSection("Existing", LOCTEXT("Existing Choosers", "Existing Choosers"))
281 Объявляет — UChooserTable* OuterChooser = Cast<UChooserTable>(TransactionObject);
282 Объявляет — UChooserTable* RootTable = nullptr;
283 Если (OuterChooser)
285   Записывает в RootTable значение OuterChooser->GetRootChooser()
287   Перебор — for (UObject* Object : RootTable->NestedObjects)
289     Если (UChooserTable* Chooser = Cast<UChooserTable>(Object))
292       Если (Chooser != RootTable)
294         Вызывает SubMenuBuilder.AddMenuEntry( FText::FromString(Chooser->GetName()), LOCTEXT("AddExistingObjectTooltip", "Add a reference to this existing Chooser Table."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([Chooser, Button, NestedChooser, TransactionObject]() { const FScopedTransaction Transaction(LOCTEXT("Set Nested Chooser", "Set Nested Chooser")); TransactionObject->Modify(true); Button->SetIsOpen(false); NestedChooser->Chooser = Chooser; })))
```

<a id="sym-124067"></a>

## UE::ChooserEditor::CreateNestedChooserWidget::__anon6775358d0d02::__anon6775358d1102::__anon6775358d1202

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.cpp, строка 296 · function

```
UE::ChooserEditor::CreateNestedChooserWidget::__anon6775358d0d02::__anon6775358d1102::__anon6775358d1202()
```

Лямбда AST · строки 296–301

```
295 Захват лямбды — [Chooser, Button, NestedChooser, TransactionObject]
297 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Set Nested Chooser", "Set Nested Chooser"));
298 Вызывает TransactionObject->Modify(true)
299 Вызывает Button->SetIsOpen(false)
300 Записывает в NestedChooser->Chooser значение Chooser
```

<a id="sym-124068"></a>

## UE::ChooserEditor::CreateNestedChooserWidget::__anon6775358d1302

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.cpp, строка 327 · function

```
UE::ChooserEditor::CreateNestedChooserWidget::__anon6775358d1302()
```

Лямбда AST · строки 327–345

```
326 Захват лямбды — [NestedChooser, TransactionObject, ChooserWidgetInterface]
328 Если (NestedChooser->Chooser)
330   Если (ChooserWidgetInterface)
332     Вызывает ChooserWidgetInterface->OpenObject(NestedChooser->Chooser)
334   Иначе
336     Объявляет — UObject* RootChooser = TransactionObject->GetPackage()->FindAssetInPackage();
337     Объявляет — IAssetEditorInstance* Editor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(RootChooser, false);
338     Если (Editor)
340       Вызывает Editor->FocusWindow(NestedChooser->Chooser)
344 Возвращает FReply::Handled()
```

<a id="sym-124069"></a>

## UE::ChooserEditor::CreateAssetWidget

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.h, строка 9 · prototype

```
TSharedRef<SWidget> UE::ChooserEditor::CreateAssetWidget(bool bReadOnly,UObject * TransactionObject,void * Value,UClass * ResultBaseClass,FChooserWidgetValueChanged ValueChanged)
```

[Разбор связанной реализации](symbols-0125.md#sym-124045)

<a id="sym-124070"></a>

## UE::ChooserEditor::CreateSoftAssetWidget

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.h, строка 10 · prototype

```
TSharedRef<SWidget> UE::ChooserEditor::CreateSoftAssetWidget(bool bReadOnly,UObject * TransactionObject,void * Value,UClass * ResultBaseClass,FChooserWidgetValueChanged ValueChanged)
```

[Разбор связанной реализации](symbols-0125.md#sym-124049)

<a id="sym-124071"></a>

## UE::ChooserEditor::CreateClassWidget

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.h, строка 11 · prototype

```
TSharedRef<SWidget> UE::ChooserEditor::CreateClassWidget(bool bReadOnly,UObject * TransactionObject,void * Value,UClass * ResultBaseClass,FChooserWidgetValueChanged ValueChanged)
```

[Разбор связанной реализации](symbols-0125.md#sym-124053)

<a id="sym-124072"></a>

## UE::ChooserEditor::CreateEvaluateChooserWidget

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.h, строка 12 · prototype

```
TSharedRef<SWidget> UE::ChooserEditor::CreateEvaluateChooserWidget(bool bReadOnly,UObject * TransactionObject,void * Value,UClass * ResultBaseClass,FChooserWidgetValueChanged ValueChanged)
```

[Разбор связанной реализации](symbols-0125.md#sym-124056)

<a id="sym-124073"></a>

## UE::ChooserEditor::CreateNestedChooserWidget

Plugins/Chooser/Source/ChooserEditor/Private/ChooserEditorWidgets.h, строка 13 · prototype

```
TSharedRef<SWidget> UE::ChooserEditor::CreateNestedChooserWidget(bool bReadOnly,UObject * TransactionObject,void * Value,UClass * ResultBaseClass,FChooserWidgetValueChanged ValueChanged,IChooserTableWidgetInterface * ChooserWidgetInterface)
```

[Разбор связанной реализации](symbols-0125.md#sym-124060)

<a id="sym-124074"></a>

## UChooserTableFactory::UChooserTableFactory

Plugins/Chooser/Source/ChooserEditor/Private/ChooserFactory.cpp, строка 20 · function

```
UChooserTableFactory::UChooserTableFactory()
```

AST · строки 20–25

```
22 Записывает в bCreateNew значение true
23 Записывает в bEditAfterNew значение true
24 Записывает в SupportedClass значение UChooserTable::StaticClass()
```

<a id="sym-124075"></a>

## UChooserTableFactory::ConfigureProperties

Plugins/Chooser/Source/ChooserEditor/Private/ChooserFactory.cpp, строка 27 · function

```
bool UChooserTableFactory::ConfigureProperties()
```

AST · строки 27–31

```
29 Объявляет — TSharedRef<SChooserCreateDialog> Dialog = SNew(SChooserCreateDialog);
30 Возвращает Dialog->ConfigureProperties(this)
```

<a id="sym-124076"></a>

## UChooserTableFactory::FactoryCreateNew

Plugins/Chooser/Source/ChooserEditor/Private/ChooserFactory.cpp, строка 33 · function

```
UObject * UChooserTableFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

AST · строки 33–52

```
35 Объявляет — UChooserTable* NewChooser = nullptr;
36 Если (ChooserInitializer.IsValid())
38   Объявляет — const FChooserInitializer& Initializer = ChooserInitializer.Get<FChooserInitializer>();
39   Объявляет — UClass* ChooserType = Initializer.OverrideClass(Class);
40   Записывает в NewChooser значение NewObject<UChooserTable>(InParent, ChooserType, Name, Flags)
41   Вызывает Initializer.InitializeSignature(NewChooser)
42   Записывает в UChooserEditorSettings::Get().DefaultCreateType значение ChooserInitializer.GetScriptStruct()->GetStructPathName().ToString()
44 Иначе
46   Записывает в NewChooser значение NewObject<UChooserTable>(InParent, Class, Name, Flags)
49 Записывает в NewChooser->Version значение UChooserTable::CurrentVersion
51 Возвращает NewChooser
```

<a id="sym-124077"></a>

## UChooserTableFactory::UChooserTableFactory

Plugins/Chooser/Source/ChooserEditor/Private/ChooserFactory.h, строка 16 · prototype

```
UChooserTableFactory::UChooserTableFactory()
```

[Разбор связанной реализации](symbols-0125.md#sym-124074)

<a id="sym-124078"></a>

## UChooserTableFactory::ConfigureProperties

Plugins/Chooser/Source/ChooserEditor/Private/ChooserFactory.h, строка 18 · prototype

```
bool UChooserTableFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0125.md#sym-124075)

<a id="sym-124079"></a>

## UChooserTableFactory::FactoryCreateNew

Plugins/Chooser/Source/ChooserEditor/Private/ChooserFactory.h, строка 19 · prototype

```
UObject * UChooserTableFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

[Разбор связанной реализации](symbols-0125.md#sym-124076)

<a id="sym-124080"></a>

## UChooserTableFactory::FactoryCreateNew

Plugins/Chooser/Source/ChooserEditor/Private/ChooserFactory.h, строка 20 · function

```
UObject * UChooserTableFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

Возвращает результат FactoryCreateNew с аргументами Class, InParent, Name, Flags, Context, Warn, NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FactoryCreateNew(Class, InParent, Name, Flags, Context, Warn, NAME_None)
```

<a id="sym-124081"></a>

## UChooserTableFactory::GetNewAssetThumbnailOverride

Plugins/Chooser/Source/ChooserEditor/Private/ChooserFactory.h, строка 24 · function

```
FName UChooserTableFactory::GetNewAssetThumbnailOverride() const
```

AST · строки 24–24

```
24 Возвращает "ChooserEditor.ChooserTableIconLarge"
```

<a id="sym-124082"></a>

## UChooserFindProperties::GetFindResultStringFromAssetData

Plugins/Chooser/Source/ChooserEditor/Private/ChooserFindProperties.cpp, строка 13 · function

```
FString UChooserFindProperties::GetFindResultStringFromAssetData(const FAssetData & InAssetData) const
```

AST · строки 13–60

```
15 Если (GetFindString().IsEmpty())
17   Возвращает FString()
20 Объявляет — auto GetMatchingPropertyNamesForAsset = [this](const FAssetData& InAssetData, TArray<FString>& OutPropertyNames) { const FString TagValue = InAssetData.GetTagValueRef<FString>(UChooserTable::PropertyNamesTag); if (!TagValue.IsEmpty()) { UE::String::ParseTokens(TagValue, *UChooserTable::PropertyTagDelimiter, [this, &OutPropertyNames](FStringView InToken) { if(GetFindWholeWord()) { if(InToken.Compare(GetFindString(), GetSearchCase()) == 0) { OutPropertyNames.Add(FString(InToken)); } } else { if(UE::String::FindFirst(InToken, GetFindString(), GetSearchCase()) != INDEX_NONE) { OutPropertyNames.Add(FString(InToken)); } } }, UE::String::EParseTokensOptions::SkipEmpty); } };
45 Объявляет — TStringBuilder<128> Builder;
46 Объявляет — TArray<FString> PropertyNames;
47 Вызывает GetMatchingPropertyNamesForAsset(InAssetData, PropertyNames)
48 Если (PropertyNames.Num() > 0)
50   Цикл — for(int32 NameIndex = 0; NameIndex < PropertyNames.Num(); ++NameIndex)
52     Вызывает Builder.Append(PropertyNames[NameIndex])
53     Если (NameIndex != PropertyNames.Num() - 1)
55       Вызывает Builder.Append(TEXT(", "))
59 Возвращает FString(Builder.ToString())
```

<a id="sym-124083"></a>

## UChooserFindProperties::GetFindResultStringFromAssetData::__anonad32741d0102

Plugins/Chooser/Source/ChooserEditor/Private/ChooserFindProperties.cpp, строка 21 · function

```
UChooserFindProperties::GetFindResultStringFromAssetData::__anonad32741d0102(const FAssetData& InAssetData, TArray<FString>& OutPropertyNames)
```

Лямбда AST · строки 21–43

```
20 Захват лямбды — [this]
22 Объявляет — const FString TagValue = InAssetData.GetTagValueRef<FString>(UChooserTable::PropertyNamesTag);
23 Если (!TagValue.IsEmpty())
25   Вызывает UE::String::ParseTokens(TagValue, *UChooserTable::PropertyTagDelimiter, [this, &OutPropertyNames](FStringView InToken) { if(GetFindWholeWord()) { if(InToken.Compare(GetFindString(), GetSearchCase()) == 0) { OutPropertyNames.Add(FString(InToken)); } } else { if(UE::String::FindFirst(InToken, GetFindString(), GetSearchCase()) != INDEX_NONE) { OutPropertyNames.Add(FString(InToken)); } } }, UE::String::EParseTokensOptions::SkipEmpty)
```

<a id="sym-124084"></a>

## UChooserFindProperties::GetFindResultStringFromAssetData::__anonad32741d0102::__anonad32741d0202

Plugins/Chooser/Source/ChooserEditor/Private/ChooserFindProperties.cpp, строка 26 · function

```
UChooserFindProperties::GetFindResultStringFromAssetData::__anonad32741d0102::__anonad32741d0202(FStringView InToken)
```

Лямбда AST · строки 26–41

```
25 Захват лямбды — [this, &OutPropertyNames]
27 Если (GetFindWholeWord())
29   Если (InToken.Compare(GetFindString(), GetSearchCase()) == 0)
31     Вызывает OutPropertyNames.Add(FString(InToken))
34 Иначе
36   Если (UE::String::FindFirst(InToken, GetFindString(), GetSearchCase()) != INDEX_NONE)
38     Вызывает OutPropertyNames.Add(FString(InToken))
```

<a id="sym-124085"></a>

## UChooserFindProperties::GetSupportedAssetTypes

Plugins/Chooser/Source/ChooserEditor/Private/ChooserFindProperties.cpp, строка 62 · function

```
TConstArrayView<UClass * > UChooserFindProperties::GetSupportedAssetTypes() const
```

AST · строки 62–66

```
64 Объявляет — static UClass* Types[] = { UChooserTable::StaticClass() };
65 Возвращает Types
```

<a id="sym-124086"></a>

## UChooserFindProperties::ShouldFilterOutAsset

Plugins/Chooser/Source/ChooserEditor/Private/ChooserFindProperties.cpp, строка 68 · function

```
bool UChooserFindProperties::ShouldFilterOutAsset(const FAssetData & InAssetData,bool & bOutIsOldAsset) const
```

AST · строки 68–94

```
70 Объявляет — FString TagValue;
71 Если (InAssetData.GetTagValue<FString>(UChooserTable::PropertyNamesTag, TagValue))
73   Записывает в bOutIsOldAsset значение false
75   Если (GetFindString().IsEmpty())
77     Возвращает true
80   Объявляет — bool bFoundMatch = false;
81   Вызывает UE::String::ParseTokens(TagValue, *UChooserTable::PropertyTagDelimiter, [this, &bFoundMatch](FStringView InToken) { if(NameMatches(InToken)) { bFoundMatch = true; } }, UE::String::EParseTokensOptions::SkipEmpty)
89   Возвращает !bFoundMatch
92 Записывает в bOutIsOldAsset значение true
93 Возвращает true
```

<a id="sym-124087"></a>

## UChooserFindProperties::ShouldFilterOutAsset::__anonad32741d0302

Plugins/Chooser/Source/ChooserEditor/Private/ChooserFindProperties.cpp, строка 82 · function

```
UChooserFindProperties::ShouldFilterOutAsset::__anonad32741d0302(FStringView InToken)
```

Лямбда AST · строки 82–87

```
81 Захват лямбды — [this, &bFoundMatch]
83 Если (NameMatches(InToken))
85   Записывает в bFoundMatch значение true
```

<a id="sym-124088"></a>

## UChooserFindProperties::ReplaceInAsset

Plugins/Chooser/Source/ChooserEditor/Private/ChooserFindProperties.cpp, строка 96 · function

```
void UChooserFindProperties::ReplaceInAsset(const FAssetData & InAssetData) const
```

AST · строки 96–114

```
98 Если (UObject* Asset = InAssetData.GetAsset())
100   Если (UChooserTable* ChooserTable = Cast<UChooserTable>(Asset))
102     Вызывает Asset->MarkPackageDirty()
104     Перебор — for(FInstancedStruct& Column : ChooserTable->ColumnsStructs)
106       Если (FChooserColumnBase* ColumnData = Column.GetMutablePtr<FChooserColumnBase>())
108         Вызывает ColumnData->GetInputValue()->ReplaceString(GetFindString(),GetSearchCase(),GetFindWholeWord(), GetReplaceString())
```

<a id="sym-124089"></a>

## UChooserFindProperties::RemoveInAsset

Plugins/Chooser/Source/ChooserEditor/Private/ChooserFindProperties.cpp, строка 116 · function

```
void UChooserFindProperties::RemoveInAsset(const FAssetData & InAssetData) const
```

AST · строки 116–151

```
118 Если (UObject* Asset = InAssetData.GetAsset())
120   Если (UChooserTable* ChooserTable = Cast<UChooserTable>(Asset))
122     Вызывает Asset->MarkPackageDirty()
124     Перебор — for(FInstancedStruct& Column : ChooserTable->ColumnsStructs)
126       Если (FChooserColumnBase* ColumnData = Column.GetMutablePtr<FChooserColumnBase>())
128         Объявляет — TStringBuilder<256> StringBuilder;
129         Вызывает ColumnData->GetInputValue()->AddSearchNames(StringBuilder)
131         Объявляет — bool bMatched = false;
133         Вызывает UE::String::ParseTokens(StringBuilder, *UChooserTable::PropertyTagDelimiter, [this, &bMatched](FStringView InToken) { if (NameMatches(InToken)) { bMatched = true; } }, UE::String::EParseTokensOptions::SkipEmpty)
141         Если (bMatched)
144           Вызывает ColumnData->SetInputType(ColumnData->GetInputType())
```

<a id="sym-124090"></a>

## UChooserFindProperties::RemoveInAsset::__anonad32741d0402

Plugins/Chooser/Source/ChooserEditor/Private/ChooserFindProperties.cpp, строка 134 · function

```
UChooserFindProperties::RemoveInAsset::__anonad32741d0402(FStringView InToken)
```

Лямбда AST · строки 134–139

```
133 Захват лямбды — [this, &bMatched]
135 Если (NameMatches(InToken))
137   Записывает в bMatched значение true
```

<a id="sym-124091"></a>

## UChooserFindProperties::GetAutoCompleteNames

Plugins/Chooser/Source/ChooserEditor/Private/ChooserFindProperties.cpp, строка 153 · function

```
void UChooserFindProperties::GetAutoCompleteNames(TArrayView<FAssetData> InAssetDatas,TSet<FString> & OutUniqueNames) const
```

AST · строки 153–166

```
155 Перебор — for (const FAssetData& AssetData : InAssetDatas)
157   Объявляет — const FString TagValue = AssetData.GetTagValueRef<FString>(UChooserTable::PropertyNamesTag);
158   Если (!TagValue.IsEmpty())
160     Вызывает UE::String::ParseTokens(TagValue, *UChooserTable::PropertyTagDelimiter, [&OutUniqueNames](FStringView InToken) { OutUniqueNames.Add(FString(InToken)); }, UE::String::EParseTokensOptions::SkipEmpty)
```

<a id="sym-124092"></a>

## UChooserFindProperties::GetAutoCompleteNames::__anonad32741d0502

Plugins/Chooser/Source/ChooserEditor/Private/ChooserFindProperties.cpp, строка 161 · function

```
UChooserFindProperties::GetAutoCompleteNames::__anonad32741d0502(FStringView InToken)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — [&OutUniqueNames]
162 Вызывает OutUniqueNames.Add(FString(InToken))
```

<a id="sym-124093"></a>

## UChooserFindProperties::GetFindResultStringFromAssetData

Plugins/Chooser/Source/ChooserEditor/Private/ChooserFindProperties.h, строка 16 · prototype

```
FString UChooserFindProperties::GetFindResultStringFromAssetData(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0125.md#sym-124082)

Комментарий исходника

```
UAnimAssetFindReplaceProcessor interface
```

<a id="sym-124094"></a>

## UChooserFindProperties::GetSupportedAssetTypes

Plugins/Chooser/Source/ChooserEditor/Private/ChooserFindProperties.h, строка 17 · prototype

```
TConstArrayView<UClass * > UChooserFindProperties::GetSupportedAssetTypes() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124085)

<a id="sym-124095"></a>

## UChooserFindProperties::ShouldFilterOutAsset

Plugins/Chooser/Source/ChooserEditor/Private/ChooserFindProperties.h, строка 18 · prototype

```
bool UChooserFindProperties::ShouldFilterOutAsset(const FAssetData & InAssetData,bool & bOutIsOldAsset) const
```

[Разбор связанной реализации](symbols-0125.md#sym-124086)

<a id="sym-124096"></a>

## UChooserFindProperties::ReplaceInAsset

Plugins/Chooser/Source/ChooserEditor/Private/ChooserFindProperties.h, строка 19 · prototype

```
void UChooserFindProperties::ReplaceInAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0125.md#sym-124088)

<a id="sym-124097"></a>

## UChooserFindProperties::RemoveInAsset

Plugins/Chooser/Source/ChooserEditor/Private/ChooserFindProperties.h, строка 20 · prototype

```
void UChooserFindProperties::RemoveInAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0125.md#sym-124089)

<a id="sym-124098"></a>

## UChooserFindProperties::GetAutoCompleteNames

Plugins/Chooser/Source/ChooserEditor/Private/ChooserFindProperties.h, строка 23 · prototype

```
void UChooserFindProperties::GetAutoCompleteNames(TArrayView<FAssetData> InAssetDatas,TSet<FString> & OutUniqueNames) const
```

[Разбор связанной реализации](symbols-0125.md#sym-124091)

Комментарий исходника

```
UAnimAssetFindReplaceProcessor_StringBase interface
```

<a id="sym-124099"></a>

## FGenericChooserInitializer::InitializeSignature

Plugins/Chooser/Source/ChooserEditor/Private/ChooserInitializer.cpp, строка 16 · function

```
void FGenericChooserInitializer::InitializeSignature(UChooserSignature * Chooser) const
```

AST · строки 16–21

```
18 Записывает в Chooser->ContextData значение ContextData
19 Записывает в Chooser->ResultType значение ResultType
20 Записывает в Chooser->OutputObjectType значение OutputObjectType
```

<a id="sym-124100"></a>

## FChooserPlayerInitializer::InitializeSignature

Plugins/Chooser/Source/ChooserEditor/Private/ChooserInitializer.cpp, строка 23 · function

```
void FChooserPlayerInitializer::InitializeSignature(UChooserSignature * Chooser) const
```

AST · строки 23–44

```
25 Вызывает Chooser->ContextData.SetNum(2)
26 Вызывает Chooser->ContextData[0].InitializeAs(FContextObjectTypeClass::StaticStruct())
27 Объявляет — FContextObjectTypeClass& ClassData = Chooser->ContextData[0].GetMutable<FContextObjectTypeClass>();
28 Если (AnimClass)
30   Записывает в ClassData.Class значение AnimClass
32 Иначе
34   Записывает в ClassData.Class значение UAnimInstance::StaticClass()
36 Записывает в ClassData.Direction значение EContextObjectDirection::ReadWrite
38 Вызывает Chooser->ContextData[1].InitializeAs(FContextObjectTypeStruct::StaticStruct())
39 Объявляет — FContextObjectTypeStruct& StructData = Chooser->ContextData[1].GetMutable<FContextObjectTypeStruct>();
40 Записывает в StructData.Struct значение FChooserPlayerSettings::StaticStruct()
41 Записывает в StructData.Direction значение EContextObjectDirection::Write
43 Записывает в Chooser->OutputObjectType значение UAnimationAsset::StaticClass()
```

<a id="sym-124101"></a>

## FNoPrimaryResultChooserInitializer::InitializeSignature

Plugins/Chooser/Source/ChooserEditor/Private/ChooserInitializer.cpp, строка 46 · function

```
void FNoPrimaryResultChooserInitializer::InitializeSignature(UChooserSignature * Chooser) const
```

AST · строки 46–53

```
48 Записывает в Chooser->ContextData значение ContextData
49 Записывает в Chooser->ResultType значение EObjectChooserResultType::NoPrimaryResult
52 Записывает в Chooser->OutputObjectType значение UClass::StaticClass()
```

<a id="sym-124102"></a>

## FChooserProvider::FChooserProvider

Plugins/Chooser/Source/ChooserEditor/Private/ChooserProvider.cpp, строка 15 · function

```
FChooserProvider::FChooserProvider(TraceServices::IAnalysisSession & InSession)
```

AST · строки 15–18

```
16 Инициализирует — : Session(InSession)
17 Пустое тело функции.
```

<a id="sym-124103"></a>

## FChooserProvider::ReadChooserEvaluationTimeline

Plugins/Chooser/Source/ChooserEditor/Private/ChooserProvider.cpp, строка 20 · function

```
bool FChooserProvider::ReadChooserEvaluationTimeline(uint64 InObjectId,TFunctionRef<void (const ChooserEvaluationTimeline &)> Callback) const
```

AST · строки 20–35

```
22 Вызывает ReadAccessCheck()
24 Объявляет — const uint32* IndexPtr = ObjectIdToChooserEvaluationTimelines.Find(InObjectId);
25 Если (IndexPtr != nullptr)
27   Если (*IndexPtr < uint32(ChooserEvaluationTimelines.Num()))
29     Вызывает Callback(*ChooserEvaluationTimelines[*IndexPtr])
30     Возвращает true
34 Возвращает false
```

<a id="sym-124104"></a>

## FChooserProvider::ReadChooserValueTimeline

Plugins/Chooser/Source/ChooserEditor/Private/ChooserProvider.cpp, строка 37 · function

```
bool FChooserProvider::ReadChooserValueTimeline(uint64 InObjectId,TFunctionRef<void (const ChooserValueTimeline &)> Callback) const
```

AST · строки 37–52

```
39 Вызывает ReadAccessCheck()
41 Объявляет — const uint32* IndexPtr = ObjectIdToChooserEvaluationTimelines.Find(InObjectId);
42 Если (IndexPtr != nullptr)
44   Если (*IndexPtr < uint32(ChooserEvaluationTimelines.Num()))
46     Вызывает Callback(*ChooserValueTimelines[*IndexPtr])
47     Возвращает true
51 Возвращает false
```

<a id="sym-124105"></a>

## FChooserProvider::EnumerateChooserEvaluationTimelines

Plugins/Chooser/Source/ChooserEditor/Private/ChooserProvider.cpp, строка 54 · function

```
void FChooserProvider::EnumerateChooserEvaluationTimelines(TFunctionRef<void (uint64 OwnerId,const ChooserEvaluationTimeline &)> Callback) const
```

AST · строки 54–65

```
56 Вызывает ReadAccessCheck()
58 Перебор — for (TTuple<uint64, uint32> Entry : ObjectIdToChooserEvaluationTimelines)
60   Если (ChooserEvaluationTimelines.IsValidIndex(Entry.Value))
62     Вызывает Callback(Entry.Key, *ChooserEvaluationTimelines[Entry.Value])
```

<a id="sym-124106"></a>

## FChooserProvider::GetTimelineIndex

Plugins/Chooser/Source/ChooserEditor/Private/ChooserProvider.cpp, строка 67 · function

```
uint32 FChooserProvider::GetTimelineIndex(uint64 InObjectId)
```

AST · строки 67–83

```
69 Объявляет — TSharedPtr<TraceServices::TPointTimeline<FChooserEvaluationData>> Timeline;
70 Объявляет — uint32* IndexPtr = ObjectIdToChooserEvaluationTimelines.Find(InObjectId);
71 Если (IndexPtr != nullptr)
73   Возвращает *IndexPtr
75 Иначе
77   Объявляет — uint32 Index = ChooserEvaluationTimelines.Num();
78   Вызывает ObjectIdToChooserEvaluationTimelines.Add(InObjectId, ChooserEvaluationTimelines.Num())
79   Вызывает ChooserEvaluationTimelines.Add( MakeShared<TraceServices::TPointTimeline<FChooserEvaluationData>>(Session.GetLinearAllocator()))
80   Вызывает ChooserValueTimelines.Add(MakeShared<TraceServices::TPointTimeline<FChooserValueData>>(Session.GetLinearAllocator()))
81   Возвращает Index
```

<a id="sym-124107"></a>

## FChooserProvider::AppendChooserEvaluation

Plugins/Chooser/Source/ChooserEditor/Private/ChooserProvider.cpp, строка 85 · function

```
void FChooserProvider::AppendChooserEvaluation(uint64 InChooserId,uint64 InObjectId,TArrayView<const int32> InSelectedIndices,double InRecordingTime)
```

AST · строки 85–91

```
87 Вызывает EditAccessCheck()
89 Объявляет — TSharedPtr<TraceServices::TPointTimeline<FChooserEvaluationData>> Timeline = ChooserEvaluationTimelines[GetTimelineIndex(InObjectId)];
90 Вызывает Timeline->AppendEvent(InRecordingTime, { InChooserId, TArray<int32>(InSelectedIndices) })
```

<a id="sym-124108"></a>

## FChooserProvider::FChooserProvider

Plugins/Chooser/Source/ChooserEditor/Private/ChooserProvider.h, строка 41 · prototype

```
FChooserProvider::FChooserProvider(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0125.md#sym-124102)

<a id="sym-124109"></a>

## FChooserProvider::BeginRead

Plugins/Chooser/Source/ChooserEditor/Private/ChooserProvider.h, строка 44 · function

```
void FChooserProvider::BeginRead() const
```

Передаёт управление Lock.BeginRead с аргументами TraceServices::GChooserProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает Lock.BeginRead(TraceServices::GChooserProviderLockState)
```

<a id="sym-124110"></a>

## FChooserProvider::EndRead

Plugins/Chooser/Source/ChooserEditor/Private/ChooserProvider.h, строка 49 · function

```
void FChooserProvider::EndRead() const
```

Передаёт управление Lock.EndRead с аргументами TraceServices::GChooserProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает Lock.EndRead(TraceServices::GChooserProviderLockState)
```

<a id="sym-124111"></a>

## FChooserProvider::ReadAccessCheck

Plugins/Chooser/Source/ChooserEditor/Private/ChooserProvider.h, строка 54 · function

```
void FChooserProvider::ReadAccessCheck() const
```

Передаёт управление Lock.ReadAccessCheck с аргументами TraceServices::GChooserProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает Lock.ReadAccessCheck(TraceServices::GChooserProviderLockState)
```

<a id="sym-124112"></a>

## FChooserProvider::BeginEdit

Plugins/Chooser/Source/ChooserEditor/Private/ChooserProvider.h, строка 60 · function

```
void FChooserProvider::BeginEdit() const
```

Передаёт управление Lock.BeginWrite с аргументами TraceServices::GChooserProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает Lock.BeginWrite(TraceServices::GChooserProviderLockState)
```

<a id="sym-124113"></a>

## FChooserProvider::EndEdit

Plugins/Chooser/Source/ChooserEditor/Private/ChooserProvider.h, строка 65 · function

```
void FChooserProvider::EndEdit() const
```

Передаёт управление Lock.EndWrite с аргументами TraceServices::GChooserProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает Lock.EndWrite(TraceServices::GChooserProviderLockState)
```

<a id="sym-124114"></a>

## FChooserProvider::EditAccessCheck

Plugins/Chooser/Source/ChooserEditor/Private/ChooserProvider.h, строка 70 · function

```
void FChooserProvider::EditAccessCheck() const
```

Передаёт управление Lock.WriteAccessCheck с аргументами TraceServices::GChooserProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает Lock.WriteAccessCheck(TraceServices::GChooserProviderLockState)
```

<a id="sym-124115"></a>

## FChooserProvider::ReadChooserEvaluationTimeline

Plugins/Chooser/Source/ChooserEditor/Private/ChooserProvider.h, строка 75 · prototype

```
bool FChooserProvider::ReadChooserEvaluationTimeline(uint64 InObjectId,TFunctionRef<void (const ChooserEvaluationTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0125.md#sym-124103)

<a id="sym-124116"></a>

## FChooserProvider::ReadChooserValueTimeline

Plugins/Chooser/Source/ChooserEditor/Private/ChooserProvider.h, строка 76 · prototype

```
bool FChooserProvider::ReadChooserValueTimeline(uint64 InObjectId,TFunctionRef<void (const ChooserValueTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0125.md#sym-124104)

<a id="sym-124117"></a>

## FChooserProvider::EnumerateChooserEvaluationTimelines

Plugins/Chooser/Source/ChooserEditor/Private/ChooserProvider.h, строка 77 · prototype

```
void FChooserProvider::EnumerateChooserEvaluationTimelines(TFunctionRef<void (uint64 OwnerId,const ChooserEvaluationTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0125.md#sym-124105)

<a id="sym-124118"></a>

## FChooserProvider::AppendChooserEvaluation

Plugins/Chooser/Source/ChooserEditor/Private/ChooserProvider.h, строка 81 · prototype

```
void FChooserProvider::AppendChooserEvaluation(uint64 InObjectId,uint64 InChooser,TArrayView<const int32> InSelectedIndices,double InRecordingTime)
```

[Разбор связанной реализации](symbols-0125.md#sym-124107)

<a id="sym-124119"></a>

## FChooserProvider::AppendChooserValue

Plugins/Chooser/Source/ChooserEditor/Private/ChooserProvider.h, строка 83 · function

```
void FChooserProvider::AppendChooserValue(uint64 InChooserId,uint64 InObjectId,double InRecordingTime,const FName & Key,TArrayView<const uint8> SerializedValue)
```

AST · строки 83–93

```
85 Вызывает EditAccessCheck()
87 Объявляет — TSharedPtr<TraceServices::TPointTimeline<FChooserValueData>> Timeline = ChooserValueTimelines[GetTimelineIndex(InObjectId)];
88 Объявляет — FChooserValueData EventData;
89 Записывает в EventData.ChooserId значение InChooserId
90 Записывает в EventData.Key значение Key
91 Записывает в EventData.Value значение SerializedValue
92 Вызывает Timeline->AppendEvent(InRecordingTime, EventData)
```

<a id="sym-124120"></a>

## FChooserProvider::GetTimelineIndex

Plugins/Chooser/Source/ChooserEditor/Private/ChooserProvider.h, строка 96 · prototype

```
uint32 FChooserProvider::GetTimelineIndex(uint64 ObjectId)
```

[Разбор связанной реализации](symbols-0125.md#sym-124106)

<a id="sym-124121"></a>

## UChooserSignatureFactory::UChooserSignatureFactory

Plugins/Chooser/Source/ChooserEditor/Private/ChooserSignatureFactory.cpp, строка 20 · function

```
UChooserSignatureFactory::UChooserSignatureFactory()
```

AST · строки 20–25

```
22 Записывает в bCreateNew значение true
23 Записывает в bEditAfterNew значение true
24 Записывает в SupportedClass значение UChooserSignature::StaticClass()
```

<a id="sym-124122"></a>

## UChooserSignatureFactory::ConfigureProperties

Plugins/Chooser/Source/ChooserEditor/Private/ChooserSignatureFactory.cpp, строка 27 · function

```
bool UChooserSignatureFactory::ConfigureProperties()
```

AST · строки 27–31

```
29 Объявляет — TSharedRef<SChooserCreateDialog> Dialog = SNew(SChooserCreateDialog);
30 Возвращает Dialog->ConfigureProperties(this)
```

<a id="sym-124123"></a>

## UChooserSignatureFactory::FactoryCreateNew

Plugins/Chooser/Source/ChooserEditor/Private/ChooserSignatureFactory.cpp, строка 33 · function

```
UObject * UChooserSignatureFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

AST · строки 33–42

```
35 Объявляет — UChooserSignature* NewChooserSignature = NewObject<UChooserSignature>(InParent, Class, Name, Flags);
36 Если (ChooserInitializer.IsValid())
38   Вызывает ChooserInitializer.Get<FChooserInitializer>().InitializeSignature(NewChooserSignature)
39   Записывает в UChooserEditorSettings::Get().DefaultCreateType значение ChooserInitializer.GetScriptStruct()->GetStructPathName().ToString()
41 Возвращает NewChooserSignature
```

<a id="sym-124124"></a>

## UChooserSignatureFactory::UChooserSignatureFactory

Plugins/Chooser/Source/ChooserEditor/Private/ChooserSignatureFactory.h, строка 17 · prototype

```
UChooserSignatureFactory::UChooserSignatureFactory()
```

[Разбор связанной реализации](symbols-0125.md#sym-124121)

<a id="sym-124125"></a>

## UChooserSignatureFactory::ConfigureProperties

Plugins/Chooser/Source/ChooserEditor/Private/ChooserSignatureFactory.h, строка 19 · prototype

```
bool UChooserSignatureFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0125.md#sym-124122)

<a id="sym-124126"></a>

## UChooserSignatureFactory::FactoryCreateNew

Plugins/Chooser/Source/ChooserEditor/Private/ChooserSignatureFactory.h, строка 20 · prototype

```
UObject * UChooserSignatureFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

[Разбор связанной реализации](symbols-0125.md#sym-124123)

<a id="sym-124127"></a>

## UChooserSignatureFactory::FactoryCreateNew

Plugins/Chooser/Source/ChooserEditor/Private/ChooserSignatureFactory.h, строка 21 · function

```
UObject * UChooserSignatureFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

Возвращает результат FactoryCreateNew с аргументами Class, InParent, Name, Flags, Context, Warn, NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает FactoryCreateNew(Class, InParent, Name, Flags, Context, Warn, NAME_None)
```

<a id="sym-124128"></a>

## UChooserSignatureFactory::GetNewAssetThumbnailOverride

Plugins/Chooser/Source/ChooserEditor/Private/ChooserSignatureFactory.h, строка 25 · function

```
FName UChooserSignatureFactory::GetNewAssetThumbnailOverride() const
```

AST · строки 25–25

```
25 Возвращает "ChooserEditor.ChooserTableIconLarge"
```

<a id="sym-124129"></a>

## UE::ChooserEditor::FChooserTableEditor::RegisterTabSpawners

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 69 · function

```
void UE::ChooserEditor::FChooserTableEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 69–95

```
71 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_ChooserTableEditor", "Chooser Table Editor"))
73 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
75 Вызывает InTabManager->RegisterTabSpawner( PropertiesTabId, FOnSpawnTab::CreateSP(this, &FChooserTableEditor::SpawnPropertiesTab) ) .SetDisplayName( LOCTEXT("PropertiesTab", "Details") ) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon("EditorStyle", "LevelEditor.Tabs.Details"))
80 Вызывает InTabManager->RegisterTabSpawner( TableTabId, FOnSpawnTab::CreateSP(this, &FChooserTableEditor::SpawnTableTab) ) .SetDisplayName( LOCTEXT("TableTab", "Chooser Table") ) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon("ChooserEditorStyle", "ChooserEditor.ChooserTableIconSmall"))
85 Вызывает InTabManager->RegisterTabSpawner( NestedTablesTreeTabId, FOnSpawnTab::CreateSP(this, &FChooserTableEditor::SpawnNestedTablesTreeTab) ) .SetDisplayName( LOCTEXT("NestedTablesTab", "Nested Choosers") ) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon("ChooserEditorStyle", "ChooserEditor.ChooserTableIconSmall"))
91 Вызывает InTabManager->RegisterTabSpawner( FindReplaceTabId, FOnSpawnTab::CreateSP(this, &FChooserTableEditor::SpawnFindReplaceTab) ) .SetDisplayName( LOCTEXT("FindReplaceTab", "Find/Replace") ) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Find"))
```

<a id="sym-124130"></a>

## UE::ChooserEditor::FChooserTableEditor::UnregisterTabSpawners

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 97 · function

```
void UE::ChooserEditor::FChooserTableEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 97–104

```
99 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
101 Вызывает InTabManager->UnregisterTabSpawner( TableTabId )
102 Вызывает InTabManager->UnregisterTabSpawner( PropertiesTabId )
103 Вызывает InTabManager->UnregisterTabSpawner( FindReplaceTabId )
```

<a id="sym-124131"></a>

## UE::ChooserEditor::FChooserTableEditor::FChooserTableEditor

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 108 · function

```
UE::ChooserEditor::FChooserTableEditor::FChooserTableEditor()
```

AST · строки 108–110

```
109 Пустое тело функции.
```

<a id="sym-124132"></a>

## UE::ChooserEditor::FChooserTableEditor::~FChooserTableEditor

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 112 · function

```
UE::ChooserEditor::FChooserTableEditor::~FChooserTableEditor()
```

Передаёт управление FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
```

<a id="sym-124133"></a>

## UE::ChooserEditor::FChooserTableEditor::GetEditorName

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 121 · function

```
FName UE::ChooserEditor::FChooserTableEditor::GetEditorName() const
```

AST · строки 121–124

```
123 Возвращает EditorName
```

<a id="sym-124134"></a>

## UE::ChooserEditor::FChooserTableEditor::GetRootChooser

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 128 · function

```
UChooserTable * UE::ChooserEditor::FChooserTableEditor::GetRootChooser()
```

Возвращает результат ViewModel->GetRootChooser без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает ViewModel->GetRootChooser()
```

<a id="sym-124135"></a>

## UE::ChooserEditor::FChooserTableEditor::RegisterMenus

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 133 · function

```
void UE::ChooserEditor::FChooserTableEditor::RegisterMenus()
```

AST · строки 133–165

```
135 Вызывает ViewModel->RegisterMenus(GetToolkitCommands())
137 Операция — struct Local { static void FillEditMenu(FMenuBuilder& MenuBuilder) { MenuBuilder.BeginSection("ChooserEditing", LOCTEXT("Chooser Table Editing", "Chooser Table")); { MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy, NAME_None); MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut, NAME_None); MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste, NAME_None); MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate, NAME_None, LOCTEXT("Duplicate Selection", "Duplicate Selection")); MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete, NAME_None, LOCTEXT("Delete Selection", "Delete Selection")); MenuBuilder.AddMenuEntry(FChooserTableEditorCommands::Get().Disable, NAME_None, LOCTEXT("Disable Selection", "Disable Selection")); MenuBuilder.AddMenuEntry(FChooserTableEditorCommands::Get().RemoveDisabledData, NAME_None); } MenuBuilder.EndSection(); } }
155 Объявляет — TSharedPtr<FExtender> MenuExtender = MakeShareable(new FExtender);
158 Вызывает MenuExtender->AddMenuExtension( "EditHistory", EExtensionHook::After, GetToolkitCommands(), FMenuExtensionDelegate::CreateStatic(&Local::FillEditMenu))
164 Вызывает AddMenuExtender(MenuExtender)
```

<a id="sym-124136"></a>

## UE::ChooserEditor::FChooserTableEditor::RegisterMenus::Local::FillEditMenu

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 139 · function

```
void UE::ChooserEditor::FChooserTableEditor::RegisterMenus::Local::FillEditMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 139–152

```
141 Вызывает MenuBuilder.BeginSection("ChooserEditing", LOCTEXT("Chooser Table Editing", "Chooser Table"))
143 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy, NAME_None)
144 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut, NAME_None)
145 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste, NAME_None)
146 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate, NAME_None, LOCTEXT("Duplicate Selection", "Duplicate Selection"))
147 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete, NAME_None, LOCTEXT("Delete Selection", "Delete Selection"))
148 Вызывает MenuBuilder.AddMenuEntry(FChooserTableEditorCommands::Get().Disable, NAME_None, LOCTEXT("Disable Selection", "Disable Selection"))
149 Вызывает MenuBuilder.AddMenuEntry(FChooserTableEditorCommands::Get().RemoveDisabledData, NAME_None)
151 Вызывает MenuBuilder.EndSection()
```

<a id="sym-124137"></a>

## UE::ChooserEditor::FChooserTableEditor::InitToolMenuContext

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 167 · function

```
void UE::ChooserEditor::FChooserTableEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

AST · строки 167–175

```
169 Вызывает FAssetEditorToolkit::InitToolMenuContext(MenuContext)
170 Объявляет — UChooserEditorToolMenuContext* Context = NewObject<UChooserEditorToolMenuContext>();
171 Записывает в Context->ViewModel значение ViewModel
172 Вызывает MenuContext.AddObject(Context)
174 Вызывает MenuContext.AppendCommandList(ToolkitCommands)
```

<a id="sym-124138"></a>

## UE::ChooserEditor::FChooserTableEditor::SaveAsset_Execute

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 177 · function

```
void UE::ChooserEditor::FChooserTableEditor::SaveAsset_Execute()
```

AST · строки 177–181

```
179 Вызывает ViewModel->AutoPopulateAll()
180 Вызывает FAssetEditorToolkit::SaveAsset_Execute()
```

<a id="sym-124139"></a>

## UE::ChooserEditor::FChooserTableEditor::InitEditor

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 183 · function

```
void UE::ChooserEditor::FChooserTableEditor::InitEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,const TArray<UObject * > & ObjectsToEdit,FGetDetailsViewObjects GetDetailsViewObjects)
```

AST · строки 183–283

```
185 Объявляет — UChooserTable* Chooser = Cast<UChooserTable>(ObjectsToEdit[0]);
187 Записывает в ViewModel значение MakeShared<FChooserTableViewModel>(Chooser)
188 Вызывает ViewModel->SetOpenObjectDelegate(FOpenObject::CreateLambda([this](UObject* Object) { if (UChooserTable* Chooser = Cast<UChooserTable>(Object)) { SetChooserTableToEdit(Chooser); } }))
196 Вызывает History.Reserve(HistorySize)
198 Записывает в BreadcrumbTrail значение SNew(SBreadcrumbTrail<UChooserTable*>) .ButtonStyle(FAppStyle::Get(), "GraphBreadcrumbButton") .TextStyle(FAppStyle::Get(), "GraphBreadcrumbButtonText") .ButtonContentPadding( FMargin(4.f, 2.f) ) .DelimiterImage( FAppStyle::GetBrush("BreadcrumbTrail.Delimiter") ) .OnCrumbPushed_Lambda([this](UChooserTable* Table) { ViewModel->SetChooser(BreadcrumbTrail->PeekCrumb()); }) .OnCrumbClicked_Lambda([this](UChooserTable* Table) { AddHistory(); ViewModel->SetChooser(BreadcrumbTrail->PeekCrumb()); }) .GetCrumbMenuContent_Lambda([this](UChooserTable* Item) { return MakeChoosersMenu(Item); })
218 Вызывает BreadcrumbTrail->PushCrumb(FText::FromString(Chooser->GetName()), Chooser)
219 Вызывает AddHistory()
221 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddSP(this, &FChooserTableEditor::OnObjectsReplaced)
223 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
224 Объявляет — FDetailsViewArgs DetailsViewArgs;
225 Записывает в DetailsViewArgs.NotifyHook значение ViewModel.Get()
226 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
227 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView( DetailsViewArgs )
229 Вызывает ViewModel->SetShowDetailsDelegate(FShowDetails::CreateLambda([DetailsViewWeakPtr = DetailsView.ToWeakPtr()](const TArray<UObject*>& Objects) { if (TSharedPtr<IDetailsView> Details = DetailsViewWeakPtr.Pin()) { Details->SetObjects(Objects, true); } }))
237 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout( "Standalone_ChooserTableEditor_Layout_v1.6" ) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) ->AddTab( TableTabId, ETabState::OpenedTab ) ) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.3f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab( PropertiesTabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab( NestedTablesTreeTabId, ETabState::OpenedTab ) ) ) ) );
270 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
271 Объявляет — const bool bCreateDefaultToolbar = true;
272 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, FChooserTableEditor::ChooserEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, ObjectsToEdit )
274 Вызывает ViewModel->RegisterMenus(GetToolkitCommands())
276 Вызывает RegenerateMenusAndToolbars()
278 Вызывает ViewModel->SelectRootProperties()
279 Вызывает SetChooserTableToEdit(Chooser)
281 Объявляет — FAnimAssetFindReplaceConfig FindReplaceConfig;
282 Записывает в FindReplaceConfig.InitialProcessorClass значение UChooserFindProperties::StaticClass()
```

<a id="sym-124140"></a>

## UE::ChooserEditor::FChooserTableEditor::InitEditor::__anon82d5029e0102

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 189 · function

```
UE::ChooserEditor::FChooserTableEditor::InitEditor::__anon82d5029e0102(UObject* Object)
```

Лямбда AST · строки 189–194

```
188 Захват лямбды — [this]
190 Если (UChooserTable* Chooser = Cast<UChooserTable>(Object))
192   Вызывает SetChooserTableToEdit(Chooser)
```

<a id="sym-124141"></a>

## UE::ChooserEditor::FChooserTableEditor::InitEditor::__anon82d5029e0202

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 204 · function

```
UE::ChooserEditor::FChooserTableEditor::InitEditor::__anon82d5029e0202(UChooserTable* Table)
```

Лямбда AST · строки 204–206

```
203 Захват лямбды — [this]
205 Вызывает ViewModel->SetChooser(BreadcrumbTrail->PeekCrumb())
```

<a id="sym-124142"></a>

## UE::ChooserEditor::FChooserTableEditor::InitEditor::__anon82d5029e0302

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 208 · function

```
UE::ChooserEditor::FChooserTableEditor::InitEditor::__anon82d5029e0302(UChooserTable* Table)
```

Лямбда AST · строки 208–211

```
207 Захват лямбды — [this]
209 Вызывает AddHistory()
210 Вызывает ViewModel->SetChooser(BreadcrumbTrail->PeekCrumb())
```

<a id="sym-124143"></a>

## UE::ChooserEditor::FChooserTableEditor::InitEditor::__anon82d5029e0402

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 213 · function

```
UE::ChooserEditor::FChooserTableEditor::InitEditor::__anon82d5029e0402(UChooserTable* Item)
```

Лямбда AST · строки 213–215

```
212 Захват лямбды — [this]
214 Возвращает MakeChoosersMenu(Item)
```

<a id="sym-124144"></a>

## UE::ChooserEditor::FChooserTableEditor::InitEditor::__anon82d5029e0502

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 230 · function

```
UE::ChooserEditor::FChooserTableEditor::InitEditor::__anon82d5029e0502(const TArray<UObject*>& Objects)
```

Лямбда AST · строки 230–235

```
229 Захват лямбды — [DetailsViewWeakPtr = DetailsView.ToWeakPtr()]
231 Если (TSharedPtr<IDetailsView> Details = DetailsViewWeakPtr.Pin())
233   Вызывает Details->SetObjects(Objects, true)
```

<a id="sym-124145"></a>

## UE::ChooserEditor::FChooserTableEditor::FocusWindow

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 285 · function

```
void UE::ChooserEditor::FChooserTableEditor::FocusWindow(UObject * ObjectToFocusOn)
```

AST · строки 285–292

```
287 Если (UChooserTable* Chooser = Cast<UChooserTable>(ObjectToFocusOn))
289   Вызывает SetChooserTableToEdit(Chooser)
291 Вызывает FAssetEditorToolkit::FocusWindow(ObjectToFocusOn)
```

<a id="sym-124146"></a>

## UE::ChooserEditor::FChooserTableEditor::GetToolkitFName

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 294 · function

```
FName UE::ChooserEditor::FChooserTableEditor::GetToolkitFName() const
```

AST · строки 294–297

```
296 Возвращает ToolkitFName
```

<a id="sym-124147"></a>

## UE::ChooserEditor::FChooserTableEditor::GetBaseToolkitName

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 299 · function

```
FText UE::ChooserEditor::FChooserTableEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Chooser Table Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–302

```
301 Возвращает LOCTEXT("AppLabel", "Chooser Table Editor")
```

<a id="sym-124148"></a>

## UE::ChooserEditor::FChooserTableEditor::RefreshNestedObjectTree

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 304 · function

```
void UE::ChooserEditor::FChooserTableEditor::RefreshNestedObjectTree()
```

AST · строки 304–310

```
306 Если (NestedChooserTree.IsValid())
308   Вызывает NestedChooserTree->RefreshAll()
```

<a id="sym-124149"></a>

## UE::ChooserEditor::FChooserTableEditor::GetToolkitName

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 312 · function

```
FText UE::ChooserEditor::FChooserTableEditor::GetToolkitName() const
```

AST · строки 312–316

```
314 Вызывает check( ViewModel->GetRootChooser() )
315 Возвращает FText::FromString(ViewModel->GetRootChooser()->GetName())
```

<a id="sym-124150"></a>

## UE::ChooserEditor::FChooserTableEditor::GetToolkitToolTipText

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 318 · function

```
FText UE::ChooserEditor::FChooserTableEditor::GetToolkitToolTipText() const
```

AST · строки 318–322

```
320 Вызывает check( ViewModel->GetRootChooser() )
321 Возвращает FAssetEditorToolkit::GetToolTipTextForObject(ViewModel->GetRootChooser())
```

<a id="sym-124151"></a>

## UE::ChooserEditor::FChooserTableEditor::GetWorldCentricTabColorScale

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 324 · function

```
FLinearColor UE::ChooserEditor::FChooserTableEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами  0.5f, 0.0f, 0.0f, 0.5f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–327

```
326 Возвращает FLinearColor( 0.5f, 0.0f, 0.0f, 0.5f )
```

<a id="sym-124152"></a>

## UE::ChooserEditor::FChooserTableEditor::SetPropertyVisibilityDelegate

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 329 · function

```
void UE::ChooserEditor::FChooserTableEditor::SetPropertyVisibilityDelegate(FIsPropertyVisible InVisibilityDelegate)
```

AST · строки 329–333

```
331 Вызывает DetailsView->SetIsPropertyVisibleDelegate(InVisibilityDelegate)
332 Вызывает DetailsView->ForceRefresh()
```

<a id="sym-124153"></a>

## UE::ChooserEditor::FChooserTableEditor::SetPropertyEditingEnabledDelegate

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 335 · function

```
void UE::ChooserEditor::FChooserTableEditor::SetPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled InPropertyEditingDelegate)
```

AST · строки 335–339

```
337 Вызывает DetailsView->SetIsPropertyEditingEnabledDelegate(InPropertyEditingDelegate)
338 Вызывает DetailsView->ForceRefresh()
```

<a id="sym-124154"></a>

## UE::ChooserEditor::FChooserTableEditor::SpawnPropertiesTab

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 342 · function

```
TSharedRef<SDockTab> UE::ChooserEditor::FChooserTableEditor::SpawnPropertiesTab(const FSpawnTabArgs & Args)
```

AST · строки 342–353

```
344 Вызывает check( Args.GetTabId() == PropertiesTabId )
346 Возвращает SNew(SDockTab) .Label( LOCTEXT("GenericDetailsTitle", "Details") ) .TabColorScale( GetTabColorScale() ) .OnCanCloseTab_Lambda([]() { return false; }) [ DetailsView.ToSharedRef() ]
```

<a id="sym-124155"></a>

## UE::ChooserEditor::FChooserTableEditor::SpawnPropertiesTab::__anon82d5029e0602

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 349 · function

```
UE::ChooserEditor::FChooserTableEditor::SpawnPropertiesTab::__anon82d5029e0602()
```

Лямбда AST · строки 349–349

```
349 Захват лямбды — []
349 Возвращает false
```

<a id="sym-124156"></a>

## UE::ChooserEditor::FChooserTableEditor::SpawnFindReplaceTab

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 355 · function

```
TSharedRef<SDockTab> UE::ChooserEditor::FChooserTableEditor::SpawnFindReplaceTab(const FSpawnTabArgs & Args)
```

AST · строки 355–368

```
357 Вызывает check( Args.GetTabId() == FindReplaceTabId )
359 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
360 Объявляет — FAnimAssetFindReplaceConfig Config;
361 Записывает в Config.InitialProcessorClass значение UChooserFindProperties::StaticClass()
362 Возвращает SNew(SDockTab) .Label( LOCTEXT("FindReplaceTitle", "Find/Replace") ) .TabColorScale( GetTabColorScale() ) [ PersonaModule.CreateFindReplaceWidget(Config) ]
```

<a id="sym-124157"></a>

## UE::ChooserEditor::FChooserTableEditor::SpawnNestedTablesTreeTab

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 370 · function

```
TSharedRef<SDockTab> UE::ChooserEditor::FChooserTableEditor::SpawnNestedTablesTreeTab(const FSpawnTabArgs & Args)
```

AST · строки 370–379

```
372 Вызывает check( Args.GetTabId() == NestedTablesTreeTabId )
374 Возвращает SNew(SDockTab) .Label( LOCTEXT("NestedChooserTreeTitle", "Nested Choosers") ) [ SAssignNew(NestedChooserTree, SNestedChooserTree).ChooserEditor(this) ]
```

<a id="sym-124158"></a>

## UE::ChooserEditor::FChooserTableEditor::SpawnTableTab

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 381 · function

```
TSharedRef<SDockTab> UE::ChooserEditor::FChooserTableEditor::SpawnTableTab(const FSpawnTabArgs & Args)
```

AST · строки 381–461

```
383 Вызывает check( Args.GetTabId() == TableTabId )
385 Объявляет — UChooserTable* Chooser = ViewModel->GetChooser();
387 Объявляет — TSharedRef<SWidget> ChooserTableView = SNew(SChooserTableWidget) .Commands(GetToolkitCommands()) .ViewModel(ViewModel);
391 Вызывает ViewModel->RefreshAll()
393 Объявляет — TSharedRef<SComboButton> EditChooserTableButton = SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "GraphBreadcrumbButton");
396 Вызывает EditChooserTableButton->SetOnGetMenuContent( FOnGetContent::CreateLambda( [this]() { return MakeChoosersMenu(ViewModel->GetRootChooser()->GetPackage()); }) )
404 Возвращает SNew(SDockTab) .Label( LOCTEXT("ChooserTableTitle", "Chooser Table") ) .TabColorScale( GetTabColorScale() ) .OnCanCloseTab_Lambda([]() { return false; }) [ SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight().Padding(3) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "GraphBreadcrumbButton") .IsEnabled(this, &FChooserTableEditor::CanNavigateBack) .OnClicked_Lambda([this]() { NavigateBack(); return FReply::Handled(); }) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.ArrowLeft")) ] ] + SHorizontalBox::Slot().AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "GraphBreadcrumbButton") .IsEnabled(this, &FChooserTableEditor::CanNavigateForward) .OnClicked_Lambda([this]() { NavigateForward(); return FReply::Handled(); }) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.ArrowRight") ) ] ] + SHorizontalBox::Slot().AutoWidth() [ EditChooserTableButton ] + SHorizontalBox::Slot().FillWidth(1) [ BreadcrumbTrail.ToSharedRef() ] ] + SVerticalBox::Slot().FillHeight(1) [ ChooserTableView ] ]
```

<a id="sym-124159"></a>

## UE::ChooserEditor::FChooserTableEditor::SpawnTableTab::__anon82d5029e0702

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 399 · function

```
UE::ChooserEditor::FChooserTableEditor::SpawnTableTab::__anon82d5029e0702()
```

Лямбда AST · строки 399–401

```
398 Захват лямбды — [this]
400 Возвращает MakeChoosersMenu(ViewModel->GetRootChooser()->GetPackage())
```

<a id="sym-124160"></a>

## UE::ChooserEditor::FChooserTableEditor::SpawnTableTab::__anon82d5029e0802

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 407 · function

```
UE::ChooserEditor::FChooserTableEditor::SpawnTableTab::__anon82d5029e0802()
```

Лямбда AST · строки 407–407

```
407 Захват лямбды — []
407 Возвращает false
```

<a id="sym-124161"></a>

## UE::ChooserEditor::FChooserTableEditor::SpawnTableTab::__anon82d5029e0902

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 419 · function

```
UE::ChooserEditor::FChooserTableEditor::SpawnTableTab::__anon82d5029e0902()
```

Лямбда AST · строки 419–422

```
418 Захват лямбды — [this]
420 Вызывает NavigateBack()
421 Возвращает FReply::Handled()
```

<a id="sym-124162"></a>

## UE::ChooserEditor::FChooserTableEditor::SpawnTableTab::__anon82d5029e0a02

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 435 · function

```
UE::ChooserEditor::FChooserTableEditor::SpawnTableTab::__anon82d5029e0a02()
```

Лямбда AST · строки 435–438

```
434 Захват лямбды — [this]
436 Вызывает NavigateForward()
437 Возвращает FReply::Handled()
```

<a id="sym-124163"></a>

## UE::ChooserEditor::FChooserTableEditor::OnObjectsReplaced

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 463 · function

```
void UE::ChooserEditor::FChooserTableEditor::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 463–477

```
465 Объявляет — bool bChangedAny = false;
467 Объявляет — UChooserTable* RootChooser = ViewModel->GetRootChooser();
469 Объявляет — UObject* ReplacedObject = ReplacementMap.FindRef(RootChooser);
471 Если (ReplacedObject && ReplacedObject != RootChooser)
473   Записывает в RootChooser значение Cast<UChooserTable>(ReplacedObject)
474   Вызывает SetChooserTableToEdit(RootChooser)
475   Вызывает ViewModel->SelectRootProperties()
```

<a id="sym-124164"></a>

## UE::ChooserEditor::FChooserTableEditor::GetWorldCentricTabPrefix

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 479 · function

```
FString UE::ChooserEditor::FChooserTableEditor::GetWorldCentricTabPrefix() const
```

AST · строки 479–482

```
481 Возвращает LOCTEXT("WorldCentricTabPrefix", "Chooser Table Asset ").ToString()
```

<a id="sym-124165"></a>

## UE::ChooserEditor::FChooserTableEditor::CreateEditor

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 484 · function

```
TSharedRef<FChooserTableEditor> UE::ChooserEditor::FChooserTableEditor::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit,FGetDetailsViewObjects GetDetailsViewObjects)
```

AST · строки 484–493

```
486 Объявляет — TSharedRef< FChooserTableEditor > NewEditor( new FChooserTableEditor() );
488 Объявляет — TArray<UObject*> ObjectsToEdit;
489 Вызывает ObjectsToEdit.Add( ObjectToEdit )
490 Вызывает NewEditor->InitEditor( Mode, InitToolkitHost, ObjectsToEdit, GetDetailsViewObjects )
492 Возвращает NewEditor
```

<a id="sym-124166"></a>

## UE::ChooserEditor::FChooserTableEditor::CreateEditor

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 495 · function

```
TSharedRef<FChooserTableEditor> UE::ChooserEditor::FChooserTableEditor::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,const TArray<UObject * > & ObjectsToEdit,FGetDetailsViewObjects GetDetailsViewObjects)
```

AST · строки 495–500

```
497 Объявляет — TSharedRef< FChooserTableEditor > NewEditor( new FChooserTableEditor() );
498 Вызывает NewEditor->InitEditor( Mode, InitToolkitHost, ObjectsToEdit, GetDetailsViewObjects )
499 Возвращает NewEditor
```

<a id="sym-124167"></a>

## UE::ChooserEditor::FChooserTableEditor::AddHistory

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 503 · function

```
void UE::ChooserEditor::FChooserTableEditor::AddHistory()
```

AST · строки 503–517

```
506 Цикл с условием — while (HistoryIndex !=0)
508   Вызывает History.PopFront()
509   Операция — HistoryIndex--
512 Если (History.Num() >= HistorySize)
514   Вызывает History.Pop()
516 Вызывает History.AddFront(ViewModel->GetChooser())
```

<a id="sym-124168"></a>

## UE::ChooserEditor::FChooserTableEditor::CanNavigateBack

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 519 · function

```
bool UE::ChooserEditor::FChooserTableEditor::CanNavigateBack() const
```

AST · строки 519–522

```
521 Возвращает HistoryIndex < History.Num() - 1
```

<a id="sym-124169"></a>

## UE::ChooserEditor::FChooserTableEditor::NavigateBack

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 524 · function

```
void UE::ChooserEditor::FChooserTableEditor::NavigateBack()
```

AST · строки 524–531

```
526 Если (HistoryIndex < History.Num() - 1)
528   Операция — HistoryIndex++
529   Вызывает SetChooserTableToEdit(History[HistoryIndex], false)
```

<a id="sym-124170"></a>

## UE::ChooserEditor::FChooserTableEditor::CanNavigateForward

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 533 · function

```
bool UE::ChooserEditor::FChooserTableEditor::CanNavigateForward() const
```

Результат определяет оператор > для левого операнда HistoryIndex и правого операнда 0.

AST · строки 533–536

```
535 Возвращает HistoryIndex > 0
```

<a id="sym-124171"></a>

## UE::ChooserEditor::FChooserTableEditor::NavigateForward

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 538 · function

```
void UE::ChooserEditor::FChooserTableEditor::NavigateForward()
```

AST · строки 538–545

```
540 Если (HistoryIndex > 0)
542   Операция — HistoryIndex--
543   Вызывает SetChooserTableToEdit(History[HistoryIndex], false)
```

<a id="sym-124172"></a>

## UE::ChooserEditor::FChooserTableEditor::SetChooserTableToEdit

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 547 · function

```
void UE::ChooserEditor::FChooserTableEditor::SetChooserTableToEdit(UChooserTable * Chooser,bool bApplyToHistory)
```

AST · строки 547–576

```
549 Если (Chooser == ViewModel->GetChooser())
551   Завершает вызов без значения
554 Вызывает BreadcrumbTrail->ClearCrumbs()
556 Объявляет — TArray<UChooserTable*> OuterList;
557 Вызывает OuterList.Push(Chooser)
559 Цикл с условием — while(OuterList.Last() != ViewModel->GetRootChooser())
561   Вызывает OuterList.Push(Cast<UChooserTable>(OuterList.Last()->GetOuter()))
564 Цикл с условием — while(!OuterList.IsEmpty())
566   Объявляет — UChooserTable* Popped = OuterList.Pop();
567   Вызывает BreadcrumbTrail->PushCrumb(FText::FromString(Popped->GetName()), Popped)
570 Если (bApplyToHistory)
572   Вызывает AddHistory()
575 Вызывает ViewModel->SetChooser(Chooser)
```

<a id="sym-124173"></a>

## UE::ChooserEditor::FChooserTableEditor::PushChooserTableToEdit

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 578 · function

```
void UE::ChooserEditor::FChooserTableEditor::PushChooserTableToEdit(UChooserTable * Chooser)
```

AST · строки 578–583

```
580 Вызывает BreadcrumbTrail->PushCrumb(FText::FromString(Chooser->GetName()), Chooser)
581 Вызывает AddHistory()
582 Вызывает ViewModel->SetChooser(Chooser)
```

<a id="sym-124174"></a>

## UE::ChooserEditor::FChooserTableEditor::PopChooserTableToEdit

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 585 · function

```
void UE::ChooserEditor::FChooserTableEditor::PopChooserTableToEdit()
```

AST · строки 585–592

```
587 Если (BreadcrumbTrail->HasCrumbs())
589   Вызывает BreadcrumbTrail->PopCrumb()
590   Вызывает ViewModel->SetChooser(BreadcrumbTrail->PeekCrumb())
```

<a id="sym-124175"></a>

## UE::ChooserEditor::FChooserTableEditor::MakeChoosersMenuRecursive

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 595 · function

```
void UE::ChooserEditor::FChooserTableEditor::MakeChoosersMenuRecursive(UObject * Outer,FMenuBuilder & MenuBuilder,const FString & Indent="")
```

AST · строки 595–617

```
597 Объявляет — TArray<UObject*> ChildObjects;
598 Вызывает GetObjectsWithOuter(Outer, ChildObjects, EGetObjectsFlags::None)
600 Объявляет — FString SubIndent = Indent + "    ";
601 Перебор — for (UObject* Object : ChildObjects)
603   Если (UChooserTable* Chooser = Cast<UChooserTable>(Object))
605     Если (Chooser == ViewModel->GetRootChooser() || Chooser->GetRootChooser()->NestedObjects.Contains(Chooser))
607       Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Indent + Chooser->GetName()), LOCTEXT("Edit Chooser ToolTip", "Browse to this Nested Chooser Table"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this, Chooser]() { SetChooserTableToEdit(Chooser); })))
613       Вызывает MakeChoosersMenuRecursive(Chooser, MenuBuilder, SubIndent)
```

<a id="sym-124176"></a>

## UE::ChooserEditor::FChooserTableEditor::MakeChoosersMenuRecursive::__anon82d5029e0b02

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 609 · function

```
UE::ChooserEditor::FChooserTableEditor::MakeChoosersMenuRecursive::__anon82d5029e0b02()
```

Лямбда AST · строки 609–611

```
608 Захват лямбды — [this, Chooser]
610 Вызывает SetChooserTableToEdit(Chooser)
```

<a id="sym-124177"></a>

## UE::ChooserEditor::FChooserTableEditor::MakeChoosersMenu

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 619 · function

```
TSharedRef<SWidget> UE::ChooserEditor::FChooserTableEditor::MakeChoosersMenu(UObject * RootObject)
```

AST · строки 619–626

```
621 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
623 Вызывает MakeChoosersMenuRecursive(RootObject, MenuBuilder)
625 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-124178"></a>

## UE::ChooserEditor::FChooserTableEditor::RegisterWidgets

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.cpp, строка 630 · function

```
void UE::ChooserEditor::FChooserTableEditor::RegisterWidgets()
```

AST · строки 630–643

```
632 Вызывает FObjectChooserWidgetFactories::RegisterWidgetCreator(FAssetChooser::StaticStruct(), CreateAssetWidget)
633 Вызывает FObjectChooserWidgetFactories::RegisterWidgetCreator(FSoftAssetChooser::StaticStruct(), CreateSoftAssetWidget)
634 Вызывает FObjectChooserWidgetFactories::RegisterWidgetCreator(FClassChooser::StaticStruct(), CreateClassWidget)
635 Вызывает FObjectChooserWidgetFactories::RegisterWidgetCreator(FEvaluateChooser::StaticStruct(), CreateEvaluateChooserWidget)
636 Вызывает FObjectChooserWidgetFactories::RegisterWidgetCreator(FNestedChooser::StaticStruct(), CreateNestedChooserWidget)
638 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
640 Вызывает PropertyModule.RegisterCustomClassLayout("ChooserTable", FOnGetDetailCustomizationInstance::CreateStatic(&FChooserDetails::MakeInstance))
641 Вызывает PropertyModule.RegisterCustomClassLayout("ChooserRowDetails", FOnGetDetailCustomizationInstance::CreateStatic(&FChooserRowDetails::MakeInstance))
642 Вызывает PropertyModule.RegisterCustomClassLayout("ChooserColumnDetails", FOnGetDetailCustomizationInstance::CreateStatic(&FChooserColumnDetails::MakeInstance))
```

<a id="sym-124179"></a>

## UE::ChooserEditor::FChooserTableEditor::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 35 · prototype

```
UE::ChooserEditor::FChooserTableEditor::DECLARE_DELEGATE_RetVal_OneParam(TArray<UObject * >,FGetDetailsViewObjects,const TArray<UObject * > &)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<UObject * >,FGetDetailsViewObjects,const TArray<UObject * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-124180"></a>

## UE::ChooserEditor::FChooserTableEditor::RegisterTabSpawners

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 37 · prototype

```
void UE::ChooserEditor::FChooserTableEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0125.md#sym-124129)

<a id="sym-124181"></a>

## UE::ChooserEditor::FChooserTableEditor::UnregisterTabSpawners

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 38 · prototype

```
void UE::ChooserEditor::FChooserTableEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0125.md#sym-124130)

<a id="sym-124182"></a>

## UE::ChooserEditor::FChooserTableEditor::InitEditor

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 48 · prototype

```
void UE::ChooserEditor::FChooserTableEditor::InitEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,const TArray<UObject * > & ObjectsToEdit,FGetDetailsViewObjects GetDetailsViewObjects)
```

[Разбор связанной реализации](symbols-0125.md#sym-124139)

Комментарий исходника

```
Edits the specified asset object

@param	Mode					Asset editing mode for this editor (standalone or world-centric)
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	ObjectsToEdit			The object to edit
@param	GetDetailsViewObjects	If bound, a delegate to get the array of objects to use in the details view; uses ObjectsToEdit if not bound
```

<a id="sym-124183"></a>

## UE::ChooserEditor::FChooserTableEditor::FocusWindow

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 50 · prototype

```
void UE::ChooserEditor::FChooserTableEditor::FocusWindow(UObject * ObjectToFocusOn)
```

[Разбор связанной реализации](symbols-0125.md#sym-124145)

<a id="sym-124184"></a>

## UE::ChooserEditor::FChooserTableEditor::FChooserTableEditor

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 52 · prototype

```
UE::ChooserEditor::FChooserTableEditor::FChooserTableEditor()
```

[Разбор связанной реализации](symbols-0125.md#sym-124131)

<a id="sym-124185"></a>

## UE::ChooserEditor::FChooserTableEditor::~FChooserTableEditor

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 55 · prototype

```
UE::ChooserEditor::FChooserTableEditor::~FChooserTableEditor()
```

[Разбор связанной реализации](symbols-0125.md#sym-124132)

Комментарий исходника

```
Destructor
```

<a id="sym-124186"></a>

## UE::ChooserEditor::FChooserTableEditor::GetEditorName

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 57 · prototype

```
FName UE::ChooserEditor::FChooserTableEditor::GetEditorName() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124133)

<a id="sym-124187"></a>

## UE::ChooserEditor::FChooserTableEditor::GetToolkitFName

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 60 · prototype

```
FName UE::ChooserEditor::FChooserTableEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124146)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-124188"></a>

## UE::ChooserEditor::FChooserTableEditor::GetBaseToolkitName

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 61 · prototype

```
FText UE::ChooserEditor::FChooserTableEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124147)

<a id="sym-124189"></a>

## UE::ChooserEditor::FChooserTableEditor::GetToolkitName

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 62 · prototype

```
FText UE::ChooserEditor::FChooserTableEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124149)

<a id="sym-124190"></a>

## UE::ChooserEditor::FChooserTableEditor::GetToolkitToolTipText

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 63 · prototype

```
FText UE::ChooserEditor::FChooserTableEditor::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124150)

<a id="sym-124191"></a>

## UE::ChooserEditor::FChooserTableEditor::GetWorldCentricTabPrefix

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 64 · prototype

```
FString UE::ChooserEditor::FChooserTableEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124164)

<a id="sym-124192"></a>

## UE::ChooserEditor::FChooserTableEditor::GetWorldCentricTabColorScale

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 65 · prototype

```
FLinearColor UE::ChooserEditor::FChooserTableEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124151)

<a id="sym-124193"></a>

## UE::ChooserEditor::FChooserTableEditor::IsPrimaryEditor

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 66 · function

```
bool UE::ChooserEditor::FChooserTableEditor::IsPrimaryEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-124194"></a>

## UE::ChooserEditor::FChooserTableEditor::IsSimpleAssetEditor

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 67 · function

```
bool UE::ChooserEditor::FChooserTableEditor::IsSimpleAssetEditor() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–67

```
67 Возвращает false
```

<a id="sym-124195"></a>

## UE::ChooserEditor::FChooserTableEditor::InitToolMenuContext

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 68 · prototype

```
void UE::ChooserEditor::FChooserTableEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0125.md#sym-124137)

<a id="sym-124196"></a>

## UE::ChooserEditor::FChooserTableEditor::SaveAsset_Execute

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 69 · prototype

```
void UE::ChooserEditor::FChooserTableEditor::SaveAsset_Execute()
```

[Разбор связанной реализации](symbols-0125.md#sym-124138)

<a id="sym-124197"></a>

## UE::ChooserEditor::FChooserTableEditor::GetToolMenuToolbarName

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 71 · function

```
FName UE::ChooserEditor::FChooserTableEditor::GetToolMenuToolbarName(FName & OutParentName) const
```

AST · строки 71–74

```
73 Возвращает IChooserTableViewModel::ChooserToolbarName
```

<a id="sym-124198"></a>

## UE::ChooserEditor::FChooserTableEditor::SetPropertyVisibilityDelegate

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 78 · prototype

```
void UE::ChooserEditor::FChooserTableEditor::SetPropertyVisibilityDelegate(FIsPropertyVisible InVisibilityDelegate)
```

[Разбор связанной реализации](symbols-0125.md#sym-124152)

Комментарий исходника

```
Used to show or hide certain properties
```

<a id="sym-124199"></a>

## UE::ChooserEditor::FChooserTableEditor::SetPropertyEditingEnabledDelegate

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 80 · prototype

```
void UE::ChooserEditor::FChooserTableEditor::SetPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled InPropertyEditingDelegate)
```

[Разбор связанной реализации](symbols-0125.md#sym-124153)

Комментарий исходника

```
Can be used to disable the details view making it read-only
```

<a id="sym-124200"></a>

## UE::ChooserEditor::FChooserTableEditor::GetRootChooser

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 82 · prototype

```
UChooserTable * UE::ChooserEditor::FChooserTableEditor::GetRootChooser()
```

[Разбор связанной реализации](symbols-0125.md#sym-124134)

<a id="sym-124201"></a>

## UE::ChooserEditor::FChooserTableEditor::PushChooserTableToEdit

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 83 · prototype

```
void UE::ChooserEditor::FChooserTableEditor::PushChooserTableToEdit(UChooserTable * Chooser)
```

[Разбор связанной реализации](symbols-0125.md#sym-124173)

<a id="sym-124202"></a>

## UE::ChooserEditor::FChooserTableEditor::SetChooserTableToEdit

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 84 · prototype

```
void UE::ChooserEditor::FChooserTableEditor::SetChooserTableToEdit(UChooserTable * Chooser,bool bApplyToHistory=true)
```

[Разбор связанной реализации](symbols-0125.md#sym-124172)

<a id="sym-124203"></a>

## UE::ChooserEditor::FChooserTableEditor::AddHistory

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 86 · prototype

```
void UE::ChooserEditor::FChooserTableEditor::AddHistory()
```

[Разбор связанной реализации](symbols-0125.md#sym-124167)

<a id="sym-124204"></a>

## UE::ChooserEditor::FChooserTableEditor::CanNavigateBack

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 87 · prototype

```
bool UE::ChooserEditor::FChooserTableEditor::CanNavigateBack() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124168)

<a id="sym-124205"></a>

## UE::ChooserEditor::FChooserTableEditor::NavigateBack

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 88 · prototype

```
void UE::ChooserEditor::FChooserTableEditor::NavigateBack()
```

[Разбор связанной реализации](symbols-0125.md#sym-124169)

<a id="sym-124206"></a>

## UE::ChooserEditor::FChooserTableEditor::CanNavigateForward

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 89 · prototype

```
bool UE::ChooserEditor::FChooserTableEditor::CanNavigateForward() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124170)

<a id="sym-124207"></a>

## UE::ChooserEditor::FChooserTableEditor::NavigateForward

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 90 · prototype

```
void UE::ChooserEditor::FChooserTableEditor::NavigateForward()
```

[Разбор связанной реализации](symbols-0125.md#sym-124171)

<a id="sym-124208"></a>

## UE::ChooserEditor::FChooserTableEditor::PopChooserTableToEdit

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 91 · prototype

```
void UE::ChooserEditor::FChooserTableEditor::PopChooserTableToEdit()
```

[Разбор связанной реализации](symbols-0125.md#sym-124174)

<a id="sym-124209"></a>

## UE::ChooserEditor::FChooserTableEditor::RegisterMenus

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 93 · prototype

```
void UE::ChooserEditor::FChooserTableEditor::RegisterMenus()
```

[Разбор связанной реализации](symbols-0125.md#sym-124135)

<a id="sym-124210"></a>

## UE::ChooserEditor::FChooserTableEditor::SpawnPropertiesTab

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 96 · prototype

```
TSharedRef<SDockTab> UE::ChooserEditor::FChooserTableEditor::SpawnPropertiesTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0125.md#sym-124154)

Комментарий исходника

```
Create the properties tab and its content
```

<a id="sym-124211"></a>

## UE::ChooserEditor::FChooserTableEditor::SpawnTableTab

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 98 · prototype

```
TSharedRef<SDockTab> UE::ChooserEditor::FChooserTableEditor::SpawnTableTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0125.md#sym-124158)

Комментарий исходника

```
Create the table tab and its content
```

<a id="sym-124212"></a>

## UE::ChooserEditor::FChooserTableEditor::SpawnFindReplaceTab

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 100 · prototype

```
TSharedRef<SDockTab> UE::ChooserEditor::FChooserTableEditor::SpawnFindReplaceTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0125.md#sym-124156)

Комментарий исходника

```
Create the find/replace tab and its content
```

<a id="sym-124213"></a>

## UE::ChooserEditor::FChooserTableEditor::SpawnNestedTablesTreeTab

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 102 · prototype

```
TSharedRef<SDockTab> UE::ChooserEditor::FChooserTableEditor::SpawnNestedTablesTreeTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0125.md#sym-124157)

Комментарий исходника

```
Create the nested tables list tab and its content
```

<a id="sym-124214"></a>

## UE::ChooserEditor::FChooserTableEditor::OnObjectsReplaced

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 105 · prototype

```
void UE::ChooserEditor::FChooserTableEditor::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-0125.md#sym-124163)

Комментарий исходника

```
Called when objects need to be swapped out for new versions, like after a blueprint recompile.
```

<a id="sym-124215"></a>

## UE::ChooserEditor::FChooserTableEditor::RefreshNestedObjectTree

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 120 · prototype

```
void UE::ChooserEditor::FChooserTableEditor::RefreshNestedObjectTree()
```

[Разбор связанной реализации](symbols-0125.md#sym-124148)

<a id="sym-124216"></a>

## UE::ChooserEditor::FChooserTableEditor::MakeChoosersMenu

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 131 · prototype

```
TSharedRef<SWidget> UE::ChooserEditor::FChooserTableEditor::MakeChoosersMenu(UObject * RootObject)
```

[Разбор связанной реализации](symbols-0125.md#sym-124177)

<a id="sym-124217"></a>

## UE::ChooserEditor::FChooserTableEditor::MakeChoosersMenuRecursive

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 132 · prototype

```
void UE::ChooserEditor::FChooserTableEditor::MakeChoosersMenuRecursive(UObject * Outer,FMenuBuilder & MenuBuilder,const FString & Indent)
```

[Разбор связанной реализации](symbols-0125.md#sym-124175)

<a id="sym-124218"></a>

## UE::ChooserEditor::FChooserTableEditor::CreateEditor

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 141 · prototype

```
TSharedRef<FChooserTableEditor> UE::ChooserEditor::FChooserTableEditor::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit,FGetDetailsViewObjects GetDetailsViewObjects=FGetDetailsViewObjects ())
```

[Разбор связанной реализации](symbols-0125.md#sym-124165)

<a id="sym-124219"></a>

## UE::ChooserEditor::FChooserTableEditor::CreateEditor

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 143 · prototype

```
TSharedRef<FChooserTableEditor> UE::ChooserEditor::FChooserTableEditor::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,const TArray<UObject * > & ObjectsToEdit,FGetDetailsViewObjects GetDetailsViewObjects=FGetDetailsViewObjects ())
```

[Разбор связанной реализации](symbols-0125.md#sym-124166)

<a id="sym-124220"></a>

## UE::ChooserEditor::FChooserTableEditor::RegisterWidgets

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableEditor.h, строка 145 · prototype

```
void UE::ChooserEditor::FChooserTableEditor::RegisterWidgets()
```

[Разбор связанной реализации](symbols-0125.md#sym-124178)

<a id="sym-124221"></a>

## UE::ChooserEditor::FChooserTableViewModel::~FChooserTableViewModel

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 68 · function

```
UE::ChooserEditor::FChooserTableViewModel::~FChooserTableViewModel()
```

AST · строки 68–72

```
70 Вызывает FTSTicker::RemoveTicker(TickDelegateHandle)
71 Вызывает FCoreUObjectDelegates::OnObjectTransacted.RemoveAll(this)
```

<a id="sym-124222"></a>

## UE::ChooserEditor::FChooserTableViewModel::RegisterMenus

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 74 · function

```
void UE::ChooserEditor::FChooserTableViewModel::RegisterMenus(TSharedPtr<FUICommandList> CommandList)
```

AST · строки 74–106

```
76 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
77 Объявляет — const FChooserTableEditorCommands& Commands = FChooserTableEditorCommands::Get();
80 Объявляет — UToolMenu* ToolMenu;
81 Если (ToolMenus->IsMenuRegistered(FChooserTableEditor::ContextMenuName))
83   Записывает в ToolMenu значение ToolMenus->ExtendMenu(FChooserTableEditor::ContextMenuName)
85 Иначе
87   Записывает в ToolMenu значение UToolMenus::Get()->RegisterMenu(FChooserTableEditor::ContextMenuName, NAME_None, EMultiBoxType::Menu)
90 Если (ToolMenu)
92   Объявляет — FToolMenuSection& Section = ToolMenu->AddSection("ChooserEditorContext", TAttribute<FText>());
94   Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry(FGenericCommands::Get().Copy))
95   Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry(FGenericCommands::Get().Cut))
96   Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry(FGenericCommands::Get().Paste))
97   Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry(FGenericCommands::Get().Duplicate))
98   Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry(FGenericCommands::Get().Delete))
99   Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry(Commands.Disable))
100   Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry(Commands.MoveUp))
101   Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry(Commands.MoveDown))
102   Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry(Commands.MoveLeft))
103   Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry(Commands.MoveRight))
104   Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry(Commands.AutoPopulateSelection))
```

<a id="sym-124223"></a>

## UE::ChooserEditor::FChooserTableViewModel::OnObjectsTransacted

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 108 · function

```
void UE::ChooserEditor::FChooserTableViewModel::OnObjectsTransacted(UObject * Object,const FTransactionObjectEvent & Event)
```

AST · строки 108–132

```
110 Если (UChooserTable* ChooserTable = Cast<UChooserTable>(Object))
113   Если (GetChooser() == ChooserTable)
115     Если (GetCurrentSelectionType() == FChooserTableViewModel::ESelectionType::Rows)
118       Вызывает RefreshRowSelectionDetails()
123 Если (UChooserRowDetails* RowDetails = Cast<UChooserRowDetails>(Object))
126   Если (GetChooser() == RowDetails->Chooser)
128     Вызывает QueueRowTransaction(RowDetails)
```

<a id="sym-124224"></a>

## UE::ChooserEditor::FChooserTableViewModel::HandleTicker

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 134 · function

```
bool UE::ChooserEditor::FChooserTableViewModel::HandleTicker(float DeltaTime)
```

AST · строки 134–190

```
136 Если (!QueuedRowTransactions.IsEmpty())
138   Перебор — for (TWeakObjectPtr<UChooserRowDetails> RowDetails : QueuedRowTransactions)
140     Если (RowDetails.IsValid())
142       Если (RowDetails->Chooser->ResultsStructs.IsValidIndex(RowDetails->Row))
145         Объявляет — TValueOrError<FStructView, EPropertyBagResult> Result = RowDetails->Properties.GetValueStruct("Result", FInstancedStruct::StaticStruct());
146         Если (Result.IsValid())
148           Записывает в RowDetails->Chooser->ResultsStructs[RowDetails->Row] значение Result.GetValue().Get<FInstancedStruct>()
151         Объявляет — int32 ColumnIndex = 0;
152         Перебор — for (FInstancedStruct& ColumnData : RowDetails->Chooser->ColumnsStructs)
154           Объявляет — FChooserColumnBase& Column = ColumnData.GetMutable<FChooserColumnBase>();
155           Вызывает Column.SetFromDetails(RowDetails->Properties, ColumnIndex, RowDetails->Row)
156           Операция — ColumnIndex++
159         Объявляет — TValueOrError<bool, EPropertyBagResult> DisabledResult = RowDetails->Properties.GetValueBool("Disabled");
160         Если (DisabledResult.IsValid())
162           Записывает в RowDetails->Chooser->DisabledRows[RowDetails->Row] значение DisabledResult.GetValue()
165       Иначе
165         Если (RowDetails->Row == ColumnWidget_SpecialIndex_Fallback)
167           Объявляет — TValueOrError<FStructView, EPropertyBagResult> Result = RowDetails->Properties.GetValueStruct("Result", FInstancedStruct::StaticStruct());
168           Если (Result.IsValid())
170             Записывает в RowDetails->Chooser->FallbackResult значение Result.GetValue().Get<FInstancedStruct>()
173           Объявляет — int32 ColumnIndex = 0;
174           Перебор — for (FInstancedStruct& ColumnData : RowDetails->Chooser->ColumnsStructs)
176             Объявляет — FChooserColumnBase& Column = ColumnData.GetMutable<FChooserColumnBase>();
177             Вызывает Column.SetFromDetails(RowDetails->Properties, ColumnIndex, RowDetails->Row)
178             Операция — ColumnIndex++
184   Вызывает GetChooser()->MarkPackageDirty()
185   Вызывает RefreshAll()
187   Вызывает QueuedRowTransactions.Empty()
189 Возвращает true
```

<a id="sym-124225"></a>

## UE::ChooserEditor::FChooserTableViewModel::FChooserTableViewModel

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 192 · function

```
UE::ChooserEditor::FChooserTableViewModel::FChooserTableViewModel(UChooserTable * Chooser)
```

AST · строки 192–202

```
194 Вызывает check(Chooser)
196 Записывает в TickDelegateHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FChooserTableViewModel::HandleTicker), 1.f)
198 Записывает в RootChooser значение Chooser->GetRootChooser()
199 Записывает в CurrentChooser значение Chooser
201 Вызывает FCoreUObjectDelegates::OnObjectTransacted.AddRaw(this, &FChooserTableViewModel::OnObjectsTransacted)
```

<a id="sym-124226"></a>

## UE::ChooserEditor::FChooserTableViewModel::RefreshAll

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 204 · function

```
void UE::ChooserEditor::FChooserTableViewModel::RefreshAll()
```

AST · строки 204–247

```
207 Объявляет — ESelectionType CachedSelectionType = CurrentSelectionType;
208 Объявляет — int32 SelectedColumnIndex = -1;
209 Объявляет — UChooserTable* SelectedChooser = nullptr;
210 Объявляет — TArray<int32> CachedSelectedRows;
212 Если (CachedSelectionType == ESelectionType::Column)
214   Записывает в SelectedColumnIndex значение SelectedColumn->Column
215   Записывает в SelectedChooser значение SelectedColumn->Chooser
217 Иначе
217   Если (CachedSelectionType == ESelectionType::Rows)
219     Если (!SelectedRows.IsEmpty())
221       Записывает в SelectedChooser значение SelectedRows[0]->Chooser
223     Перебор — for(const TObjectPtr<UChooserRowDetails>& SelectedRow : SelectedRows)
225       Вызывает CachedSelectedRows.Add(SelectedRow->Row)
229 Вызывает UpdateTableColumns()
230 Вызывает UpdateTableRows()
233 Если (CachedSelectionType == ESelectionType::Root)
235   Вызывает SelectRootProperties()
237 Иначе
237   Если (CachedSelectionType == ESelectionType::Column)
239     Вызывает SelectColumn(SelectedChooser, SelectedColumnIndex)
241   Иначе
241     Если (CachedSelectionType == ESelectionType::Rows)
243       Вызывает SelectRows(CachedSelectedRows)
246 Вызывает RefreshAssetRegistry()
```

<a id="sym-124227"></a>

## UE::ChooserEditor::FChooserTableViewModel::MatchesContext

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 249 · function

```
bool UE::ChooserEditor::FChooserTableViewModel::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

AST · строки 249–262

```
251 Объявляет — TArray<UObject*> ContainedObjects;
252 Вызывает GetObjectsWithOuter(GetRootChooser()->GetPackage(), ContainedObjects, EGetObjectsFlags::IncludeNestedObjects)
254 Перебор — for(const TPair<UObject*, FTransactionObjectEvent>& Entry : TransactionObjectContexts)
256   Если (ContainedObjects.Contains(Entry.Key))
258     Возвращает true
261 Возвращает false
```

<a id="sym-124228"></a>

## UE::ChooserEditor::FChooserTableViewModel::PostUndo

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 264 · function

```
void UE::ChooserEditor::FChooserTableViewModel::PostUndo(bool bSuccess)
```

AST · строки 264–269

```
266 Вызывает SelectRootProperties()
267 Вызывает RefreshAll()
268 Вызывает RootChooser->NestedObjectsChanged.Broadcast()
```

<a id="sym-124229"></a>

## UE::ChooserEditor::FChooserTableViewModel::PostRedo

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 271 · function

```
void UE::ChooserEditor::FChooserTableViewModel::PostRedo(bool bSuccess)
```

AST · строки 271–276

```
273 Вызывает SelectRootProperties()
274 Вызывает RefreshAll()
275 Вызывает RootChooser->NestedObjectsChanged.Broadcast()
```

<a id="sym-124230"></a>

## UE::ChooserEditor::FChooserTableViewModel::NotifyPreChange

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 279 · function

```
void UE::ChooserEditor::FChooserTableViewModel::NotifyPreChange(FProperty * PropertyAboutToChange)
```

AST · строки 279–281

```
280 Пустое тело функции.
```

<a id="sym-124231"></a>

## UE::ChooserEditor::FChooserTableViewModel::NotifyPostChange

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 283 · function

```
void UE::ChooserEditor::FChooserTableViewModel::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 283–305

```
287 Если (CurrentSelectionType==ESelectionType::Root)
290   Вызывает UpdateTableColumns()
291   Вызывает UpdateTableRows()
292   Вызывает SelectRootProperties()
294 Если (CurrentSelectionType==ESelectionType::Column)
296   Вызывает check(SelectedColumn)
297   Объявляет — int32 SelectedColumnIndex = SelectedColumn->Column;
298   Объявляет — UChooserTable* SelectedColumnChooser = SelectedColumn->Chooser;
300   Вызывает UpdateTableColumns()
301   Вызывает UpdateTableRows()
302   Вызывает SelectColumn(SelectedColumnChooser, SelectedColumnIndex)
```

<a id="sym-124232"></a>

## UE::ChooserEditor::FChooserTableViewModel::RemoveDisabledData

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 307 · function

```
void UE::ChooserEditor::FChooserTableViewModel::RemoveDisabledData()
```

AST · строки 307–315

```
309 Объявляет — UChooserTable* Chooser = GetChooser();
310 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Remove Disabled Data", "Remove Disabled Data"));
312 Вызывает Chooser->Modify(true)
313 Вызывает Chooser->RemoveDisabledData()
314 Вызывает RefreshAll()
```

<a id="sym-124233"></a>

## UE::ChooserEditor::FChooserTableViewModel::MoveColumn

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 317 · function

```
int32 UE::ChooserEditor::FChooserTableViewModel::MoveColumn(int32 SourceIndex,int32 TargetIndex)
```

AST · строки 317–354

```
319 Объявляет — UChooserTable* Chooser = GetChooser();
321 Записывает в TargetIndex значение FMath::Clamp(TargetIndex, 0, Chooser->ColumnsStructs.Num())
323 Если (SourceIndex < 0 || SourceIndex == TargetIndex)
325   Возвращает TargetIndex
328 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Move Row", "Move Row"));
330 Вызывает Chooser->Modify(true)
332 Объявляет — FInstancedStruct ColumnData = MoveTemp(Chooser->ColumnsStructs[SourceIndex]);
333 Вызывает Chooser->ColumnsStructs.RemoveAt(SourceIndex)
335 Если (SourceIndex < TargetIndex)
337   Операция — TargetIndex--
340 Если (TargetIndex == Chooser->ColumnsStructs.Num() && !Chooser->ColumnsStructs.IsEmpty())
342   Если (Chooser->ColumnsStructs.Last().Get<FChooserColumnBase>().IsRandomizeColumn())
345     Операция — TargetIndex--
349 Вызывает Chooser->ColumnsStructs.Insert(MoveTemp(ColumnData), TargetIndex)
351 Вызывает RefreshAll()
353 Возвращает TargetIndex
```

<a id="sym-124234"></a>

## UE::ChooserEditor::FChooserTableViewModel::UpdateTableColumns

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 356 · function

```
void UE::ChooserEditor::FChooserTableViewModel::UpdateTableColumns()
```

Передаёт управление RefreshTableColumnsDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 356–359

```
358 Вызывает RefreshTableColumnsDelegate.ExecuteIfBound()
```

<a id="sym-124235"></a>

## UE::ChooserEditor::FChooserTableViewModel::QueueRowTransaction

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 361 · function

```
void UE::ChooserEditor::FChooserTableViewModel::QueueRowTransaction(UChooserRowDetails * RowDetails)
```

Передаёт управление QueuedRowTransactions.Add с аргументами RowDetails. Сам вызов записан как отдельная инструкция.

AST · строки 361–364

```
363 Вызывает QueuedRowTransactions.Add(RowDetails)
```

<a id="sym-124236"></a>

## UE::ChooserEditor::FChooserTableViewModel::AddColumn

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 366 · function

```
void UE::ChooserEditor::FChooserTableViewModel::AddColumn(const UScriptStruct * ColumnType)
```

AST · строки 366–417

```
368 Вызывает FSlateApplication::Get().DismissAllMenus()
369 Объявляет — UChooserTable* Chooser = GetChooser();
370 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Add Column Transaction", "Add Column"));
371 Вызывает Chooser->Modify(true)
373 Объявляет — FInstancedStruct NewColumn;
374 Вызывает NewColumn.InitializeAs(ColumnType)
375 Объявляет — FChooserColumnBase& NewColumnRef = NewColumn.GetMutable<FChooserColumnBase>();
376 Вызывает NewColumnRef.Initialize(Chooser)
378 Объявляет — int32 InsertIndex = 0;
379 Если (NewColumnRef.IsRandomizeColumn())
382   Записывает в InsertIndex значение Chooser->ColumnsStructs.Num()
383   Если (InsertIndex == 0 || !Chooser->ColumnsStructs[InsertIndex - 1].Get<FChooserColumnBase>().IsRandomizeColumn())
385     Вызывает Chooser->ColumnsStructs.Add(MoveTemp(NewColumn))
388 Иначе
388   Если (NewColumnRef.HasOutputs())
391     Записывает в InsertIndex значение Chooser->ColumnsStructs.Num()
392     Если (InsertIndex > 0 && Chooser->ColumnsStructs[InsertIndex - 1].Get<FChooserColumnBase>().IsRandomizeColumn())
394       Операция — InsertIndex--
396     Вызывает Chooser->ColumnsStructs.Insert(MoveTemp(NewColumn), InsertIndex)
398   Иначе
401     Цикл с условием — while(InsertIndex < Chooser->ColumnsStructs.Num())
403       Объявляет — const FChooserColumnBase& Column = Chooser->ColumnsStructs[InsertIndex].Get<FChooserColumnBase>();
404       Если (Column.HasOutputs() || Column.IsRandomizeColumn())
406         Выходит из ближайшего цикла или switch — break;
408       Операция — InsertIndex++
410     Вызывает Chooser->ColumnsStructs.Insert(MoveTemp(NewColumn), InsertIndex)
413 Вызывает UpdateTableColumns()
414 Вызывает UpdateTableRows()
416 Вызывает SelectColumn(Chooser, InsertIndex)
```

<a id="sym-124237"></a>

## UE::ChooserEditor::FChooserTableViewModel::RefreshRowSelectionDetails

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 419 · function

```
void UE::ChooserEditor::FChooserTableViewModel::RefreshRowSelectionDetails()
```

AST · строки 419–486

```
421 Вызывает SelectedRows.SetNum(0, EAllowShrinking::No)
422 Объявляет — UChooserTable* Chooser = GetChooser();
424 Объявляет — FPropertyBagPropertyDesc ResultPropertyDesc ("Result", EPropertyBagPropertyType::Struct, FInstancedStruct::StaticStruct());
425 Вызывает ResultPropertyDesc.MetaData.Add({"ExcludeBaseStruct",""})
426 Вызывает ResultPropertyDesc.MetaData.Add({"BaseStruct","/Script/Chooser.ObjectChooserBase"})
428 Если (SelectedRowsCache.Num() < SelectedRowIndices.Num())
430   Вызывает SelectedRowsCache.SetNum(SelectedRowIndices.Num())
433 Объявляет — int32 SelectedRowsCacheIndex = 0;
434 Перебор — for(int32 SelectedRowIndex : SelectedRowIndices)
436   Если (Chooser->ResultsStructs.IsValidIndex(SelectedRowIndex) || SelectedRowIndex == ColumnWidget_SpecialIndex_Fallback)
438     Если (SelectedRowsCache[SelectedRowsCacheIndex] == nullptr)
440       Записывает в SelectedRowsCache[SelectedRowsCacheIndex] значение TStrongObjectPtr(NewObject<UChooserRowDetails>(RootChooser, NAME_None, RF_Transactional | RF_Transient))
442     Объявляет — TObjectPtr<UChooserRowDetails> Selection = SelectedRowsCache[SelectedRowsCacheIndex].Get();
443     Операция — SelectedRowsCacheIndex ++
445     Записывает в Selection->Chooser значение Chooser
446     Записывает в Selection->Row значение SelectedRowIndex
447     Вызывает Selection->Properties.Reset()
449     Если (Chooser->ResultType != EObjectChooserResultType::NoPrimaryResult)
451       Объявляет — FInstancedStruct& Result = SelectedRowIndex == ColumnWidget_SpecialIndex_Fallback? Chooser->FallbackResult : Chooser->ResultsStructs[SelectedRowIndex];
452       Вызывает Selection->Properties.AddProperties({ResultPropertyDesc})
453       Вызывает Selection->Properties.SetValueStruct("Result", FConstStructView(FInstancedStruct::StaticStruct(), reinterpret_cast<uint8*>(&Result)))
456     Объявляет — int32 ColumnIndex = 0;
457     Перебор — for (FInstancedStruct& ColumnData : Chooser->ColumnsStructs)
459       Объявляет — FChooserColumnBase& Column = ColumnData.GetMutable<FChooserColumnBase>();
461       Если (Column.HasOutputs() || SelectedRowIndex != ColumnWidget_SpecialIndex_Fallback)
464         Вызывает Column.AddToDetails(Selection->Properties, ColumnIndex, SelectedRowIndex)
466       Операция — ColumnIndex++
469     Если (Chooser->DisabledRows.IsValidIndex(SelectedRowIndex))
471       Вызывает Selection->Properties.AddProperty("Disabled", EPropertyBagPropertyType::Bool)
472       Вызывает Selection->Properties.SetValueBool("Disabled", Chooser->DisabledRows[SelectedRowIndex])
475     Вызывает SelectedRows.Add(Selection)
479 Объявляет — TArray<UObject*> DetailsObjects;
480 Перебор — for(auto& Item : SelectedRows)
482   Вызывает DetailsObjects.Add(Item.Get())
485 Вызывает ShowDetailsDelegate.ExecuteIfBound( DetailsObjects )
```

<a id="sym-124238"></a>

## UE::ChooserEditor::FChooserTableViewModel::UpdateTableRows

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 488 · function

```
void UE::ChooserEditor::FChooserTableViewModel::UpdateTableRows()
```

Передаёт управление RefreshTableRowsDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 488–491

```
490 Вызывает RefreshTableRowsDelegate.ExecuteIfBound()
```

<a id="sym-124239"></a>

## UE::ChooserEditor::FChooserTableViewModel::DeleteColumn

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 493 · function

```
void UE::ChooserEditor::FChooserTableViewModel::DeleteColumn(int32 Index)
```

AST · строки 493–504

```
495 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Delete Column Transaction", "Delete Column"));
496 Объявляет — UChooserTable* Chooser = GetChooser();
498 Если (Index < Chooser->ColumnsStructs.Num())
500   Вызывает Chooser->Modify(true)
501   Вызывает Chooser->ColumnsStructs.RemoveAt(Index)
502   Вызывает UpdateTableColumns()
```

<a id="sym-124240"></a>

## UE::ChooserEditor::FChooserTableViewModel::DeleteRows

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 506 · function

```
void UE::ChooserEditor::FChooserTableViewModel::DeleteRows(TConstArrayView<int32> RowsToDelete)
```

AST · строки 506–510

```
508 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Delete Row Transaction", "Delete Row"));
509 Вызывает DeleteRowsInternal(RowsToDelete, 0)
```

<a id="sym-124241"></a>

## UE::ChooserEditor::FChooserTableViewModel::DeleteRowsInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 512 · function

```
int32 UE::ChooserEditor::FChooserTableViewModel::DeleteRowsInternal(TConstArrayView<int32> InRowsToDelete,int32 RowIndexToRemember)
```

AST · строки 512–554

```
514 Если (UChooserTable* Chooser = GetChooser())
516   Вызывает Chooser->Modify()
519   Объявляет — TArray<int32> RowsToDelete;
520   Записывает в RowsToDelete значение InRowsToDelete
521   Вызывает RowsToDelete.Sort(TGreater<>())
525   Перебор — for(FInstancedStruct& ColumnData : Chooser->ColumnsStructs)
527     Объявляет — FChooserColumnBase& Column = ColumnData.GetMutable<FChooserColumnBase>();
528     Вызывает Column.DeleteRows(RowsToDelete)
532   Перебор — for(int32 RowIndex : RowsToDelete)
534     Если (RowIndex == ColumnWidget_SpecialIndex_Fallback)
536       Вызывает Chooser->FallbackResult.Reset()
538     Иначе
540       Если (RowIndex <= RowIndexToRemember)
542         Операция — RowIndexToRemember--
544       Вызывает Chooser->ResultsStructs.RemoveAt(RowIndex)
545       Вызывает Chooser->DisabledRows.RemoveAt(RowIndex)
550   Вызывает UpdateTableRows()
553 Возвращает RowIndexToRemember
```

<a id="sym-124242"></a>

## UE::ChooserEditor::FChooserTableViewModel::MoveRows

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 556 · function

```
void UE::ChooserEditor::FChooserTableViewModel::MoveRows(TConstArrayView<int32> RowIndices,int32 TargetIndex)
```

AST · строки 556–562

```
558 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Move Row(s)", "Move Row(s)"));
559 Объявляет — UChooserTable* RowCopy = CopyRowsInternal(RowIndices);
560 Записывает в TargetIndex значение DeleteRowsInternal(RowIndices, TargetIndex)
561 Вызывает PasteInternal(RowCopy, TargetIndex)
```

<a id="sym-124243"></a>

## UE::ChooserEditor::FChooserTableViewModel::AutoPopulateColumn

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 564 · function

```
void UE::ChooserEditor::FChooserTableViewModel::AutoPopulateColumn(int32 ColumnIndex)
```

AST · строки 564–575

```
566 Если (UChooserTable* Chooser = GetChooser())
568   Если (Chooser->ColumnsStructs.IsValidIndex(ColumnIndex))
570     Объявляет — const FScopedTransaction Transaction(LOCTEXT("Autopopulate Column", "Autopopulate Column"));
571     Вызывает Chooser->Modify()
572     Вызывает AutoPopulateColumn(Chooser->ColumnsStructs[ColumnIndex].GetMutable<FChooserColumnBase>())
```

<a id="sym-124244"></a>

## UE::ChooserEditor::FChooserTableViewModel::AutoPopulateColumn

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 577 · function

```
void UE::ChooserEditor::FChooserTableViewModel::AutoPopulateColumn(FChooserColumnBase & Column)
```

AST · строки 577–594

```
579 Если (UChooserTable* Chooser = GetChooser())
581   Объявляет — const int32 RowCount = Chooser->ResultsStructs.Num();
582   Если (Column.AutoPopulates())
584     Цикл — for (int32 i = 0; i < RowCount; ++i)
586       Объявляет — UObject* ReferencedObject = Chooser->ResultsStructs[i].IsValid() ? Chooser->ResultsStructs[i].Get<FObjectChooserBase>().GetReferencedObject() : nullptr;
587       Вызывает Column.AutoPopulate(i, ReferencedObject)
590     Объявляет — UObject* ReferencedObject = Chooser->FallbackResult.IsValid() ? Chooser->FallbackResult.Get<FObjectChooserBase>().GetReferencedObject() : nullptr;
591     Вызывает Column.AutoPopulate(ColumnWidget_SpecialIndex_Fallback, ReferencedObject)
```

<a id="sym-124245"></a>

## UE::ChooserEditor::FChooserTableViewModel::AutoPopulateRows

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 596 · function

```
void UE::ChooserEditor::FChooserTableViewModel::AutoPopulateRows(TConstArrayView<int32> RowIndices)
```

AST · строки 596–608

```
598 Если (UChooserTable* Chooser = GetChooser())
600   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Auto Populate Selection", "Auto Populate Selection"));
601   Вызывает Chooser->Modify()
603   Перебор — for(int32 RowIndex : RowIndices)
605     Вызывает AutoPopulateRow(RowIndex)
```

<a id="sym-124246"></a>

## UE::ChooserEditor::FChooserTableViewModel::AutoPopulateRow

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 610 · function

```
void UE::ChooserEditor::FChooserTableViewModel::AutoPopulateRow(int32 Index)
```

AST · строки 610–633

```
612 Если (UChooserTable* Chooser = GetChooser())
614   Если (Chooser->ResultsStructs.IsValidIndex(Index) && Chooser->ResultsStructs[Index].IsValid())
616     Объявляет — UObject* ReferencedObject = Chooser->ResultsStructs[Index].Get<FObjectChooserBase>().GetReferencedObject();
617     Перебор — for (FInstancedStruct& ColumnData : Chooser->ColumnsStructs)
619       Объявляет — FChooserColumnBase& Column = ColumnData.GetMutable<FChooserColumnBase>();
620       Вызывает Column.AutoPopulate(Index, ReferencedObject)
623   Иначе
623     Если (Index == ColumnWidget_SpecialIndex_Fallback && Chooser->FallbackResult.IsValid())
625       Объявляет — UObject* ReferencedObject = Chooser->FallbackResult.Get<FObjectChooserBase>().GetReferencedObject();
626       Перебор — for (FInstancedStruct& ColumnData : Chooser->ColumnsStructs)
628         Объявляет — FChooserColumnBase& Column = ColumnData.GetMutable<FChooserColumnBase>();
629         Вызывает Column.AutoPopulate(Index, ReferencedObject)
```

<a id="sym-124247"></a>

## UE::ChooserEditor::FChooserTableViewModel::CanAutoPopulateColumn

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 635 · function

```
bool UE::ChooserEditor::FChooserTableViewModel::CanAutoPopulateColumn(int32 ColumnIndex) const
```

AST · строки 635–649

```
637 Если (const UChooserTable* Chooser = GetChooser())
639   Если (CurrentSelectionType == ESelectionType::Column && SelectedColumn)
642     Если (Chooser->ColumnsStructs.IsValidIndex(ColumnIndex))
644       Возвращает Chooser->ColumnsStructs[ColumnIndex].Get<FChooserColumnBase>().AutoPopulates()
648 Возвращает false
```

<a id="sym-124248"></a>

## UE::ChooserEditor::FChooserTableViewModel::CanAutoPopulateRows

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 651 · function

```
bool UE::ChooserEditor::FChooserTableViewModel::CanAutoPopulateRows() const
```

AST · строки 651–667

```
653 Если (const UChooserTable* Chooser = GetChooser())
656   Перебор — for (const FInstancedStruct& ColumnData : Chooser->ColumnsStructs)
658     Объявляет — const FChooserColumnBase& Column = ColumnData.Get<FChooserColumnBase>();
659     Если (Column.AutoPopulates())
661       Возвращает true
666 Возвращает false
```

<a id="sym-124249"></a>

## UE::ChooserEditor::FChooserTableViewModel::AutoPopulateAll

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 669 · function

```
void UE::ChooserEditor::FChooserTableViewModel::AutoPopulateAll()
```

AST · строки 669–681

```
671 Если (UChooserTable* Chooser = GetChooser())
673   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Auto Populate Chooser", "Auto Populate All"));
674   Вызывает Chooser->Modify()
675   Перебор — for (FInstancedStruct& ColumnData : Chooser->ColumnsStructs)
677     Объявляет — FChooserColumnBase& Column = ColumnData.GetMutable<FChooserColumnBase>();
678     Вызывает AutoPopulateColumn(Column)
```

<a id="sym-124250"></a>

## UE::ChooserEditor::FChooserTableViewModel::HasSelection

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 683 · function

```
bool UE::ChooserEditor::FChooserTableViewModel::HasSelection() const
```

AST · строки 683–686

```
685 Возвращает HasRowsSelected() || HasColumnSelected()
```

<a id="sym-124251"></a>

## UE::ChooserEditor::FChooserTableViewModel::HasRowsSelected

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 688 · function

```
bool UE::ChooserEditor::FChooserTableViewModel::HasRowsSelected() const
```

AST · строки 688–691

```
690 Возвращает CurrentSelectionType == ESelectionType::Rows && !SelectedRows.IsEmpty()
```

<a id="sym-124252"></a>

## UE::ChooserEditor::FChooserTableViewModel::HasColumnSelected

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 693 · function

```
bool UE::ChooserEditor::FChooserTableViewModel::HasColumnSelected() const
```

AST · строки 693–697

```
695 Объявляет — const UChooserTable* Chooser = GetChooser();
696 Возвращает CurrentSelectionType == ESelectionType::Column && SelectedColumn && Chooser->ColumnsStructs.IsValidIndex(SelectedColumn->Column)
```

<a id="sym-124253"></a>

## UE::ChooserEditor::FChooserTableViewModel::IsColumnDisabled

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 699 · function

```
bool UE::ChooserEditor::FChooserTableViewModel::IsColumnDisabled(int32 ColumnIndex) const
```

AST · строки 699–710

```
701 Если (const UChooserTable* Chooser = GetChooser())
703   Если ( Chooser->ColumnsStructs.IsValidIndex(ColumnIndex))
705     Объявляет — const FChooserColumnBase& Column = Chooser->ColumnsStructs[ColumnIndex].Get<FChooserColumnBase>();
706     Возвращает Column.bDisabled
709 Возвращает false
```

<a id="sym-124254"></a>

## UE::ChooserEditor::FChooserTableViewModel::AreRowsDisabled

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 712 · function

```
bool UE::ChooserEditor::FChooserTableViewModel::AreRowsDisabled(TConstArrayView<int32> RowIndices) const
```

AST · строки 712–728

```
714 Если (const UChooserTable* Chooser = GetChooser())
716   Объявляет — bool bSomethingEnabled = false;
717   Перебор — for(int32 Row : RowIndices)
719     Если (!Chooser->IsRowDisabled(Row))
721       Записывает в bSomethingEnabled значение true
722       Выходит из ближайшего цикла или switch — break;
725   Возвращает !bSomethingEnabled
727 Возвращает false
```

<a id="sym-124255"></a>

## UE::ChooserEditor::FChooserTableViewModel::ToggleDisableColumn

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 730 · function

```
void UE::ChooserEditor::FChooserTableViewModel::ToggleDisableColumn(int32 ColumnIndex)
```

AST · строки 730–743

```
732 Если (UChooserTable* Chooser = GetChooser())
734   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Toggle Disable Column", "Toggle Disable Column"));
735   Вызывает Chooser->Modify()
737   Если (Chooser->ColumnsStructs.IsValidIndex(ColumnIndex))
739     Объявляет — FChooserColumnBase& Column = Chooser->ColumnsStructs[ColumnIndex].GetMutable<FChooserColumnBase>();
740     Записывает в Column.bDisabled значение !Column.bDisabled
```

<a id="sym-124256"></a>

## UE::ChooserEditor::FChooserTableViewModel::ToggleDisableRows

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 745 · function

```
void UE::ChooserEditor::FChooserTableViewModel::ToggleDisableRows(TConstArrayView<int32> RowIndices)
```

AST · строки 745–762

```
747 Если (UChooserTable* Chooser = GetChooser())
749   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Toggle Disable Rows", "Toggle Disable Row(s)"));
750   Вызывает Chooser->Modify()
752   Объявляет — bool bDisabled = AreRowsDisabled(RowIndices);
753   Перебор — for (int32 Row : RowIndices)
755     Если (Chooser->DisabledRows.IsValidIndex(Row))
757       Записывает в Chooser->DisabledRows[Row] значение !bDisabled
760   Вызывает RefreshRowSelectionDetails()
```

<a id="sym-124257"></a>

## UE::ChooserEditor::FChooserTableViewModel::DuplicateColumn

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 764 · function

```
void UE::ChooserEditor::FChooserTableViewModel::DuplicateColumn(int32 ColumnIndex)
```

AST · строки 764–778

```
766 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Duplicate Column", "Duplicate Column"));
767 Объявляет — UChooserTable* Chooser = GetChooser();
768 Если (Chooser->ColumnsStructs.IsValidIndex(ColumnIndex))
770   Вызывает Chooser->Modify()
771   Объявляет — FInstancedStruct Column = Chooser->ColumnsStructs[ColumnIndex];
772   Вызывает Chooser->ColumnsStructs.Insert(Column,ColumnIndex)
774   Вызывает Chooser->ColumnsStructs[ColumnIndex].GetMutable<FChooserColumnBase>().Initialize(Chooser)
777 Вызывает UpdateTableColumns()
```

<a id="sym-124258"></a>

## UE::ChooserEditor::FChooserTableViewModel::DuplicateRows

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 780 · function

```
void UE::ChooserEditor::FChooserTableViewModel::DuplicateRows(TConstArrayView<int32> RowIndices)
```

AST · строки 780–797

```
782 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Duplicate Row(s)", "Duplicate Row(s)"));
783 Объявляет — UChooserTable* Chooser = GetChooser();
784 Вызывает Chooser->Modify()
786 Объявляет — int32 MaxSelectedRow = -1;
787 Перебор — for(int32 RowIndex : RowIndices)
789   Записывает в MaxSelectedRow значение FMath::Max(RowIndex, MaxSelectedRow)
792 Если (MaxSelectedRow>=0)
794   Объявляет — UChooserTable* RowCopy = CopyRowsInternal(RowIndices);
795   Вызывает PasteInternal(RowCopy, MaxSelectedRow + 1)
```

<a id="sym-124259"></a>

## UE::ChooserEditor::FChooserTableViewModel::HasFallbackSelected

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 799 · function

```
bool UE::ChooserEditor::FChooserTableViewModel::HasFallbackSelected()
```

AST · строки 799–810

```
801 Перебор — for(UChooserRowDetails* SelectedRow : SelectedRows)
803   Если (SelectedRow->Row == ColumnWidget_SpecialIndex_Fallback)
805     Возвращает true
809 Возвращает false
```

<a id="sym-124260"></a>

## UE::ChooserEditor::FChooserTableViewModel::CanMoveRowsUp

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 812 · function

```
bool UE::ChooserEditor::FChooserTableViewModel::CanMoveRowsUp(TConstArrayView<int32> RowIndices)
```

AST · строки 812–826

```
814 Объявляет — UChooserTable* Chooser = GetChooser();
816 Объявляет — int32 MinSelectedRow = Chooser->ResultsStructs.Num();
817 Перебор — for(int32 RowIndex : RowIndices)
819   Если (RowIndex != ColumnWidget_SpecialIndex_Fallback)
821     Записывает в MinSelectedRow значение FMath::Min(RowIndex, MinSelectedRow)
825 Возвращает MinSelectedRow > 0
```

<a id="sym-124261"></a>

## UE::ChooserEditor::FChooserTableViewModel::GetNumRows

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 828 · function

```
int32 UE::ChooserEditor::FChooserTableViewModel::GetNumRows() const
```

AST · строки 828–835

```
830 Если (const UChooserTable* Chooser = GetChooser())
832   Возвращает Chooser->ResultsStructs.Num()
834 Возвращает 0
```

<a id="sym-124262"></a>

## UE::ChooserEditor::FChooserTableViewModel::CanMoveRowsDown

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 837 · function

```
bool UE::ChooserEditor::FChooserTableViewModel::CanMoveRowsDown(TConstArrayView<int32> RowIndices)
```

AST · строки 837–848

```
839 Объявляет — UChooserTable* Chooser = GetChooser();
841 Объявляет — int32 MaxSelectedRow = -1;
842 Перебор — for(int32 RowIndex : RowIndices)
844   Записывает в MaxSelectedRow значение FMath::Max(RowIndex, MaxSelectedRow)
847 Возвращает MaxSelectedRow < Chooser->ResultsStructs.Num() - 1
```

<a id="sym-124263"></a>

## UE::ChooserEditor::FChooserTableViewModel::IsRandomizeColumn

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 850 · function

```
bool UE::ChooserEditor::FChooserTableViewModel::IsRandomizeColumn(int32 ColumnIndex)
```

AST · строки 850–862

```
852 Объявляет — UChooserTable* Chooser = GetChooser();
854 Если (Chooser->ColumnsStructs.IsValidIndex(ColumnIndex))
856   Если (const FChooserColumnBase* Column = Chooser->ColumnsStructs[ColumnIndex].GetPtr<FChooserColumnBase>())
858     Возвращает (Column->IsRandomizeColumn())
861 Возвращает false
```

<a id="sym-124264"></a>

## UE::ChooserEditor::FChooserTableViewModel::CanMoveColumnLeft

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 864 · function

```
bool UE::ChooserEditor::FChooserTableViewModel::CanMoveColumnLeft(int32 ColumnIndex)
```

AST · строки 864–869

```
866 Объявляет — UChooserTable* Chooser = GetChooser();
868 Возвращает !IsRandomizeColumn(ColumnIndex) && ColumnIndex > 0
```

<a id="sym-124265"></a>

## UE::ChooserEditor::FChooserTableViewModel::MoveColumnLeft

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 871 · function

```
void UE::ChooserEditor::FChooserTableViewModel::MoveColumnLeft(int32 ColumnIndex)
```

AST · строки 871–877

```
873 Если (CanMoveColumnLeft(ColumnIndex))
875   Вызывает SelectColumn(GetChooser(), MoveColumn(ColumnIndex, ColumnIndex - 1))
```

<a id="sym-124266"></a>

## UE::ChooserEditor::FChooserTableViewModel::CanMoveColumnRight

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 879 · function

```
bool UE::ChooserEditor::FChooserTableViewModel::CanMoveColumnRight(int32 ColumnIndex)
```

AST · строки 879–897

```
881 Объявляет — UChooserTable* Chooser = GetChooser();
883 Если (Chooser->ColumnsStructs.IsValidIndex(ColumnIndex))
885   Если (IsRandomizeColumn(ColumnIndex))
887     Возвращает false
889   Объявляет — int32 NumColumns = Chooser->ColumnsStructs.Num();
890   Если (IsRandomizeColumn(NumColumns -1))
892     Операция — NumColumns--
894   Возвращает (ColumnIndex < NumColumns-1)
896 Возвращает false
```

<a id="sym-124267"></a>

## UE::ChooserEditor::FChooserTableViewModel::MoveColumnRight

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 899 · function

```
void UE::ChooserEditor::FChooserTableViewModel::MoveColumnRight(int32 ColumnIndex)
```

AST · строки 899–905

```
901 Если (CanMoveColumnRight(ColumnIndex))
903   Вызывает SelectColumn(GetChooser(), MoveColumn(ColumnIndex, ColumnIndex + 2))
```

<a id="sym-124268"></a>

## UE::ChooserEditor::DuplicateNestedChooser

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 907 · function

```
UChooserTable * UE::ChooserEditor::DuplicateNestedChooser(UChooserTable * Chooser,UChooserTable * NewOuter)
```

AST · строки 907–969

```
909 Объявляет — UChooserTable* RootTable = NewOuter->GetRootChooser();
910 Если (TObjectPtr<UObject>* FoundTable = RootTable->NestedObjects.FindByPredicate([Chooser](UObject* Object) { if (Cast<UChooserTable>(Object)) { return Object->GetName() == Chooser->GetName(); } return false; }))
920   Возвращает Cast<UChooserTable>(*FoundTable)
923 Объявляет — UChooserTable* NewTable = NewObject<UChooserTable>(NewOuter, Chooser->GetFName(), RF_Transactional);
924 Записывает в NewTable->ResultsStructs значение Chooser->ResultsStructs
925 Записывает в NewTable->DisabledRows значение Chooser->DisabledRows
928 Записывает в NewTable->RootChooser значение RootTable
929 Вызывает RootTable->AddNestedObject(NewTable)
932 Записывает в NewTable->ColumnsStructs значение Chooser->ColumnsStructs
933 Перебор — for (FInstancedStruct& ColumnData : NewTable->ColumnsStructs)
935   Объявляет — FChooserColumnBase& Column = ColumnData.GetMutable<FChooserColumnBase>();
936   Вызывает Column.Initialize(NewTable)
940 Перебор — for (FInstancedStruct& ColumnData : NewTable->ColumnsStructs)
942   Объявляет — FChooserColumnBase& Column = ColumnData.GetMutable<FChooserColumnBase>();
943   Вызывает Column.SetNumRows(0)
944   Вызывает Column.SetNumRows(Chooser->ResultsStructs.Num())
947 Цикл — for (int32 RowIndex = 0; RowIndex < Chooser->ResultsStructs.Num(); RowIndex++)
949   Цикл — for (int32 ColumnIndex = 0; ColumnIndex < NewTable->ColumnsStructs.Num(); ColumnIndex++)
951     Объявляет — FChooserColumnBase& SourceColumn = Chooser->ColumnsStructs[ColumnIndex].GetMutable<FChooserColumnBase>();
952     Объявляет — FChooserColumnBase& TargetColumn = NewTable->ColumnsStructs[ColumnIndex].GetMutable<FChooserColumnBase>();
953     Вызывает TargetColumn.CopyRow(SourceColumn, RowIndex, RowIndex)
957 Перебор — for (FInstancedStruct& ResultData : NewTable->ResultsStructs)
959   Если (FNestedChooser* NestedChooser = ResultData.GetMutablePtr<FNestedChooser>())
961     Если (NestedChooser->Chooser)
963       Записывает в NestedChooser->Chooser значение DuplicateNestedChooser(NestedChooser->Chooser, NewTable)
968 Возвращает NewTable
```

<a id="sym-124269"></a>

## UE::ChooserEditor::DuplicateNestedChooser::__anon449d7ae30102

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 911 · function

```
UE::ChooserEditor::DuplicateNestedChooser::__anon449d7ae30102(UObject* Object)
```

Лямбда AST · строки 911–917

```
910 Захват лямбды — [Chooser]
912 Если (Cast<UChooserTable>(Object))
914   Возвращает Object->GetName() == Chooser->GetName()
916 Возвращает false
```

<a id="sym-124270"></a>

## UE::ChooserEditor::FChooserTableViewModel::CopyRowsInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 971 · function

```
UChooserTable * UE::ChooserEditor::FChooserTableViewModel::CopyRowsInternal(TConstArrayView<int32> RowIndices)
```

AST · строки 971–1045

```
973 Объявляет — UChooserTable* CopyData = NewObject<UChooserTable>(GetTransientPackage());
975 Объявляет — UChooserTable* Chooser = GetChooser();
978 Записывает в CopyData->OutputObjectType значение RootChooser->OutputObjectType
979 Записывает в CopyData->ResultType значение RootChooser->ResultType
980 Записывает в CopyData->ContextData значение RootChooser->ContextData
982 Объявляет — TArray<int32> RowIndicesCopy;
983 Записывает в RowIndicesCopy значение RowIndices
984 Вызывает RowIndicesCopy.Sort()
987 Если (RowIndicesCopy.Num() > 0 && RowIndicesCopy[0] == ColumnWidget_SpecialIndex_Fallback)
989   Вызывает RowIndicesCopy.RemoveAt(0)
990   Записывает в CopyData->FallbackResult значение Chooser->FallbackResult
991   Если (FNestedChooser* CopiedNestedChooser = CopyData->FallbackResult.GetMutablePtr<FNestedChooser>())
994     Записывает в CopiedNestedChooser->Chooser значение DuplicateNestedChooser(CopiedNestedChooser->Chooser, CopyData)
998 Вызывает CopyData->ResultsStructs.SetNum(RowIndicesCopy.Num())
999 Вызывает CopyData->DisabledRows.SetNum(RowIndicesCopy.Num())
1003 Цикл — for (int32 RowIndex = 0; RowIndex < RowIndicesCopy.Num(); RowIndex++)
1005   Записывает в CopyData->ResultsStructs[RowIndex] значение Chooser->ResultsStructs[RowIndicesCopy[RowIndex]]
1006   Если (FNestedChooser* CopiedNestedChooser = CopyData->ResultsStructs[RowIndex].GetMutablePtr<FNestedChooser>())
1008     Если (CopiedNestedChooser->Chooser)
1011       Записывает в CopiedNestedChooser->Chooser значение DuplicateNestedChooser(CopiedNestedChooser->Chooser, CopyData)
1015   Записывает в CopyData->DisabledRows[RowIndex] значение Chooser->DisabledRows[RowIndicesCopy[RowIndex]]
1019 Записывает в CopyData->ColumnsStructs значение Chooser->ColumnsStructs
1020 Перебор — for (FInstancedStruct& ColumnData : CopyData->ColumnsStructs)
1022   Объявляет — FChooserColumnBase& Column = ColumnData.GetMutable<FChooserColumnBase>();
1023   Вызывает Column.Initialize(CopyData)
1027 Перебор — for (FInstancedStruct& ColumnData : CopyData->ColumnsStructs)
1029   Объявляет — FChooserColumnBase& Column = ColumnData.GetMutable<FChooserColumnBase>();
1030   Вызывает Column.SetNumRows(0)
1031   Вызывает Column.SetNumRows(RowIndicesCopy.Num())
1034 Цикл — for (int32 RowIndex = 0; RowIndex < RowIndicesCopy.Num(); RowIndex++)
1036   Цикл — for (int32 ColumnIndex = 0; ColumnIndex < CopyData->ColumnsStructs.Num(); ColumnIndex++)
1038     Объявляет — FChooserColumnBase& SourceColumn = Chooser->ColumnsStructs[ColumnIndex].GetMutable<FChooserColumnBase>();
1039     Объявляет — FChooserColumnBase& TargetColumn = CopyData->ColumnsStructs[ColumnIndex].GetMutable<FChooserColumnBase>();
1040     Вызывает TargetColumn.CopyRow(SourceColumn, RowIndicesCopy[RowIndex], RowIndex)
1044 Возвращает CopyData
```

<a id="sym-124271"></a>

## UE::ChooserEditor::FChooserTableViewModel::SetChooser

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 1047 · function

```
void UE::ChooserEditor::FChooserTableViewModel::SetChooser(UChooserTable * Chooser)
```

AST · строки 1047–1052

```
1049 Записывает в RootChooser значение Chooser->GetRootChooser()
1050 Записывает в CurrentChooser значение Chooser
1051 Вызывает RefreshAll()
```

<a id="sym-124272"></a>

## UE::ChooserEditor::FChooserTableViewModel::CopyColumnInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 1054 · function

```
UChooserTable * UE::ChooserEditor::FChooserTableViewModel::CopyColumnInternal(int32 ColumnIndex)
```

AST · строки 1054–1081

```
1056 Объявляет — UChooserTable* CopyData = NewObject<UChooserTable>(GetTransientPackage());
1058 Объявляет — UChooserTable* Chooser = GetChooser();
1061 Записывает в CopyData->OutputObjectType значение RootChooser->OutputObjectType
1062 Записывает в CopyData->ResultType значение RootChooser->ResultType
1063 Записывает в CopyData->ContextData значение RootChooser->ContextData
1068 Вызывает CopyData->ColumnsStructs.Add(Chooser->ColumnsStructs[ColumnIndex])
1069 Объявляет — FChooserColumnBase& SourceColumn = Chooser->ColumnsStructs[ColumnIndex].GetMutable<FChooserColumnBase>();
1070 Объявляет — FChooserColumnBase& CopiedColumn = CopyData->ColumnsStructs.Last().GetMutable<FChooserColumnBase>();
1071 Вызывает CopiedColumn.Initialize(CopyData)
1072 Вызывает CopiedColumn.SetNumRows(0)
1073 Вызывает CopiedColumn.SetNumRows(Chooser->ResultsStructs.Num())
1074 Цикл — for (int32 RowIndex = 0; RowIndex < Chooser->ResultsStructs.Num(); RowIndex++)
1076   Вызывает CopiedColumn.CopyRow(SourceColumn, RowIndex, RowIndex)
1078 Вызывает CopiedColumn.CopyFallback(SourceColumn)
1080 Возвращает CopyData
```

<a id="sym-124273"></a>

## UE::ChooserEditor::FChooserTableViewModel::CopyColumn

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 1083 · function

```
void UE::ChooserEditor::FChooserTableViewModel::CopyColumn(int32 ColumnIndex)
```

AST · строки 1083–1095

```
1085 Объявляет — UChooserTable* CopyData = CopyColumnInternal(ColumnIndex);
1088 Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
1091 Объявляет — FStringOutputDevice Archive;
1092 Объявляет — const FExportObjectInnerContext Context;
1093 Вызывает UExporter::ExportToOutputDevice(&Context,CopyData, nullptr, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false, CopyData->GetOuter())
1094 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Archive)
```

<a id="sym-124274"></a>

## UE::ChooserEditor::FChooserTableViewModel::CopyRows

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 1097 · function

```
void UE::ChooserEditor::FChooserTableViewModel::CopyRows(TConstArrayView<int32> RowsToCopy)
```

AST · строки 1097–1109

```
1099 Объявляет — UChooserTable* CopyData = CopyRowsInternal(RowsToCopy);
1102 Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
1105 Объявляет — FStringOutputDevice Archive;
1106 Объявляет — const FExportObjectInnerContext Context;
1107 Вызывает UExporter::ExportToOutputDevice(&Context,CopyData, nullptr, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false, CopyData->GetOuter())
1108 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Archive)
```

<a id="sym-124275"></a>

## UE::ChooserEditor::FChooserClipboardFactory::FChooserClipboardFactory

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 1115 · function

```
UE::ChooserEditor::FChooserClipboardFactory::FChooserClipboardFactory()
```

AST · строки 1115–1119

```
1116 Инициализирует — : FCustomizableTextObjectFactory(GWarn) , ClipboardContent(nullptr)
1118 Пустое тело функции.
```

<a id="sym-124276"></a>

## UE::ChooserEditor::FChooserClipboardFactory::CanCreateClass

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 1125 · function

```
bool UE::ChooserEditor::FChooserClipboardFactory::CanCreateClass(UClass * InObjectClass,bool & bOmitSubObjs) const
```

AST · строки 1125–1132

```
1127 Если (InObjectClass->IsChildOf(UChooserTable::StaticClass()))
1129   Возвращает true
1131 Возвращает false
```

<a id="sym-124277"></a>

## UE::ChooserEditor::FChooserClipboardFactory::ProcessConstructedObject

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 1134 · function

```
void UE::ChooserEditor::FChooserClipboardFactory::ProcessConstructedObject(UObject * CreatedObject)
```

AST · строки 1134–1148

```
1136 Если (CreatedObject->IsA<UChooserTable>())
1138   Записывает в ClipboardContent значение CastChecked<UChooserTable>(CreatedObject)
1140   Перебор — for (FInstancedStruct& ColumnData : ClipboardContent->ColumnsStructs)
1142     Если (FChooserColumnBase* Column = ColumnData.GetMutablePtr<FChooserColumnBase>())
1144       Вызывает Column->Initialize(ClipboardContent)
```

<a id="sym-124278"></a>

## UE::ChooserEditor::GetColumnName

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 1151 · function

```
FString UE::ChooserEditor::GetColumnName(FChooserColumnBase & Column)
```

AST · строки 1151–1158

```
1153 Если (FChooserParameterBase* InputValue = Column.GetInputValue())
1155   Возвращает InputValue->GetDebugName()
1157 Возвращает FString()
```

<a id="sym-124279"></a>

## UE::ChooserEditor::FChooserTableViewModel::PasteInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 1160 · function

```
void UE::ChooserEditor::FChooserTableViewModel::PasteInternal(UChooserTable * PastedContent,int32 PasteRowIndex)
```

AST · строки 1160–1369

```
1162 Объявляет — UChooserTable* Chooser = GetChooser();
1163 Вызывает Chooser->Modify()
1165 Если (PastedContent->ResultsStructs.IsEmpty() && !PastedContent->FallbackResult.IsValid())
1168   Объявляет — int32 InsertColumnIndex = Chooser->ColumnsStructs.Num();
1169   Если (CurrentSelectionType == ESelectionType::Column && SelectedColumn)
1171     Записывает в InsertColumnIndex значение FMath::Min(InsertColumnIndex, SelectedColumn->Column + 1)
1174   Если (Chooser->ColumnsStructs.Num() > 0 && Chooser->ColumnsStructs.Num() == InsertColumnIndex)
1177     Если (Chooser->ColumnsStructs.Last().Get<FChooserColumnBase>().IsRandomizeColumn())
1179       Операция — InsertColumnIndex--
1183   Объявляет — int32 CurrentInsertColumnIndex = InsertColumnIndex;
1184   Перебор — for (FInstancedStruct& ColumnData : PastedContent->ColumnsStructs)
1186     Объявляет — FChooserColumnBase& PastedColumn = ColumnData.GetMutable<FChooserColumnBase>();
1187     Вызывает Chooser->ColumnsStructs.Insert(ColumnData, CurrentInsertColumnIndex)
1188     Объявляет — FChooserColumnBase& Column = Chooser->ColumnsStructs[CurrentInsertColumnIndex].GetMutable<FChooserColumnBase>();
1189     Вызывает Column.Initialize(Chooser)
1190     Вызывает Column.SetNumRows(0)
1191     Вызывает Column.SetNumRows(Chooser->ResultsStructs.Num())
1192     Цикл — for (int32 RowIndex = 0; RowIndex < Chooser->ResultsStructs.Num(); RowIndex++)
1194       Вызывает Column.CopyRow(PastedColumn, RowIndex, RowIndex)
1196     Вызывает Column.CopyFallback(PastedColumn)
1197     Операция — ++CurrentInsertColumnIndex
1200   Вызывает SelectColumn(Chooser, InsertColumnIndex)
1202 Иначе
1205   Объявляет — int32 RowsToPaste = PastedContent->ResultsStructs.Num();
1208   Объявляет — int32 InsertIndex = Chooser->ResultsStructs.Num();
1210   Если (PasteRowIndex >=0)
1212     Записывает в InsertIndex значение PasteRowIndex
1214   Иначе
1216     Если (SelectedRows.Num() > 0)
1218       Записывает в InsertIndex значение SelectedRows[0]->Row
1219       Цикл — for(int32 SelectedRowIndex = 1; SelectedRowIndex < SelectedRows.Num(); SelectedRowIndex ++)
1221         Записывает в InsertIndex значение FMath::Max(InsertIndex, SelectedRows[SelectedRowIndex]->Row)
1223       Если (InsertIndex == ColumnWidget_SpecialIndex_Fallback)
1226         Записывает в InsertIndex значение Chooser->ResultsStructs.Num()
1228       Иначе
1230         Операция — InsertIndex++
1235   Если (PastedContent->ResultsStructs.Num() > 0)
1237     Вызывает Chooser->ResultsStructs.Insert(PastedContent->ResultsStructs, InsertIndex)
1238     Вызывает Chooser->DisabledRows.Insert(PastedContent->DisabledRows, InsertIndex)
1241     Перебор — for(FInstancedStruct& ColumnData : Chooser->ColumnsStructs)
1243       Объявляет — FChooserColumnBase& Column = ColumnData.GetMutable<FChooserColumnBase>();
1244       Вызывает Column.InsertRows(InsertIndex, RowsToPaste)
1247   Если (PastedContent->FallbackResult.IsValid())
1250     Записывает в Chooser->FallbackResult значение PastedContent->FallbackResult
1251     Если (FNestedChooser* NestedChooser = Chooser->FallbackResult.GetMutablePtr<FNestedChooser>())
1254       Записывает в NestedChooser->Chooser значение DuplicateNestedChooser(NestedChooser->Chooser, Chooser)
1258   Если (!PastedContent->NestedObjects.IsEmpty())
1261     Цикл — for (int32 ResultIndex = InsertIndex; ResultIndex < PastedContent->ResultsStructs.Num() + InsertIndex; ResultIndex++)
1263       Если (FNestedChooser* NestedChooser = Chooser->ResultsStructs[ResultIndex].GetMutablePtr<FNestedChooser>())
1265         Записывает в NestedChooser->Chooser значение DuplicateNestedChooser(NestedChooser->Chooser, Chooser)
1274   Объявляет — TArray<bool> MatchedTargetColumns;
1275   Вызывает MatchedTargetColumns.SetNum(Chooser->ColumnsStructs.Num())
1278   Объявляет — TArray<bool> MatchedSourceColumns;
1279   Вызывает MatchedSourceColumns.SetNum(PastedContent->ColumnsStructs.Num())
1281   Цикл — for(int32 SourceColumnIndex = 0; SourceColumnIndex < PastedContent->ColumnsStructs.Num(); SourceColumnIndex++)
1283     Объявляет — FInstancedStruct& PastedColumnData = PastedContent->ColumnsStructs[SourceColumnIndex];
1284     Объявляет — FChooserColumnBase& PastedColumn = PastedColumnData.GetMutable<FChooserColumnBase>();
1285     Объявляет — FString PastedColumnName = GetColumnName(PastedColumn);
1286     Цикл — for(int32 TargetColumnIndex = 0; TargetColumnIndex < Chooser->ColumnsStructs.Num(); TargetColumnIndex++)
1288       Если (!MatchedTargetColumns[TargetColumnIndex])
1290         Объявляет — FInstancedStruct& ColumnData = Chooser->ColumnsStructs[TargetColumnIndex];
1291         Если (ColumnData.GetScriptStruct() == PastedColumnData.GetScriptStruct())
1293           Объявляет — FChooserColumnBase& Column = ColumnData.GetMutable<FChooserColumnBase>();
1294           Объявляет — FString ColumnName = GetColumnName(Column);
1296           Если (ColumnName == PastedColumnName)
1298             Записывает в MatchedTargetColumns[TargetColumnIndex] значение true
1299             Записывает в MatchedSourceColumns[SourceColumnIndex] значение true
1302             Цикл — for (int32 i = 0; i < RowsToPaste; i++)
1304               Вызывает Column.CopyRow(PastedColumn, i, InsertIndex + i)
1307             Если (PastedContent->FallbackResult.IsValid())
1310               Вызывает Column.CopyFallback(PastedColumn)
1312             Выходит из ближайшего цикла или switch — break;
1321   Объявляет — int32 InsertColumnIndex = Chooser->ColumnsStructs.Num();
1322   Если (Chooser->ColumnsStructs.Num() > 0)
1325     Если (Chooser->ColumnsStructs.Last().Get<FChooserColumnBase>().IsRandomizeColumn())
1327       Операция — InsertColumnIndex--
1331   Цикл — for(int32 SourceColumnIndex = 0; SourceColumnIndex < PastedContent->ColumnsStructs.Num(); SourceColumnIndex++)
1333     Если (!MatchedSourceColumns[SourceColumnIndex])
1335       Объявляет — FInstancedStruct& PastedColumnData = PastedContent->ColumnsStructs[SourceColumnIndex];
1336       Объявляет — FChooserColumnBase& PastedColumn = PastedColumnData.GetMutable<FChooserColumnBase>();
1338       Вызывает Chooser->ColumnsStructs.Insert(PastedColumnData, InsertColumnIndex)
1339       Объявляет — FChooserColumnBase& Column = Chooser->ColumnsStructs[InsertColumnIndex].GetMutable<FChooserColumnBase>();
1340       Вызывает Column.Initialize(Chooser)
1341       Операция — InsertColumnIndex++
1342       Вызывает Column.SetNumRows(0)
1343       Вызывает Column.SetNumRows(Chooser->ResultsStructs.Num())
1344       Цикл — for (int32 i = 0; i < RowsToPaste; i++)
1346         Вызывает Column.CopyRow(PastedColumn, i, InsertIndex + i)
1351   Вызывает ClearSelectedRows()
1352   Вызывает RefreshAll()
1354   Объявляет — TArray<int32, TInlineAllocator<256>> SelectedIndices;
1355   Вызывает SelectedIndices.Reserve(RowsToPaste+1)
1358   Цикл — for (int32 i = 0; i < RowsToPaste; i++)
1360     Вызывает SelectedIndices.Add(InsertIndex + i)
1362   Если (PastedContent->FallbackResult.IsValid())
1364     Вызывает SelectedIndices.Add(ColumnWidget_SpecialIndex_Fallback)
1367   Вызывает SelectRows(SelectedIndices)
```

<a id="sym-124280"></a>

## UE::ChooserEditor::FChooserTableViewModel::Paste

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 1371 · function

```
void UE::ChooserEditor::FChooserTableViewModel::Paste()
```

AST · строки 1371–1390

```
1374 Объявляет — FString ClipboardText;
1375 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
1376 Объявляет — FChooserClipboardFactory Factory;
1378 Объявляет — UChooserTable* Chooser = GetChooser();
1380 Если (Factory.CanCreateObjectsFromText(ClipboardText))
1382   Вызывает Factory.ProcessBuffer((UObject*)GetTransientPackage(), RF_Transactional, ClipboardText)
1383   Если (UChooserTable* PastedContent = Factory.ClipboardContent)
1385     Объявляет — FScopedTransaction Transaction(LOCTEXT("Paste Chooser Data", "Paste Chooser Data"));
1386     Вызывает PasteInternal(PastedContent)
1387     Вызывает RefreshAll()
```

<a id="sym-124281"></a>

## UE::ChooserEditor::FChooserTableViewModel::CanPaste

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 1393 · function

```
bool UE::ChooserEditor::FChooserTableViewModel::CanPaste() const
```

AST · строки 1393–1400

```
1396 Объявляет — FString ClipboardText;
1397 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
1398 Объявляет — FChooserClipboardFactory Factory;
1399 Возвращает Factory.CanCreateObjectsFromText(ClipboardText)
```

<a id="sym-124282"></a>

## UE::ChooserEditor::FChooserTableViewModel::SelectColumn

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 1404 · function

```
void UE::ChooserEditor::FChooserTableViewModel::SelectColumn(UChooserTable * ChooserEditor,int32 Index)
```

AST · строки 1404–1423

```
1406 Вызывает ClearSelectedRows()
1408 Объявляет — UChooserTable* Chooser = GetChooser();
1409 Если (Chooser->ColumnsStructs.IsValidIndex(Index))
1411   Если (SelectedColumn == nullptr)
1413     Записывает в SelectedColumn значение TStrongObjectPtr(NewObject<UChooserColumnDetails>(RootChooser, NAME_None, RF_Transactional | RF_Transient))
1416   Записывает в SelectedColumn->Chooser значение Chooser
1417   Записывает в SelectedColumn->Column значение Index
1419   Вызывает ShowDetailsDelegate.ExecuteIfBound({SelectedColumn.Get()})
1421   Записывает в CurrentSelectionType значение ESelectionType::Column
```

<a id="sym-124283"></a>

## UE::ChooserEditor::FChooserTableViewModel::ClearSelectedColumn

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 1425 · function

```
void UE::ChooserEditor::FChooserTableViewModel::ClearSelectedColumn()
```

AST · строки 1425–1432

```
1427 Объявляет — UChooserTable* Chooser = GetChooser();
1428 Если (CurrentSelectionType == ESelectionType::Column && SelectedColumn)
1430   Записывает в SelectedColumn->Column значение INDEX_NONE
```

<a id="sym-124284"></a>

## UE::ChooserEditor::FChooserTableViewModel::SelectRootProperties

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 1434 · function

```
void UE::ChooserEditor::FChooserTableViewModel::SelectRootProperties()
```

AST · строки 1434–1442

```
1436 Вызывает ClearSelectedColumn()
1437 Вызывает ClearSelectedRows()
1439 Вызывает ShowDetailsDelegate.ExecuteIfBound( { GetRootChooser() } )
1441 Записывает в CurrentSelectionType значение ESelectionType::Root
```

<a id="sym-124285"></a>

## UE::ChooserEditor::FChooserTableViewModel::SetSelectedRows

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 1444 · function

```
void UE::ChooserEditor::FChooserTableViewModel::SetSelectedRows(const TConstArrayView<int32> & Rows)
```

AST · строки 1444–1458

```
1446 Вызывает ClearSelectedColumn()
1447 Вызывает SetCurrentSelectionType(FChooserTableViewModel::ESelectionType::Rows)
1448 Записывает в SelectedRowIndices значение Rows
1450 Объявляет — UChooserTable* Chooser = GetChooser();
1451 Вызывает SelectedRowIndices.RemoveAll([Chooser](int32 Index) { // remove any special indices except the fallback row return !(Chooser->ResultsStructs.IsValidIndex(Index) || Index == ColumnWidget_SpecialIndex_Fallback); })
1457 Вызывает RefreshRowSelectionDetails()
```

<a id="sym-124286"></a>

## UE::ChooserEditor::FChooserTableViewModel::SetSelectedRows::__anon449d7ae30202

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 1452 · function

```
UE::ChooserEditor::FChooserTableViewModel::SetSelectedRows::__anon449d7ae30202(int32 Index)
```

Лямбда AST · строки 1452–1455

```
1451 Захват лямбды — [Chooser]
1454 Возвращает !(Chooser->ResultsStructs.IsValidIndex(Index) || Index == ColumnWidget_SpecialIndex_Fallback)
```

<a id="sym-124287"></a>

## UE::ChooserEditor::FChooserTableViewModel::SelectRows

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 1460 · function

```
void UE::ChooserEditor::FChooserTableViewModel::SelectRows(const TConstArrayView<int32> & Rows)
```

Передаёт управление SelectRowsDelegate.ExecuteIfBound с аргументами Rows. Сам вызов записан как отдельная инструкция.

AST · строки 1460–1463

```
1462 Вызывает SelectRowsDelegate.ExecuteIfBound(Rows)
```

<a id="sym-124288"></a>

## UE::ChooserEditor::FChooserTableViewModel::RefreshAssetRegistry

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 1465 · function

```
void UE::ChooserEditor::FChooserTableViewModel::RefreshAssetRegistry()
```

AST · строки 1465–1472

```
1467 Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
1470   Вызывает AssetRegistry->AssetUpdateTags(RootChooser, EAssetRegistryTagsCaller::Fast)
```

<a id="sym-124289"></a>

## UE::ChooserEditor::FChooserTableViewModel::ClearSelectedRows

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 1474 · function

```
void UE::ChooserEditor::FChooserTableViewModel::ClearSelectedRows()
```

Передаёт управление SelectRows с аргументами {}. Сам вызов записан как отдельная инструкция.

AST · строки 1474–1477

```
1476 Вызывает SelectRows({})
```

<a id="sym-124290"></a>

## UE::ChooserEditor::FChooserTableViewModel::IsRowSelected

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 1479 · function

```
bool UE::ChooserEditor::FChooserTableViewModel::IsRowSelected(int32 RowIndex)
```

AST · строки 1479–1489

```
1481 Перебор — for(auto& SelectedRow:SelectedRows)
1483   Если (SelectedRow->Row == RowIndex)
1485     Возвращает true
1488 Возвращает false
```

<a id="sym-124291"></a>

## UE::ChooserEditor::FChooserTableViewModel::IsColumnSelected

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 1491 · function

```
bool UE::ChooserEditor::FChooserTableViewModel::IsColumnSelected(int32 ColumnIndex)
```

AST · строки 1491–1494

```
1493 Возвращает (CurrentSelectionType == ESelectionType::Column && SelectedColumn && SelectedColumn->Column == ColumnIndex)
```

<a id="sym-124292"></a>

## UE::ChooserEditor::FChooserTableViewModel::MakeDebugTargetMenu

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 1496 · function

```
void UE::ChooserEditor::FChooserTableViewModel::MakeDebugTargetMenu(UToolMenu * InToolMenu)
```

AST · строки 1496–1576

```
1498 Объявляет — static FName SectionName = "Select Debug Target";
1499 Записывает в InToolMenu->bSearchable значение true
1501 Вызывает InToolMenu->AddMenuEntry( SectionName, FToolMenuEntry::InitMenuEntry( "None", LOCTEXT("None", "None"), LOCTEXT("None Tooltip", "Clear selected debug target"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { UChooserTable* Chooser = GetRootChooser(); Chooser->ResetDebugTarget(); if (Chooser->GetEnableDebugTesting()) { Chooser->SetEnableDebugTesting(false); Chooser->SetDebugTestValuesValid(false); RefreshAll(); } }), FCanExecuteAction() ) ))
1524 Вызывает InToolMenu->AddMenuEntry( SectionName, FToolMenuEntry::InitMenuEntry( "Manual", LOCTEXT("Manual Testing", "Manual Testing"), LOCTEXT("Manual Tooltip", "Test the chooser by manually entering values for each column"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { UChooserTable* Chooser = GetRootChooser(); Chooser->ResetDebugTarget(); if (!Chooser->GetEnableDebugTesting()) { Chooser->SetEnableDebugTesting(true); Chooser->SetDebugTestValuesValid(true); RefreshAll(); } }), FCanExecuteAction() ) ))
1547 Объявляет — const UChooserTable* Chooser = GetRootChooser();
1549 Вызывает Chooser->IterateRecentContextObjects([this, InToolMenu](const FString& ObjectName) { InToolMenu->AddMenuEntry( SectionName, FToolMenuEntry::InitMenuEntry( FName(ObjectName), FText::FromString(ObjectName), LOCTEXT("Select Object ToolTip", "Select this object as the debug target"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, ObjectName]() { UChooserTable* Chooser = GetRootChooser(); Chooser->SetDebugTarget(ObjectName); Chooser->SetDebugTestValuesValid(false); if (!Chooser->GetEnableDebugTesting()) { Chooser->SetEnableDebugTesting(true); RefreshAll(); } }), FCanExecuteAction() ) )); } )
```

<a id="sym-124293"></a>

## UE::ChooserEditor::FChooserTableViewModel::MakeDebugTargetMenu::__anon449d7ae30302

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 1510 · function

```
UE::ChooserEditor::FChooserTableViewModel::MakeDebugTargetMenu::__anon449d7ae30302()
```

Лямбда AST · строки 1510–1519

```
1509 Захват лямбды — [this]
1511 Объявляет — UChooserTable* Chooser = GetRootChooser();
1512 Вызывает Chooser->ResetDebugTarget()
1513 Если (Chooser->GetEnableDebugTesting())
1515   Вызывает Chooser->SetEnableDebugTesting(false)
1516   Вызывает Chooser->SetDebugTestValuesValid(false)
1517   Вызывает RefreshAll()
```

<a id="sym-124294"></a>

## UE::ChooserEditor::FChooserTableViewModel::MakeDebugTargetMenu::__anon449d7ae30402

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 1533 · function

```
UE::ChooserEditor::FChooserTableViewModel::MakeDebugTargetMenu::__anon449d7ae30402()
```

Лямбда AST · строки 1533–1542

```
1532 Захват лямбды — [this]
1534 Объявляет — UChooserTable* Chooser = GetRootChooser();
1535 Вызывает Chooser->ResetDebugTarget()
1536 Если (!Chooser->GetEnableDebugTesting())
1538   Вызывает Chooser->SetEnableDebugTesting(true)
1539   Вызывает Chooser->SetDebugTestValuesValid(true)
1540   Вызывает RefreshAll()
```

<a id="sym-124295"></a>

## UE::ChooserEditor::FChooserTableViewModel::MakeDebugTargetMenu::__anon449d7ae30502

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 1550 · function

```
UE::ChooserEditor::FChooserTableViewModel::MakeDebugTargetMenu::__anon449d7ae30502(const FString& ObjectName)
```

Лямбда AST · строки 1550–1573

```
1549 Захват лямбды — [this, InToolMenu]
1551 Вызывает InToolMenu->AddMenuEntry( SectionName, FToolMenuEntry::InitMenuEntry( FName(ObjectName), FText::FromString(ObjectName), LOCTEXT("Select Object ToolTip", "Select this object as the debug target"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, ObjectName]() { UChooserTable* Chooser = GetRootChooser(); Chooser->SetDebugTarget(ObjectName); Chooser->SetDebugTestValuesValid(false); if (!Chooser->GetEnableDebugTesting()) { Chooser->SetEnableDebugTesting(true); RefreshAll(); } }), FCanExecuteAction() ) ))
```

<a id="sym-124296"></a>

## UE::ChooserEditor::FChooserTableViewModel::MakeDebugTargetMenu::__anon449d7ae30502::__anon449d7ae30602

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.cpp, строка 1560 · function

```
UE::ChooserEditor::FChooserTableViewModel::MakeDebugTargetMenu::__anon449d7ae30502::__anon449d7ae30602()
```

Лямбда AST · строки 1560–1569

```
1559 Захват лямбды — [this, ObjectName]
1561 Объявляет — UChooserTable* Chooser = GetRootChooser();
1562 Вызывает Chooser->SetDebugTarget(ObjectName)
1563 Вызывает Chooser->SetDebugTestValuesValid(false)
1564 Если (!Chooser->GetEnableDebugTesting())
1566   Вызывает Chooser->SetEnableDebugTesting(true)
1567   Вызывает RefreshAll()
```

<a id="sym-124297"></a>

## UE::ChooserEditor::DECLARE_DELEGATE

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 41 · prototype

```
UE::ChooserEditor::DECLARE_DELEGATE(FRefreshTable)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (FRefreshTable). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-124298"></a>

## UE::ChooserEditor::DECLARE_DELEGATE_OneParam

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 42 · prototype

```
UE::ChooserEditor::DECLARE_DELEGATE_OneParam(FSelectRows,TConstArrayView<int32>)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (FSelectRows,TConstArrayView<int32>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-124299"></a>

## UE::ChooserEditor::FChooserTableViewModel::FChooserTableViewModel

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 48 · prototype

```
UE::ChooserEditor::FChooserTableViewModel::FChooserTableViewModel(UChooserTable * Chooser)
```

[Разбор связанной реализации](symbols-0125.md#sym-124225)

<a id="sym-124300"></a>

## UE::ChooserEditor::FChooserTableViewModel::OpenObject

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 50 · function

```
void UE::ChooserEditor::FChooserTableViewModel::OpenObject(UObject * Object)
```

Передаёт управление OpenObjectDelegate.ExecuteIfBound с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает OpenObjectDelegate.ExecuteIfBound(Object)
```

<a id="sym-124301"></a>

## UE::ChooserEditor::FChooserTableViewModel::SetOpenObjectDelegate

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 56 · function

```
void UE::ChooserEditor::FChooserTableViewModel::SetOpenObjectDelegate(FOpenObject InOpenObjectDelegate)
```

Выполняет присваивание OpenObjectDelegate из InOpenObjectDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–59

```
58 Записывает в OpenObjectDelegate значение InOpenObjectDelegate
```

<a id="sym-124302"></a>

## UE::ChooserEditor::FChooserTableViewModel::SetShowDetailsDelegate

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 61 · function

```
void UE::ChooserEditor::FChooserTableViewModel::SetShowDetailsDelegate(FShowDetails InShowDetailsDelegate)
```

Выполняет присваивание ShowDetailsDelegate из InShowDetailsDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в ShowDetailsDelegate значение InShowDetailsDelegate
```

<a id="sym-124303"></a>

## UE::ChooserEditor::FChooserTableViewModel::RegisterMenus

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 66 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::RegisterMenus(TSharedPtr<FUICommandList> CommandList)
```

[Разбор связанной реализации](symbols-0125.md#sym-124222)

<a id="sym-124304"></a>

## UE::ChooserEditor::FChooserTableViewModel::GetRootChooser

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 68 · function

```
const UChooserTable * UE::ChooserEditor::FChooserTableViewModel::GetRootChooser() const
```

AST · строки 68–68

```
68 Возвращает RootChooser
```

<a id="sym-124305"></a>

## UE::ChooserEditor::FChooserTableViewModel::GetRootChooser

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 69 · function

```
UChooserTable * UE::ChooserEditor::FChooserTableViewModel::GetRootChooser()
```

AST · строки 69–69

```
69 Возвращает RootChooser
```

<a id="sym-124306"></a>

## UE::ChooserEditor::FChooserTableViewModel::GetChooser

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 71 · function

```
UChooserTable * UE::ChooserEditor::FChooserTableViewModel::GetChooser()
```

AST · строки 71–71

```
71 Возвращает CurrentChooser
```

<a id="sym-124307"></a>

## UE::ChooserEditor::FChooserTableViewModel::GetChooser

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 72 · function

```
const UChooserTable * UE::ChooserEditor::FChooserTableViewModel::GetChooser() const
```

AST · строки 72–72

```
72 Возвращает CurrentChooser
```

<a id="sym-124308"></a>

## UE::ChooserEditor::FChooserTableViewModel::RefreshAll

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 74 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::RefreshAll()
```

[Разбор связанной реализации](symbols-0125.md#sym-124226)

<a id="sym-124309"></a>

## UE::ChooserEditor::FChooserTableViewModel::SetChooser

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 76 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::SetChooser(UChooserTable * Chooser)
```

[Разбор связанной реализации](symbols-0125.md#sym-124271)

<a id="sym-124310"></a>

## UE::ChooserEditor::FChooserTableViewModel::AutoPopulateAll

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 78 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::AutoPopulateAll()
```

[Разбор связанной реализации](symbols-0125.md#sym-124249)

<a id="sym-124311"></a>

## UE::ChooserEditor::FChooserTableViewModel::SelectRootProperties

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 80 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::SelectRootProperties()
```

[Разбор связанной реализации](symbols-0125.md#sym-124284)

<a id="sym-124312"></a>

## UE::ChooserEditor::FChooserTableViewModel::MakeDebugTargetMenu

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 82 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::MakeDebugTargetMenu(UToolMenu * InToolMenu)
```

[Разбор связанной реализации](symbols-0125.md#sym-124292)

<a id="sym-124313"></a>

## UE::ChooserEditor::FChooserTableViewModel::NotifyPreChange

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 85 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0125.md#sym-124230)

Комментарий исходника

```
Begin FNotifyHook Interface
```

<a id="sym-124314"></a>

## UE::ChooserEditor::FChooserTableViewModel::NotifyPostChange

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 86 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0125.md#sym-124231)

<a id="sym-124315"></a>

## UE::ChooserEditor::FChooserTableViewModel::GetNumRows

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 88 · prototype

```
int32 UE::ChooserEditor::FChooserTableViewModel::GetNumRows() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124261)

<a id="sym-124316"></a>

## UE::ChooserEditor::FChooserTableViewModel::AreRowsDisabled

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 90 · prototype

```
bool UE::ChooserEditor::FChooserTableViewModel::AreRowsDisabled(TConstArrayView<int32> RowIndices) const
```

[Разбор связанной реализации](symbols-0125.md#sym-124254)

<a id="sym-124317"></a>

## UE::ChooserEditor::FChooserTableViewModel::IsColumnDisabled

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 91 · prototype

```
bool UE::ChooserEditor::FChooserTableViewModel::IsColumnDisabled(int32 ColumnIndex) const
```

[Разбор связанной реализации](symbols-0125.md#sym-124253)

<a id="sym-124318"></a>

## UE::ChooserEditor::FChooserTableViewModel::ToggleDisableRows

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 92 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::ToggleDisableRows(TConstArrayView<int32> RowIndices)
```

[Разбор связанной реализации](symbols-0125.md#sym-124256)

<a id="sym-124319"></a>

## UE::ChooserEditor::FChooserTableViewModel::ToggleDisableColumn

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 93 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::ToggleDisableColumn(int32 ColumnIndex)
```

[Разбор связанной реализации](symbols-0125.md#sym-124255)

<a id="sym-124320"></a>

## UE::ChooserEditor::FChooserTableViewModel::DuplicateColumn

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 94 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::DuplicateColumn(int32 ColumnIndex)
```

[Разбор связанной реализации](symbols-0125.md#sym-124257)

<a id="sym-124321"></a>

## UE::ChooserEditor::FChooserTableViewModel::DuplicateRows

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 95 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::DuplicateRows(TConstArrayView<int32> RowIndices)
```

[Разбор связанной реализации](symbols-0125.md#sym-124258)

<a id="sym-124322"></a>

## UE::ChooserEditor::FChooserTableViewModel::HasFallbackSelected

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 96 · prototype

```
bool UE::ChooserEditor::FChooserTableViewModel::HasFallbackSelected()
```

[Разбор связанной реализации](symbols-0125.md#sym-124259)

<a id="sym-124323"></a>

## UE::ChooserEditor::FChooserTableViewModel::IsRandomizeColumn

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 98 · prototype

```
bool UE::ChooserEditor::FChooserTableViewModel::IsRandomizeColumn(int32 ColumnIndex)
```

[Разбор связанной реализации](symbols-0125.md#sym-124263)

<a id="sym-124324"></a>

## UE::ChooserEditor::FChooserTableViewModel::CanMoveRowsUp

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 100 · prototype

```
bool UE::ChooserEditor::FChooserTableViewModel::CanMoveRowsUp(TConstArrayView<int32> RowIndices)
```

[Разбор связанной реализации](symbols-0125.md#sym-124260)

<a id="sym-124325"></a>

## UE::ChooserEditor::FChooserTableViewModel::CanMoveRowsDown

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 101 · prototype

```
bool UE::ChooserEditor::FChooserTableViewModel::CanMoveRowsDown(TConstArrayView<int32> RowIndices)
```

[Разбор связанной реализации](symbols-0125.md#sym-124262)

<a id="sym-124326"></a>

## UE::ChooserEditor::FChooserTableViewModel::CanMoveColumnLeft

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 102 · prototype

```
bool UE::ChooserEditor::FChooserTableViewModel::CanMoveColumnLeft(int32 ColumnIndex)
```

[Разбор связанной реализации](symbols-0125.md#sym-124264)

<a id="sym-124327"></a>

## UE::ChooserEditor::FChooserTableViewModel::MoveColumnLeft

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 103 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::MoveColumnLeft(int32 ColumnIndex)
```

[Разбор связанной реализации](symbols-0125.md#sym-124265)

<a id="sym-124328"></a>

## UE::ChooserEditor::FChooserTableViewModel::CanMoveColumnRight

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 104 · prototype

```
bool UE::ChooserEditor::FChooserTableViewModel::CanMoveColumnRight(int32 ColumnIndex)
```

[Разбор связанной реализации](symbols-0125.md#sym-124266)

<a id="sym-124329"></a>

## UE::ChooserEditor::FChooserTableViewModel::MoveColumnRight

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 105 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::MoveColumnRight(int32 ColumnIndex)
```

[Разбор связанной реализации](symbols-0125.md#sym-124267)

<a id="sym-124330"></a>

## UE::ChooserEditor::FChooserTableViewModel::CopyColumn

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 107 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::CopyColumn(int32 ColumnIndex)
```

[Разбор связанной реализации](symbols-0125.md#sym-124273)

<a id="sym-124331"></a>

## UE::ChooserEditor::FChooserTableViewModel::CopyRows

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 108 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::CopyRows(TConstArrayView<int> RowIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-124332"></a>

## UE::ChooserEditor::FChooserTableViewModel::RemoveDisabledData

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 110 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::RemoveDisabledData()
```

[Разбор связанной реализации](symbols-0125.md#sym-124232)

<a id="sym-124333"></a>

## UE::ChooserEditor::FChooserTableViewModel::CanAutoPopulateColumn

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 112 · prototype

```
bool UE::ChooserEditor::FChooserTableViewModel::CanAutoPopulateColumn(int32 ColumnIndex) const
```

[Разбор связанной реализации](symbols-0125.md#sym-124247)

<a id="sym-124334"></a>

## UE::ChooserEditor::FChooserTableViewModel::CanAutoPopulateRows

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 113 · prototype

```
bool UE::ChooserEditor::FChooserTableViewModel::CanAutoPopulateRows() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124248)

<a id="sym-124335"></a>

## UE::ChooserEditor::FChooserTableViewModel::AutoPopulateColumn

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 114 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::AutoPopulateColumn(int32 ColumnIndex)
```

[Разбор связанной реализации](symbols-0125.md#sym-124243)

<a id="sym-124336"></a>

## UE::ChooserEditor::FChooserTableViewModel::AutoPopulateRows

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 115 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::AutoPopulateRows(TConstArrayView<int> RowIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-124337"></a>

## UE::ChooserEditor::FChooserTableViewModel::AutoPopulateRow

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 116 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::AutoPopulateRow(int32 Index)
```

[Разбор связанной реализации](symbols-0125.md#sym-124246)

<a id="sym-124338"></a>

## UE::ChooserEditor::FChooserTableViewModel::ClearSelectedColumn

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 118 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::ClearSelectedColumn()
```

[Разбор связанной реализации](symbols-0125.md#sym-124283)

<a id="sym-124339"></a>

## UE::ChooserEditor::FChooserTableViewModel::DeleteColumn

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 119 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::DeleteColumn(int32 Index)
```

[Разбор связанной реализации](symbols-0125.md#sym-124239)

<a id="sym-124340"></a>

## UE::ChooserEditor::FChooserTableViewModel::AddColumn

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 120 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::AddColumn(const UScriptStruct * ColumnType)
```

[Разбор связанной реализации](symbols-0125.md#sym-124236)

<a id="sym-124341"></a>

## UE::ChooserEditor::FChooserTableViewModel::DeleteRows

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 123 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::DeleteRows(TConstArrayView<int32> RowsToDelete)
```

[Разбор связанной реализации](symbols-0125.md#sym-124240)

<a id="sym-124342"></a>

## UE::ChooserEditor::FChooserTableViewModel::DeleteRowsInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 124 · prototype

```
int32 UE::ChooserEditor::FChooserTableViewModel::DeleteRowsInternal(TConstArrayView<int32> RowsToDelete,int32 RowIndexToRemember=0)
```

[Разбор связанной реализации](symbols-0125.md#sym-124241)

<a id="sym-124343"></a>

## UE::ChooserEditor::FChooserTableViewModel::MoveRows

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 126 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::MoveRows(TConstArrayView<int32> RowIndices,int32 TargetIndex)
```

[Разбор связанной реализации](symbols-0125.md#sym-124242)

<a id="sym-124344"></a>

## UE::ChooserEditor::FChooserTableViewModel::MoveColumn

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 127 · prototype

```
int32 UE::ChooserEditor::FChooserTableViewModel::MoveColumn(int32 SourceIndex,int32 TargetIndex)
```

[Разбор связанной реализации](symbols-0125.md#sym-124233)

<a id="sym-124345"></a>

## UE::ChooserEditor::FChooserTableViewModel::Paste

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 128 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::Paste()
```

[Разбор связанной реализации](symbols-0125.md#sym-124280)

<a id="sym-124346"></a>

## UE::ChooserEditor::FChooserTableViewModel::CanPaste

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 129 · prototype

```
bool UE::ChooserEditor::FChooserTableViewModel::CanPaste() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124281)

<a id="sym-124347"></a>

## UE::ChooserEditor::FChooserTableViewModel::RefreshRowSelectionDetails

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 136 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::RefreshRowSelectionDetails()
```

[Разбор связанной реализации](symbols-0125.md#sym-124237)

<a id="sym-124348"></a>

## UE::ChooserEditor::FChooserTableViewModel::GetCurrentSelectionType

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 137 · function

```
ESelectionType UE::ChooserEditor::FChooserTableViewModel::GetCurrentSelectionType() const
```

AST · строки 137–137

```
137 Возвращает CurrentSelectionType
```

<a id="sym-124349"></a>

## UE::ChooserEditor::FChooserTableViewModel::SetCurrentSelectionType

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 138 · function

```
void UE::ChooserEditor::FChooserTableViewModel::SetCurrentSelectionType(ESelectionType SelectionType)
```

Выполняет присваивание CurrentSelectionType из SelectionType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–138

```
138 Записывает в CurrentSelectionType значение SelectionType
```

<a id="sym-124350"></a>

## UE::ChooserEditor::FChooserTableViewModel::RefreshAssetRegistry

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 140 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::RefreshAssetRegistry()
```

[Разбор связанной реализации](symbols-0125.md#sym-124288)

<a id="sym-124351"></a>

## UE::ChooserEditor::FChooserTableViewModel::ClearSelectedRows

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 142 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::ClearSelectedRows()
```

[Разбор связанной реализации](symbols-0125.md#sym-124289)

<a id="sym-124352"></a>

## UE::ChooserEditor::FChooserTableViewModel::SelectRows

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 143 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::SelectRows(const TConstArrayView<int32> & Rows)
```

[Разбор связанной реализации](symbols-0125.md#sym-124287)

<a id="sym-124353"></a>

## UE::ChooserEditor::FChooserTableViewModel::SelectColumn

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 144 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::SelectColumn(UChooserTable * Chooser,int32 Index)
```

[Разбор связанной реализации](symbols-0125.md#sym-124282)

<a id="sym-124354"></a>

## UE::ChooserEditor::FChooserTableViewModel::IsRowSelected

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 145 · prototype

```
bool UE::ChooserEditor::FChooserTableViewModel::IsRowSelected(int32 RowIndex)
```

[Разбор связанной реализации](symbols-0125.md#sym-124290)

<a id="sym-124355"></a>

## UE::ChooserEditor::FChooserTableViewModel::IsColumnSelected

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 146 · prototype

```
bool UE::ChooserEditor::FChooserTableViewModel::IsColumnSelected(int32 ColumnIndex)
```

[Разбор связанной реализации](symbols-0125.md#sym-124291)

<a id="sym-124356"></a>

## UE::ChooserEditor::FChooserTableViewModel::HasSelection

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 147 · prototype

```
bool UE::ChooserEditor::FChooserTableViewModel::HasSelection() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124250)

<a id="sym-124357"></a>

## UE::ChooserEditor::FChooserTableViewModel::HasRowsSelected

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 148 · prototype

```
bool UE::ChooserEditor::FChooserTableViewModel::HasRowsSelected() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124251)

<a id="sym-124358"></a>

## UE::ChooserEditor::FChooserTableViewModel::HasColumnSelected

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 149 · prototype

```
bool UE::ChooserEditor::FChooserTableViewModel::HasColumnSelected() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124252)

<a id="sym-124359"></a>

## UE::ChooserEditor::FChooserTableViewModel::SetSelectedRows

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 151 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::SetSelectedRows(const TConstArrayView<int32> & Rows)
```

[Разбор связанной реализации](symbols-0125.md#sym-124285)

<a id="sym-124360"></a>

## UE::ChooserEditor::FChooserTableViewModel::GetSelectedColumn

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 153 · function

```
int32 UE::ChooserEditor::FChooserTableViewModel::GetSelectedColumn()
```

AST · строки 153–160

```
155 Если (SelectedColumn)
157   Возвращает SelectedColumn->Column
159 Возвращает INDEX_NONE
```

<a id="sym-124361"></a>

## UE::ChooserEditor::FChooserTableViewModel::GetSelectedRows

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 162 · function

```
TConstArrayView<int32> UE::ChooserEditor::FChooserTableViewModel::GetSelectedRows() const
```

AST · строки 162–165

```
164 Возвращает SelectedRowIndices
```

<a id="sym-124362"></a>

## UE::ChooserEditor::FChooserTableViewModel::CopyColumnInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 181 · prototype

```
UChooserTable * UE::ChooserEditor::FChooserTableViewModel::CopyColumnInternal(int32 ColumnIndex)
```

[Разбор связанной реализации](symbols-0125.md#sym-124272)

<a id="sym-124363"></a>

## UE::ChooserEditor::FChooserTableViewModel::CopyRowsInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 182 · prototype

```
UChooserTable * UE::ChooserEditor::FChooserTableViewModel::CopyRowsInternal(TConstArrayView<int32> RowIndices)
```

[Разбор связанной реализации](symbols-0125.md#sym-124270)

<a id="sym-124364"></a>

## UE::ChooserEditor::FChooserTableViewModel::PasteInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 183 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::PasteInternal(UChooserTable * PasteObject,int32 PasteRowIndex=-1)
```

[Разбор связанной реализации](symbols-0125.md#sym-124279)

<a id="sym-124365"></a>

## UE::ChooserEditor::FChooserTableViewModel::UpdateTableRows

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 185 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::UpdateTableRows()
```

[Разбор связанной реализации](symbols-0125.md#sym-124238)

<a id="sym-124366"></a>

## UE::ChooserEditor::FChooserTableViewModel::UpdateTableColumns

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 186 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::UpdateTableColumns()
```

[Разбор связанной реализации](symbols-0125.md#sym-124234)

<a id="sym-124367"></a>

## UE::ChooserEditor::FChooserTableViewModel::QueueRowTransaction

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 188 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::QueueRowTransaction(UChooserRowDetails * RowDetails)
```

[Разбор связанной реализации](symbols-0125.md#sym-124235)

<a id="sym-124368"></a>

## UE::ChooserEditor::FChooserTableViewModel::OnObjectsTransacted

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 189 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::OnObjectsTransacted(UObject * Object,const FTransactionObjectEvent & Event)
```

[Разбор связанной реализации](symbols-0125.md#sym-124223)

<a id="sym-124369"></a>

## UE::ChooserEditor::FChooserTableViewModel::MatchesContext

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 192 · prototype

```
bool UE::ChooserEditor::FChooserTableViewModel::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

[Разбор связанной реализации](symbols-0125.md#sym-124227)

Комментарий исходника

```
FEditorUndoClient Interface
```

<a id="sym-124370"></a>

## UE::ChooserEditor::FChooserTableViewModel::PostUndo

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 193 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0125.md#sym-124228)

<a id="sym-124371"></a>

## UE::ChooserEditor::FChooserTableViewModel::PostRedo

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 194 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0125.md#sym-124229)

<a id="sym-124372"></a>

## UE::ChooserEditor::FChooserTableViewModel::AutoPopulateColumn

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 197 · prototype

```
void UE::ChooserEditor::FChooserTableViewModel::AutoPopulateColumn(FChooserColumnBase & Column)
```

[Разбор связанной реализации](symbols-0125.md#sym-124244)

<a id="sym-124373"></a>

## UE::ChooserEditor::FChooserTableViewModel::HandleTicker

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTableViewModel.h, строка 199 · prototype

```
bool UE::ChooserEditor::FChooserTableViewModel::HandleTicker(float DeltaTime)
```

[Разбор связанной реализации](symbols-0125.md#sym-124224)

<a id="sym-124374"></a>

## FChooserTraceModule::GetModuleInfo

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTraceModule.cpp, строка 9 · function

```
void FChooserTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

AST · строки 9–13

```
11 Записывает в OutModuleInfo.Name значение ModuleName
12 Записывает в OutModuleInfo.DisplayName значение TEXT("Chooser")
```

<a id="sym-124375"></a>

## FChooserTraceModule::OnAnalysisBegin

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTraceModule.cpp, строка 15 · function

```
void FChooserTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & InSession)
```

AST · строки 15–21

```
17 Объявляет — TSharedPtr<FChooserProvider> ChooserProvider = MakeShared<FChooserProvider>(InSession);
18 Вызывает InSession.AddProvider(FChooserProvider::ProviderName, ChooserProvider)
20 Вызывает InSession.AddAnalyzer(new FChooserAnalyzer(InSession, *ChooserProvider))
```

<a id="sym-124376"></a>

## FChooserTraceModule::GetLoggers

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTraceModule.cpp, строка 23 · function

```
void FChooserTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

AST · строки 23–26

```
25 Вызывает OutLoggers.Add(TEXT("Chooser"))
```

<a id="sym-124377"></a>

## FChooserTraceModule::GenerateReports

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTraceModule.cpp, строка 28 · function

```
void FChooserTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

AST · строки 28–31

```
29 Пустое тело функции.
```

<a id="sym-124378"></a>

## FChooserTraceModule::GetModuleInfo

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTraceModule.h, строка 14 · prototype

```
void FChooserTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0125.md#sym-124374)

Комментарий исходника

```
TraceServices::IModule interface
```

<a id="sym-124379"></a>

## FChooserTraceModule::OnAnalysisBegin

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTraceModule.h, строка 15 · prototype

```
void FChooserTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0125.md#sym-124375)

<a id="sym-124380"></a>

## FChooserTraceModule::GetLoggers

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTraceModule.h, строка 16 · prototype

```
void FChooserTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0125.md#sym-124376)

<a id="sym-124381"></a>

## FChooserTraceModule::GenerateReports

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTraceModule.h, строка 17 · prototype

```
void FChooserTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

[Разбор связанной реализации](symbols-0125.md#sym-124377)

<a id="sym-124382"></a>

## FChooserTraceModule::GetCommandLineArgument

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTraceModule.h, строка 18 · function

```
const TCHAR * FChooserTraceModule::GetCommandLineArgument()
```

Возвращает результат TEXT с аргументами "chooser". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает TEXT("chooser")
```

<a id="sym-124383"></a>

## UE::ChooserEditor::FChooserTrack::FChooserTrack

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.cpp, строка 19 · function

```
UE::ChooserEditor::FChooserTrack::FChooserTrack(uint64 InObjectId,uint64 InChooserId)
```

AST · строки 19–38

```
19 Инициализирует — : ObjectId(InObjectId), ChooserId(InChooserId)
23 Записывает в EventData значение MakeShared<SEventTimelineView::FTimelineEventData>()
24 Записывает в Icon значение FSlateIcon("EditorStyle", "Sequencer.Tracks.Event", "Sequencer.Tracks.Event")
26 Объявляет — const IGameplayProvider* GameplayProvider = IRewindDebugger::Instance()->GetAnalysisSession()->ReadProvider<IGameplayProvider>("GameplayProvider");
27 Объявляет — FString ChooserName;
28 Объявляет — FString ChooserPathName;
30 Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
31 Объявляет — const FObjectInfo& ChooserInfo = GameplayProvider->GetObjectInfo(InChooserId);
32 Записывает в ChooserName значение ChooserInfo.Name
33 Записывает в ChooserPathName значение ChooserInfo.PathName
35 Записывает в TrackName значение FText::FromString(ChooserName)
36 Записывает в ChooserTable значение FindObject<UChooserTable>(nullptr, *ChooserPathName)
```

<a id="sym-124384"></a>

## UE::ChooserEditor::FChooserTrack::~FChooserTrack

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.cpp, строка 40 · function

```
UE::ChooserEditor::FChooserTrack::~FChooserTrack()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-124385"></a>

## UE::ChooserEditor::FChooserTrack::GetEventData

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.cpp, строка 44 · function

```
TSharedPtr<SEventTimelineView::FTimelineEventData> UE::ChooserEditor::FChooserTrack::GetEventData() const
```

AST · строки 44–54

```
46 Если (!EventData.IsValid())
48   Записывает в EventData значение MakeShared<SEventTimelineView::FTimelineEventData>()
51 Операция — EventUpdateRequested++
53 Возвращает EventData
```

<a id="sym-124386"></a>

## UE::ChooserEditor::MakeNotifyColor

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.cpp, строка 56 · function

```
FLinearColor UE::ChooserEditor::MakeNotifyColor(uint32 InSeed,bool bInLine=false)
```

AST · строки 56–62

```
58 Объявляет — FRandomStream Stream(InSeed);
59 Объявляет — const uint8 Hue = (uint8)(Stream.FRand() * 255.0f);
60 Объявляет — const uint8 SatVal = bInLine ? 196 : 128;
61 Возвращает FLinearColor::MakeFromHSV8(Hue, SatVal, SatVal)
```

<a id="sym-124387"></a>

## UE::ChooserEditor::FChooserTrack::GetDetailsViewInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.cpp, строка 64 · function

```
TSharedPtr<SWidget> UE::ChooserEditor::FChooserTrack::GetDetailsViewInternal()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 64–67

```
66 Возвращает nullptr
```

<a id="sym-124388"></a>

## UE::ChooserEditor::FChooserTrack::UpdateInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.cpp, строка 69 · function

```
bool UE::ChooserEditor::FChooserTrack::UpdateInternal()
```

AST · строки 69–107

```
71 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
73 Объявляет — TRange<double> RecordingTimeRange = RewindDebugger->GetCurrentViewRange();
74 Объявляет — double StartTime = RecordingTimeRange.GetLowerBoundValue();
75 Объявляет — double EndTime = RecordingTimeRange.GetUpperBoundValue();
77 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
78 Объявляет — const FChooserProvider* ChooserProvider = AnalysisSession->ReadProvider<FChooserProvider>(FChooserProvider::ProviderName);
80 Если (EventUpdateRequested > 10 && ChooserProvider)
82   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FChooserTrack::UpdateEventPointsInternal)
83   Записывает в EventUpdateRequested значение 0
85   Вызывает EventData->EventPoints.SetNum(0,EAllowShrinking::No)
86   Вызывает EventData->EventWindows.SetNum(0)
88   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*ChooserProvider);
89   Вызывает ChooserProvider->ReadChooserEvaluationTimeline(ObjectId, [this, StartTime, EndTime](const FChooserProvider::ChooserEvaluationTimeline& InTimeline) { InTimeline.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime](double InStartTime, double InEndTime, uint32 InDepth, const FChooserEvaluationData& ChooserEvaluationData) { if (ChooserEvaluationData.ChooserId == ChooserId) { EventData->EventPoints.Add({InStartTime, FText(), FText(), FLinearColor::White}); } return TraceServices::EEventEnumerate::Continue; }); })
102 Операция — EventUpdateRequested++
104 Объявляет — bool bChanged = false;
105 Возвращает bChanged
```

<a id="sym-124389"></a>

## UE::ChooserEditor::FChooserTrack::UpdateInternal::__anonfadbf8640102

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.cpp, строка 90 · function

```
UE::ChooserEditor::FChooserTrack::UpdateInternal::__anonfadbf8640102(const FChooserProvider::ChooserEvaluationTimeline& InTimeline)
```

Лямбда AST · строки 90–99

```
89 Захват лямбды — [this, StartTime, EndTime]
91 Вызывает InTimeline.EnumerateEvents(StartTime, EndTime, [this, StartTime, EndTime](double InStartTime, double InEndTime, uint32 InDepth, const FChooserEvaluationData& ChooserEvaluationData) { if (ChooserEvaluationData.ChooserId == ChooserId) { EventData->EventPoints.Add({InStartTime, FText(), FText(), FLinearColor::White}); } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-124390"></a>

## UE::ChooserEditor::FChooserTrack::UpdateInternal::__anonfadbf8640102::__anonfadbf8640202

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.cpp, строка 92 · function

```
UE::ChooserEditor::FChooserTrack::UpdateInternal::__anonfadbf8640102::__anonfadbf8640202(double InStartTime, double InEndTime, uint32 InDepth, const FChooserEvaluationData& ChooserEvaluationData)
```

Лямбда AST · строки 92–98

```
91 Захват лямбды — [this, StartTime, EndTime]
93 Если (ChooserEvaluationData.ChooserId == ChooserId)
95   Вызывает EventData->EventPoints.Add({InStartTime, FText(), FText(), FLinearColor::White})
97 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-124391"></a>

## UE::ChooserEditor::FChooserTrack::HandleDoubleClickInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.cpp, строка 109 · function

```
bool UE::ChooserEditor::FChooserTrack::HandleDoubleClickInternal()
```

AST · строки 109–169

```
111 Объявляет — const IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
112 Если (const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession())
114   Объявляет — const IGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<IGameplayProvider>("GameplayProvider");
115   Если (!GameplayProvider)
117     Возвращает false
120   Объявляет — FString AssetPathName;
121   Объявляет — FString DebugName;
123   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*GameplayProvider);
124   Объявляет — const FObjectInfo& AssetInfo = GameplayProvider->GetObjectInfo(GetChooserId());
125   Записывает в AssetPathName значение AssetInfo.PathName
128   Если (ChooserTable)
130     Объявляет — const FObjectInfo& OwnerObjectInfo = GameplayProvider->GetObjectInfo(ObjectId);
131     Записывает в DebugName значение FString(OwnerObjectInfo.Name)
132     Если (const FObjectInfo* ActorInfo = RewindDebugger->FindTypedOuterInfo<AActor>(GameplayProvider, ObjectId))
134       Обновляет DebugName операцией += с " in " + FString(ActorInfo->Name)
137     Если (const FWorldInfo* WorldInfo = GameplayProvider->FindWorldInfoFromObject(ObjectId))
139       Объявляет — const FObjectInfo& WorldObjectInfo = GameplayProvider->GetObjectInfo(WorldInfo->Id);
141       Если (WorldInfo->NetMode == FWorldInfo::ENetMode::DedicatedServer)
143         Обновляет DebugName операцией += с " (Server)"
145       Иначе
145         Если (WorldInfo->NetMode == FWorldInfo::ENetMode::Client)
147           Обновляет DebugName операцией += с FString(" (Client ") + FString::FromInt(WorldInfo->PIEInstanceId) + ")"
153   Если (ChooserTable)
155     Объявляет — UChooserTable* RootChooser = ChooserTable->GetRootChooser();
156     Вызывает RootChooser->SetDebugTarget(DebugName)
157     Вызывает RootChooser->SetEnableDebugTesting(true)
159     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ChooserTable)
161   Иначе
163     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AssetPathName)
166   Возвращает true
168 Возвращает false
```

<a id="sym-124392"></a>

## UE::ChooserEditor::FChoosersTrack::GetDetailsViewInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.cpp, строка 171 · function

```
TSharedPtr<SWidget> UE::ChooserEditor::FChoosersTrack::GetDetailsViewInternal()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 171–174

```
173 Возвращает nullptr
```

<a id="sym-124393"></a>

## UE::ChooserEditor::FChooserTrack::GetTimelineViewInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.cpp, строка 176 · function

```
TSharedPtr<SWidget> UE::ChooserEditor::FChooserTrack::GetTimelineViewInternal()
```

AST · строки 176–181

```
178 Возвращает SNew(SEventTimelineView) .ViewRange_Lambda([]() { return IRewindDebugger::Instance()->GetCurrentViewRange(); }) .EventData_Raw(this, &FChooserTrack::GetEventData)
```

<a id="sym-124394"></a>

## UE::ChooserEditor::FChooserTrack::GetTimelineViewInternal::__anonfadbf8640302

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.cpp, строка 179 · function

```
UE::ChooserEditor::FChooserTrack::GetTimelineViewInternal::__anonfadbf8640302()
```

Лямбда AST · строки 179–179

```
179 Захват лямбды — []
179 Возвращает IRewindDebugger::Instance()->GetCurrentViewRange()
```

<a id="sym-124395"></a>

## UE::ChooserEditor::FChoosersTrackCreator::GetTargetTypeNameInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.cpp, строка 185 · function

```
FName UE::ChooserEditor::FChoosersTrackCreator::GetTargetTypeNameInternal() const
```

AST · строки 185–188

```
187 Возвращает UObject::StaticClass()->GetFName()
```

<a id="sym-124396"></a>

## UE::ChooserEditor::FChoosersTrackCreator::GetNameInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.cpp, строка 190 · function

```
FName UE::ChooserEditor::FChoosersTrackCreator::GetNameInternal() const
```

AST · строки 190–193

```
192 Возвращает ChoosersName
```

<a id="sym-124397"></a>

## UE::ChooserEditor::FChoosersTrackCreator::GetTrackTypesInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.cpp, строка 195 · function

```
void UE::ChooserEditor::FChoosersTrackCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

AST · строки 195–198

```
197 Вызывает Types.Add({ChoosersName, LOCTEXT("Chooser", "Choosers")})
```

<a id="sym-124398"></a>

## UE::ChooserEditor::FChoosersTrackCreator::CreateTrackInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.cpp, строка 200 · function

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> UE::ChooserEditor::FChoosersTrackCreator::CreateTrackInternal(const RewindDebugger::FObjectId & InObjectId) const
```

AST · строки 200–203

```
202 Возвращает MakeShared<FChoosersTrack>(InObjectId.GetMainId())
```

<a id="sym-124399"></a>

## UE::ChooserEditor::FChoosersTrack::FChoosersTrack

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.cpp, строка 206 · function

```
UE::ChooserEditor::FChoosersTrack::FChoosersTrack(uint64 InObjectId)
```

AST · строки 206–210

```
206 Инициализирует — : ObjectId(InObjectId)
209 Записывает в Icon значение FSlateIcon("EditorStyle", "Sequencer.Tracks.Event", "Sequencer.Tracks.Event")
```

<a id="sym-124400"></a>

## UE::ChooserEditor::FChoosersTrack::UpdateInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.cpp, строка 213 · function

```
bool UE::ChooserEditor::FChoosersTrack::UpdateInternal()
```

AST · строки 213–266

```
215 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FChoosersTrack::UpdateInternal)
216 Объявляет — IRewindDebugger* RewindDebugger = IRewindDebugger::Instance();
218 Объявляет — TRange<double> RecordingTimeRange = RewindDebugger->GetCurrentViewRange();
219 Объявляет — double StartTime = RecordingTimeRange.GetLowerBoundValue();
220 Объявляет — double EndTime = RecordingTimeRange.GetUpperBoundValue();
222 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
223 Объявляет — const FChooserProvider* ChooserProvider = AnalysisSession->ReadProvider<FChooserProvider>(FChooserProvider::ProviderName);
225 Объявляет — bool bChanged = false;
227 Если (ChooserProvider)
229   Объявляет — TArray<uint64> UniqueTrackIds;
231   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*ChooserProvider);
233   Вызывает ChooserProvider->ReadChooserEvaluationTimeline(ObjectId, [this, StartTime, EndTime, &UniqueTrackIds](const FChooserProvider::ChooserEvaluationTimeline& InTimeline) { InTimeline.EnumerateEvents(StartTime, EndTime, [this, &UniqueTrackIds](double InStartTime, double InEndTime, uint32 InDepth, const FChooserEvaluationData& ChooserEvaluationData) { UniqueTrackIds.AddUnique(ChooserEvaluationData.ChooserId); return TraceServices::EEventEnumerate::Continue; }); })
243   Вызывает UniqueTrackIds.StableSort()
244   Объявляет — const int32 TrackCount = UniqueTrackIds.Num();
246   Если (Children.Num() != TrackCount)
247     Записывает в bChanged значение true
249   Вызывает Children.SetNum(UniqueTrackIds.Num())
250   Цикл — for(int i = 0; i < TrackCount; i++)
252     Если (!Children[i].IsValid() || !(Children[i].Get()->GetChooserId() == UniqueTrackIds[i]))
254       Записывает в Children[i] значение MakeShared<FChooserTrack>(ObjectId, UniqueTrackIds[i])
255       Записывает в bChanged значение true
258     Если (Children[i]->Update())
260       Записывает в bChanged значение true
265 Возвращает bChanged
```

<a id="sym-124401"></a>

## UE::ChooserEditor::FChoosersTrack::UpdateInternal::__anonfadbf8640402

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.cpp, строка 234 · function

```
UE::ChooserEditor::FChoosersTrack::UpdateInternal::__anonfadbf8640402(const FChooserProvider::ChooserEvaluationTimeline& InTimeline)
```

Лямбда AST · строки 234–240

```
233 Захват лямбды — [this, StartTime, EndTime, &UniqueTrackIds]
235 Вызывает InTimeline.EnumerateEvents(StartTime, EndTime, [this, &UniqueTrackIds](double InStartTime, double InEndTime, uint32 InDepth, const FChooserEvaluationData& ChooserEvaluationData) { UniqueTrackIds.AddUnique(ChooserEvaluationData.ChooserId); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-124402"></a>

## UE::ChooserEditor::FChoosersTrack::UpdateInternal::__anonfadbf8640402::__anonfadbf8640502

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.cpp, строка 236 · function

```
UE::ChooserEditor::FChoosersTrack::UpdateInternal::__anonfadbf8640402::__anonfadbf8640502(double InStartTime, double InEndTime, uint32 InDepth, const FChooserEvaluationData& ChooserEvaluationData)
```

Лямбда AST · строки 236–239

```
235 Захват лямбды — [this, &UniqueTrackIds]
237 Вызывает UniqueTrackIds.AddUnique(ChooserEvaluationData.ChooserId)
238 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-124403"></a>

## UE::ChooserEditor::FChoosersTrack::GetChildrenInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.cpp, строка 268 · function

```
TConstArrayView<TSharedPtr<RewindDebugger::FRewindDebuggerTrack>> UE::ChooserEditor::FChoosersTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

AST · строки 268–271

```
270 Возвращает MakeConstArrayView<TSharedPtr<FRewindDebuggerTrack>>(reinterpret_cast<const TSharedPtr<FRewindDebuggerTrack>*>(Children.GetData()), Children.Num())
```

<a id="sym-124404"></a>

## UE::ChooserEditor::FChoosersTrackCreator::HasDebugInfoInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.cpp, строка 273 · function

```
bool UE::ChooserEditor::FChoosersTrackCreator::HasDebugInfoInternal(const RewindDebugger::FObjectId & InObjectId) const
```

AST · строки 273–288

```
275 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FChoosersTrack::HasDebugInfoInternal)
276 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = IRewindDebugger::Instance()->GetAnalysisSession();
278 Объявляет — bool bHasData = false;
279 Если (const FChooserProvider* ChooserProvider = AnalysisSession->ReadProvider<FChooserProvider>(FChooserProvider::ProviderName))
281   Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*ChooserProvider);
282   Вызывает ChooserProvider->ReadChooserEvaluationTimeline(InObjectId.GetMainId(), [&bHasData](const FChooserProvider::ChooserEvaluationTimeline& InTimeline) { bHasData = true; })
287 Возвращает bHasData
```

<a id="sym-124405"></a>

## UE::ChooserEditor::FChoosersTrackCreator::HasDebugInfoInternal::__anonfadbf8640602

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.cpp, строка 283 · function

```
UE::ChooserEditor::FChoosersTrackCreator::HasDebugInfoInternal::__anonfadbf8640602(const FChooserProvider::ChooserEvaluationTimeline& InTimeline)
```

Лямбда AST · строки 283–285

```
282 Захват лямбды — [&bHasData]
284 Записывает в bHasData значение true
```

<a id="sym-124406"></a>

## UE::ChooserEditor::FChooserTrack::FChooserTrack

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.h, строка 17 · prototype

```
UE::ChooserEditor::FChooserTrack::FChooserTrack(uint64 InObjectId,uint64 InChooserId)
```

[Разбор связанной реализации](symbols-0125.md#sym-124383)

<a id="sym-124407"></a>

## UE::ChooserEditor::FChooserTrack::~FChooserTrack

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.h, строка 18 · prototype

```
UE::ChooserEditor::FChooserTrack::~FChooserTrack()
```

[Разбор связанной реализации](symbols-0125.md#sym-124384)

<a id="sym-124408"></a>

## UE::ChooserEditor::FChooserTrack::GetChooserId

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.h, строка 20 · function

```
uint64 UE::ChooserEditor::FChooserTrack::GetChooserId()
```

AST · строки 20–20

```
20 Возвращает ChooserId
```

<a id="sym-124409"></a>

## UE::ChooserEditor::FChooserTrack::UpdateInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.h, строка 22 · prototype

```
bool UE::ChooserEditor::FChooserTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0125.md#sym-124388)

<a id="sym-124410"></a>

## UE::ChooserEditor::FChooserTrack::GetDetailsViewInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.h, строка 23 · prototype

```
TSharedPtr<SWidget> UE::ChooserEditor::FChooserTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0125.md#sym-124387)

<a id="sym-124411"></a>

## UE::ChooserEditor::FChooserTrack::GetTimelineViewInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.h, строка 24 · prototype

```
TSharedPtr<SWidget> UE::ChooserEditor::FChooserTrack::GetTimelineViewInternal()
```

[Разбор связанной реализации](symbols-0125.md#sym-124393)

<a id="sym-124412"></a>

## UE::ChooserEditor::FChooserTrack::GetIconInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.h, строка 25 · function

```
FSlateIcon UE::ChooserEditor::FChooserTrack::GetIconInternal()
```

AST · строки 25–25

```
25 Возвращает Icon
```

<a id="sym-124413"></a>

## UE::ChooserEditor::FChooserTrack::GetDisplayNameInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.h, строка 26 · function

```
FText UE::ChooserEditor::FChooserTrack::GetDisplayNameInternal() const
```

AST · строки 26–26

```
26 Возвращает TrackName
```

<a id="sym-124414"></a>

## UE::ChooserEditor::FChooserTrack::GetObjectIdInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.h, строка 27 · function

```
uint64 UE::ChooserEditor::FChooserTrack::GetObjectIdInternal() const
```

AST · строки 27–27

```
27 Возвращает ObjectId
```

<a id="sym-124415"></a>

## UE::ChooserEditor::FChooserTrack::HandleDoubleClickInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.h, строка 29 · prototype

```
bool UE::ChooserEditor::FChooserTrack::HandleDoubleClickInternal()
```

[Разбор связанной реализации](symbols-0125.md#sym-124391)

Комментарий исходника

```
virtual FName GetNameInternal() const override { return Category; }
```

<a id="sym-124416"></a>

## UE::ChooserEditor::FChooserTrack::GetEventData

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.h, строка 31 · prototype

```
TSharedPtr<SEventTimelineView::FTimelineEventData> UE::ChooserEditor::FChooserTrack::GetEventData() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124385)

<a id="sym-124417"></a>

## UE::ChooserEditor::FChoosersTrack::FChoosersTrack

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.h, строка 49 · prototype

```
UE::ChooserEditor::FChoosersTrack::FChoosersTrack(uint64 InObjectId)
```

[Разбор связанной реализации](symbols-0125.md#sym-124399)

<a id="sym-124418"></a>

## UE::ChooserEditor::FChoosersTrack::UpdateInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.h, строка 51 · prototype

```
bool UE::ChooserEditor::FChoosersTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-0125.md#sym-124400)

<a id="sym-124419"></a>

## UE::ChooserEditor::FChoosersTrack::GetDetailsViewInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.h, строка 52 · prototype

```
TSharedPtr<SWidget> UE::ChooserEditor::FChoosersTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-0125.md#sym-124392)

<a id="sym-124420"></a>

## UE::ChooserEditor::FChoosersTrack::GetIconInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.h, строка 54 · function

```
FSlateIcon UE::ChooserEditor::FChoosersTrack::GetIconInternal()
```

AST · строки 54–54

```
54 Возвращает Icon
```

<a id="sym-124421"></a>

## UE::ChooserEditor::FChoosersTrack::GetNameInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.h, строка 55 · function

```
FName UE::ChooserEditor::FChoosersTrack::GetNameInternal() const
```

AST · строки 55–55

```
55 Возвращает "Choosers"
```

<a id="sym-124422"></a>

## UE::ChooserEditor::FChoosersTrack::GetDisplayNameInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.h, строка 56 · function

```
FText UE::ChooserEditor::FChoosersTrack::GetDisplayNameInternal() const
```

Возвращает результат NSLOCTEXT с аргументами "RewindDebugger", "ChooserTrackName", "Chooser Evaluation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает NSLOCTEXT("RewindDebugger", "ChooserTrackName", "Chooser Evaluation")
```

<a id="sym-124423"></a>

## UE::ChooserEditor::FChoosersTrack::GetObjectIdInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.h, строка 57 · function

```
uint64 UE::ChooserEditor::FChoosersTrack::GetObjectIdInternal() const
```

AST · строки 57–57

```
57 Возвращает ObjectId
```

<a id="sym-124424"></a>

## UE::ChooserEditor::FChoosersTrack::GetChildrenInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.h, строка 58 · prototype

```
TConstArrayView<TSharedPtr<FRewindDebuggerTrack>> UE::ChooserEditor::FChoosersTrack::GetChildrenInternal(TArray<TSharedPtr<FRewindDebuggerTrack>> & OutTracks) const
```

Реализация для этой записи пока не установлена.

<a id="sym-124425"></a>

## UE::ChooserEditor::FChoosersTrackCreator::GetTargetTypeNameInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.h, строка 70 · prototype

```
FName UE::ChooserEditor::FChoosersTrackCreator::GetTargetTypeNameInternal() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124395)

<a id="sym-124426"></a>

## UE::ChooserEditor::FChoosersTrackCreator::GetNameInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.h, строка 71 · prototype

```
FName UE::ChooserEditor::FChoosersTrackCreator::GetNameInternal() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124396)

<a id="sym-124427"></a>

## UE::ChooserEditor::FChoosersTrackCreator::GetTrackTypesInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.h, строка 72 · prototype

```
void UE::ChooserEditor::FChoosersTrackCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

[Разбор связанной реализации](symbols-0125.md#sym-124397)

<a id="sym-124428"></a>

## UE::ChooserEditor::FChoosersTrackCreator::CreateTrackInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.h, строка 73 · prototype

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> UE::ChooserEditor::FChoosersTrackCreator::CreateTrackInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0125.md#sym-124398)

<a id="sym-124429"></a>

## UE::ChooserEditor::FChoosersTrackCreator::HasDebugInfoInternal

Plugins/Chooser/Source/ChooserEditor/Private/ChooserTrack.h, строка 74 · prototype

```
bool UE::ChooserEditor::FChoosersTrackCreator::HasDebugInfoInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-0125.md#sym-124404)

<a id="sym-124430"></a>

## UE::ChooserEditor::RebuildHash

Plugins/Chooser/Source/ChooserEditor/Private/CurveOverrideCustomization.cpp, строка 20 · function

```
void UE::ChooserEditor::RebuildHash(TSharedPtr<IPropertyHandle> CurveOverrideListProperty)
```

AST · строки 20–52

```
22 Если (CurveOverrideListProperty)
24   Если (FStructProperty* StructProperty = CastField<FStructProperty>(CurveOverrideListProperty->GetProperty()))
26     Если (StructProperty->Struct == FAnimCurveOverrideList::StaticStruct())
28       Вызывает CurveOverrideListProperty->EnumerateRawData([](void* RawData, const int32 DataIndex, const int32 NumDatas) { FAnimCurveOverrideList* AnimCurveOverrideList = static_cast<FAnimCurveOverrideList*>(RawData); AnimCurveOverrideList->ComputeHash(); return true; })
36   Иначе
38     Если (TSharedPtr<IPropertyHandleStruct> StructPropertyHandle = CurveOverrideListProperty->AsStruct())
40       Если (StructPropertyHandle->GetStructData()->GetStruct() == FAnimCurveOverrideList::StaticStruct())
42         Вызывает CurveOverrideListProperty->EnumerateRawData([](void* RawData, const int32 DataIndex, const int32 NumDatas) { FAnimCurveOverrideList* AnimCurveOverrideList = static_cast<FAnimCurveOverrideList*>(RawData); AnimCurveOverrideList->ComputeHash(); return true; })
```

<a id="sym-124431"></a>

## UE::ChooserEditor::RebuildHash::__anon41b9b3ba0102

Plugins/Chooser/Source/ChooserEditor/Private/CurveOverrideCustomization.cpp, строка 29 · function

```
UE::ChooserEditor::RebuildHash::__anon41b9b3ba0102(void* RawData, const int32 DataIndex, const int32 NumDatas)
```

Лямбда AST · строки 29–33

```
28 Захват лямбды — []
30 Объявляет — FAnimCurveOverrideList* AnimCurveOverrideList = static_cast<FAnimCurveOverrideList*>(RawData);
31 Вызывает AnimCurveOverrideList->ComputeHash()
32 Возвращает true
```

<a id="sym-124432"></a>

## UE::ChooserEditor::RebuildHash::__anon41b9b3ba0202

Plugins/Chooser/Source/ChooserEditor/Private/CurveOverrideCustomization.cpp, строка 43 · function

```
UE::ChooserEditor::RebuildHash::__anon41b9b3ba0202(void* RawData, const int32 DataIndex, const int32 NumDatas)
```

Лямбда AST · строки 43–47

```
42 Захват лямбды — []
44 Объявляет — FAnimCurveOverrideList* AnimCurveOverrideList = static_cast<FAnimCurveOverrideList*>(RawData);
45 Вызывает AnimCurveOverrideList->ComputeHash()
46 Возвращает true
```

<a id="sym-124433"></a>

## UE::ChooserEditor::FCurveOverrideListCustomization::CustomizeHeader

Plugins/Chooser/Source/ChooserEditor/Private/CurveOverrideCustomization.cpp, строка 55 · function

```
void UE::ChooserEditor::FCurveOverrideListCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 55–68

```
57 Объявляет — auto ValuesPropertyHandle = PropertyHandle->GetChildHandle("Values");
59 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ ValuesPropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-124434"></a>

## UE::ChooserEditor::FArrayDataDetails::FArrayDataDetails

Plugins/Chooser/Source/ChooserEditor/Private/CurveOverrideCustomization.cpp, строка 78 · function

```
UE::ChooserEditor::FArrayDataDetails::FArrayDataDetails(TSharedPtr<IPropertyHandle> InArrayProperty)
```

Выполняет присваивание ArrayProperty из InArrayProperty. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–81

```
80 Записывает в ArrayProperty значение InArrayProperty
```

<a id="sym-124435"></a>

## UE::ChooserEditor::FArrayDataDetails::~FArrayDataDetails

Plugins/Chooser/Source/ChooserEditor/Private/CurveOverrideCustomization.cpp, строка 82 · function

```
UE::ChooserEditor::FArrayDataDetails::~FArrayDataDetails()
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-124436"></a>

## UE::ChooserEditor::FArrayDataDetails::SetOnRebuildChildren

Plugins/Chooser/Source/ChooserEditor/Private/CurveOverrideCustomization.cpp, строка 85 · function

```
void UE::ChooserEditor::FArrayDataDetails::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

Выполняет присваивание OnRegenerateChildren из InOnRegenerateChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–88

```
87 Записывает в OnRegenerateChildren значение InOnRegenerateChildren
```

<a id="sym-124437"></a>

## UE::ChooserEditor::FArrayDataDetails::GenerateHeaderRowContent

Plugins/Chooser/Source/ChooserEditor/Private/CurveOverrideCustomization.cpp, строка 90 · function

```
void UE::ChooserEditor::FArrayDataDetails::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

Границы Ctags · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-124438"></a>

## UE::ChooserEditor::FArrayDataDetails::GenerateChildContent

Plugins/Chooser/Source/ChooserEditor/Private/CurveOverrideCustomization.cpp, строка 91 · function

```
void UE::ChooserEditor::FArrayDataDetails::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 91–101

```
93 Вызывает ArrayProperty->GetNumChildren(CachedNum)
94 Цикл — for(uint32 i=0;i<CachedNum;i++)
96   Если (auto ChildProperty = ArrayProperty->GetChildHandle(i))
98     Вызывает ChildrenBuilder.AddProperty(ChildProperty.ToSharedRef())
```

<a id="sym-124439"></a>

## UE::ChooserEditor::FArrayDataDetails::Tick

Plugins/Chooser/Source/ChooserEditor/Private/CurveOverrideCustomization.cpp, строка 103 · function

```
void UE::ChooserEditor::FArrayDataDetails::Tick(float DeltaTime)
```

AST · строки 103–112

```
106 Объявляет — uint32 NumChildren = 0;
107 Вызывает ArrayProperty->GetNumChildren(NumChildren)
108 Если (ArrayProperty && NumChildren != CachedNum)
110   Вызывает OnRegenerateChildren.ExecuteIfBound()
```

<a id="sym-124440"></a>

## UE::ChooserEditor::FArrayDataDetails::RequiresTick

Plugins/Chooser/Source/ChooserEditor/Private/CurveOverrideCustomization.cpp, строка 114 · function

```
bool UE::ChooserEditor::FArrayDataDetails::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 114–114

```
114 Возвращает true
```

<a id="sym-124441"></a>

## UE::ChooserEditor::FArrayDataDetails::InitiallyCollapsed

Plugins/Chooser/Source/ChooserEditor/Private/CurveOverrideCustomization.cpp, строка 115 · function

```
bool UE::ChooserEditor::FArrayDataDetails::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 115–115

```
115 Возвращает false
```

<a id="sym-124442"></a>

## UE::ChooserEditor::FArrayDataDetails::GetName

Plugins/Chooser/Source/ChooserEditor/Private/CurveOverrideCustomization.cpp, строка 116 · function

```
FName UE::ChooserEditor::FArrayDataDetails::GetName() const
```

AST · строки 116–120

```
118 Объявляет — static const FName Name("InstancedStructDataDetails");
119 Возвращает Name
```

<a id="sym-124443"></a>

## UE::ChooserEditor::FCurveOverrideListCustomization::CustomizeChildren

Plugins/Chooser/Source/ChooserEditor/Private/CurveOverrideCustomization.cpp, строка 134 · function

```
void UE::ChooserEditor::FCurveOverrideListCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 134–140

```
136 Если (auto ValuesPropertyHandle = PropertyHandle->GetChildHandle("Values"))
138   Вызывает ChildBuilder.AddCustomBuilder(MakeShared<FArrayDataDetails>(ValuesPropertyHandle))
```

<a id="sym-124444"></a>

## UE::ChooserEditor::FCurveOverrideCustomization::CustomizeHeader

Plugins/Chooser/Source/ChooserEditor/Private/CurveOverrideCustomization.cpp, строка 142 · function

```
void UE::ChooserEditor::FCurveOverrideCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 142–204

```
144 Объявляет — auto NamePropertyHandle = PropertyHandle->GetChildHandle("CurveName");
145 Объявляет — auto ValuePropertyHandle = PropertyHandle->GetChildHandle("CurveValue");
147 Операция — HeaderRow .NameContent().HAlign(EHorizontalAlignment::HAlign_Right).MinDesiredWidth(300) [ SNew(SEditableTextBox) .Text_Lambda([NamePropertyHandle] { FName Name; NamePropertyHandle->GetValue(Name); return FText::FromName(Name); }) .OnTextCommitted_Lambda([NamePropertyHandle](FText NewValue, ETextCommit::Type CommitType) { FScopedTransaction ScopedTransaction(LOCTEXT("Set Curve Override Name", "Set Curve Override Name")); NamePropertyHandle->NotifyPreChange(); NamePropertyHandle->SetValue(FName(NewValue.ToString())); NamePropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet); if (TSharedPtr<IPropertyHandle> ParentStructProperty = NamePropertyHandle->GetParentHandle()) { if (TSharedPtr<IPropertyHandle> ParentArrayProperty = ParentStructProperty->GetParentHandle()) { if (TSharedPtr<IPropertyHandle> CurveOverrideListProperty = ParentArrayProperty->GetParentHandle()) { RebuildHash(CurveOverrideListProperty); } } } }) ] .ValueContent() [ SNew(SNumericEntryBox<float>) .Value_Lambda([ValuePropertyHandle]() { float Value; ValuePropertyHandle->GetValue(Value); return Value; }) .OnValueCommitted_Lambda([ValuePropertyHandle](float NewValue, ETextCommit::Type CommitType) { FScopedTransaction ScopedTransaction(LOCTEXT("Set Curve Override Value", "Set Curve Override Value")); ValuePropertyHandle->NotifyPreChange(); ValuePropertyHandle->SetValue(NewValue); ValuePropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet); if (TSharedPtr<IPropertyHandle> ParentStructProperty = ValuePropertyHandle->GetParentHandle()) { if (TSharedPtr<IPropertyHandle> ParentArrayProperty = ParentStructProperty->GetParentHandle()) { if (TSharedPtr<IPropertyHandle> CurveOverrideListProperty = ParentArrayProperty->GetParentHandle()) { RebuildHash(CurveOverrideListProperty); } } } }) ]
```

<a id="sym-124445"></a>

## UE::ChooserEditor::FCurveOverrideCustomization::CustomizeHeader::__anon41b9b3ba0302

Plugins/Chooser/Source/ChooserEditor/Private/CurveOverrideCustomization.cpp, строка 152 · function

```
UE::ChooserEditor::FCurveOverrideCustomization::CustomizeHeader::__anon41b9b3ba0302
```

Лямбда AST · строки 152–156

```
151 Захват лямбды — [NamePropertyHandle]
153 Объявляет — FName Name;
154 Вызывает NamePropertyHandle->GetValue(Name)
155 Возвращает FText::FromName(Name)
```

<a id="sym-124446"></a>

## UE::ChooserEditor::FCurveOverrideCustomization::CustomizeHeader::__anon41b9b3ba0402

Plugins/Chooser/Source/ChooserEditor/Private/CurveOverrideCustomization.cpp, строка 158 · function

```
UE::ChooserEditor::FCurveOverrideCustomization::CustomizeHeader::__anon41b9b3ba0402(FText NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 158–174

```
157 Захват лямбды — [NamePropertyHandle]
159 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("Set Curve Override Name", "Set Curve Override Name"));
160 Вызывает NamePropertyHandle->NotifyPreChange()
161 Вызывает NamePropertyHandle->SetValue(FName(NewValue.ToString()))
162 Вызывает NamePropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
164 Если (TSharedPtr<IPropertyHandle> ParentStructProperty = NamePropertyHandle->GetParentHandle())
166   Если (TSharedPtr<IPropertyHandle> ParentArrayProperty = ParentStructProperty->GetParentHandle())
168     Если (TSharedPtr<IPropertyHandle> CurveOverrideListProperty = ParentArrayProperty->GetParentHandle())
170       Вызывает RebuildHash(CurveOverrideListProperty)
```

<a id="sym-124447"></a>

## UE::ChooserEditor::FCurveOverrideCustomization::CustomizeHeader::__anon41b9b3ba0502

Plugins/Chooser/Source/ChooserEditor/Private/CurveOverrideCustomization.cpp, строка 180 · function

```
UE::ChooserEditor::FCurveOverrideCustomization::CustomizeHeader::__anon41b9b3ba0502()
```

Лямбда AST · строки 180–184

```
179 Захват лямбды — [ValuePropertyHandle]
181 Объявляет — float Value;
182 Вызывает ValuePropertyHandle->GetValue(Value)
183 Возвращает Value
```

<a id="sym-124448"></a>

## UE::ChooserEditor::FCurveOverrideCustomization::CustomizeHeader::__anon41b9b3ba0602

Plugins/Chooser/Source/ChooserEditor/Private/CurveOverrideCustomization.cpp, строка 186 · function

```
UE::ChooserEditor::FCurveOverrideCustomization::CustomizeHeader::__anon41b9b3ba0602(float NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 186–202

```
185 Захват лямбды — [ValuePropertyHandle]
187 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("Set Curve Override Value", "Set Curve Override Value"));
188 Вызывает ValuePropertyHandle->NotifyPreChange()
189 Вызывает ValuePropertyHandle->SetValue(NewValue)
190 Вызывает ValuePropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
192 Если (TSharedPtr<IPropertyHandle> ParentStructProperty = ValuePropertyHandle->GetParentHandle())
194   Если (TSharedPtr<IPropertyHandle> ParentArrayProperty = ParentStructProperty->GetParentHandle())
196     Если (TSharedPtr<IPropertyHandle> CurveOverrideListProperty = ParentArrayProperty->GetParentHandle())
198       Вызывает RebuildHash(CurveOverrideListProperty)
```

<a id="sym-124449"></a>

## UE::ChooserEditor::FCurveOverrideCustomization::CustomizeChildren

Plugins/Chooser/Source/ChooserEditor/Private/CurveOverrideCustomization.cpp, строка 206 · function

```
void UE::ChooserEditor::FCurveOverrideCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 206–208

```
207 Пустое тело функции.
```

<a id="sym-124450"></a>

## UE::ChooserEditor::FCurveOverrideListCustomization::CustomizeHeader

Plugins/Chooser/Source/ChooserEditor/Private/CurveOverrideCustomization.h, строка 14 · prototype

```
void UE::ChooserEditor::FCurveOverrideListCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0125.md#sym-124433)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-124451"></a>

## UE::ChooserEditor::FCurveOverrideListCustomization::CustomizeChildren

Plugins/Chooser/Source/ChooserEditor/Private/CurveOverrideCustomization.h, строка 15 · prototype

```
void UE::ChooserEditor::FCurveOverrideListCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0125.md#sym-124443)

<a id="sym-124452"></a>

## UE::ChooserEditor::FCurveOverrideCustomization::CustomizeHeader

Plugins/Chooser/Source/ChooserEditor/Private/CurveOverrideCustomization.h, строка 23 · prototype

```
void UE::ChooserEditor::FCurveOverrideCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0125.md#sym-124444)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-124453"></a>

## UE::ChooserEditor::FCurveOverrideCustomization::CustomizeChildren

Plugins/Chooser/Source/ChooserEditor/Private/CurveOverrideCustomization.h, строка 24 · prototype

```
void UE::ChooserEditor::FCurveOverrideCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0125.md#sym-124449)

<a id="sym-124454"></a>

## UE::ChooserEditor::SEnumCell::GenerateEnumMenu

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.cpp, строка 22 · function

```
TSharedRef<SWidget> UE::ChooserEditor::SEnumCell::GenerateEnumMenu() const
```

AST · строки 22–46

```
24 Если (const UEnum* EnumSource = Enum.Get())
26   Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
27   Цикл — for (int32 EnumIndex = 0; EnumIndex < EnumSource->NumEnums() - 1; ++EnumIndex)
29     Объявляет — const bool bIsHidden = EnumSource->HasMetaData(TEXT("Hidden"), EnumIndex);
30     Если (!bIsHidden)
32       Вызывает MenuBuilder.AddMenuEntry(EnumSource->GetDisplayNameTextByIndex(EnumIndex), FText()/*todo tooltip*/, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, MenuEntryEnumValue = EnumSource->GetValueByIndex(EnumIndex)]() { OnValueSet.ExecuteIfBound(MenuEntryEnumValue); }) ))
43   Возвращает MenuBuilder.MakeWidget()
45 Возвращает SNullWidget::NullWidget
```

<a id="sym-124455"></a>

## UE::ChooserEditor::SEnumCell::GenerateEnumMenu::__anon4ffdbba60102

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.cpp, строка 37 · function

```
UE::ChooserEditor::SEnumCell::GenerateEnumMenu::__anon4ffdbba60102()
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — [this, MenuEntryEnumValue = EnumSource->GetValueByIndex(EnumIndex)]
38 Вызывает OnValueSet.ExecuteIfBound(MenuEntryEnumValue)
```

<a id="sym-124456"></a>

## UE::ChooserEditor::SEnumCell::CreateEnumComboBox

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.cpp, строка 48 · function

```
TSharedRef<SWidget> UE::ChooserEditor::SEnumCell::CreateEnumComboBox()
```

AST · строки 48–67

```
50 Возвращает SNew(SComboButton) .IsEnabled_Lambda([this](){ return IsEnabled(); } ) .OnGetMenuContent(this, &SEnumCell::GenerateEnumMenu) .VAlign(VAlign_Center) .ButtonContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text_Lambda([this]() { if (const UEnum* EnumSource = Enum.Get()) { return EnumSource->GetDisplayNameTextByValue(EnumValue.Get()); } return FText(); }) ]
```

<a id="sym-124457"></a>

## UE::ChooserEditor::SEnumCell::CreateEnumComboBox::__anon4ffdbba60202

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.cpp, строка 51 · function

```
UE::ChooserEditor::SEnumCell::CreateEnumComboBox::__anon4ffdbba60202()
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — [this]
51 Возвращает IsEnabled()
```

<a id="sym-124458"></a>

## UE::ChooserEditor::SEnumCell::CreateEnumComboBox::__anon4ffdbba60302

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.cpp, строка 59 · function

```
UE::ChooserEditor::SEnumCell::CreateEnumComboBox::__anon4ffdbba60302()
```

Лямбда AST · строки 59–65

```
58 Захват лямбды — [this]
60 Если (const UEnum* EnumSource = Enum.Get())
62   Возвращает EnumSource->GetDisplayNameTextByValue(EnumValue.Get())
64 Возвращает FText()
```

<a id="sym-124459"></a>

## UE::ChooserEditor::SEnumCell::Construct

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.cpp, строка 69 · function

```
void UE::ChooserEditor::SEnumCell::Construct(const FArguments & InArgs)
```

AST · строки 69–81

```
71 Вызывает SetEnabled(InArgs._IsEnabled)
73 Записывает в Enum значение InArgs._Enum
74 Записывает в EnumValue значение InArgs._EnumValue
75 Записывает в OnValueSet значение InArgs._OnValueSet
77 Операция — ChildSlot [ CreateEnumComboBox() ]
```

<a id="sym-124460"></a>

## UE::ChooserEditor::CreateEnumColumnWidget

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.cpp, строка 84 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateEnumColumnWidget(UChooserTable * Chooser,FChooserColumnBase * Column,int Row)
```

AST · строки 84–191

```
86 Объявляет — FEnumColumn* EnumColumn = static_cast<FEnumColumn*>(Column);
88 Если (Row == ColumnWidget_SpecialIndex_Fallback)
90   Возвращает SNullWidget::NullWidget
92 Если (Row == ColumnWidget_SpecialIndex_Header)
94   Объявляет — const FSlateBrush* ColumnIcon = FCoreStyle::Get().GetBrush("Icons.Filter");
95   Объявляет — const FText ColumnTooltip = LOCTEXT("Enum Value Tooltip", "Enum Value: cells pass if the cell value is equal to the column input value");
96   Объявляет — const FText ColumnName = LOCTEXT("Enum Value","Enum Value");
98   Объявляет — TSharedPtr<SWidget> DebugWidget = nullptr;
99   Если (Chooser->GetEnableDebugTesting())
101     Записывает в DebugWidget значение SNew(SEnumCell) .Enum_Lambda([EnumColumn]() { return EnumColumn->GetEnum(); }) .OnValueSet_Lambda([EnumColumn](int Value) { EnumColumn->TestValue = Value; }) .EnumValue_Lambda([EnumColumn]() { return EnumColumn->TestValue; }) .IsEnabled_Lambda([Chooser] { return !Chooser->HasDebugTarget(); })
108   Возвращает MakeColumnHeaderWidget(Chooser, Column, ColumnName, ColumnTooltip, ColumnIcon, DebugWidget, FChooserWidgetValueChanged::CreateLambda([EnumColumn]() { EnumColumn->EnumChanged(EnumColumn->InputValue.Get<FChooserParameterEnumBase>().GetEnum()); }))
117 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth() [ SNew(SBox).WidthOverride(Row < 0 ? 0 : 55) [ SNew(SButton).ButtonStyle(FAppStyle::Get(),"FlatButton").TextStyle(FAppStyle::Get(),"RichTextBlock.Bold").HAlign(HAlign_Center) .Visibility(Row < 0 ? EVisibility::Hidden : EVisibility::Visible) .Text_Lambda([EnumColumn, Row]() { if (EnumColumn->RowValues.IsValidIndex(Row)) { switch (EnumColumn->RowValues[Row].Comparison) { case EEnumColumnCellValueComparison::MatchEqual: return LOCTEXT("CompEqual", "="); case EEnumColumnCellValueComparison::MatchNotEqual: return LOCTEXT("CompNotEqual", "Not"); case EEnumColumnCellValueComparison::MatchAny: return LOCTEXT("CompAny", "Any"); } } return FText::GetEmpty(); }) .OnClicked_Lambda([EnumColumn, Chooser, Row]() { if (EnumColumn->RowValues.IsValidIndex(Row)) { const FScopedTransaction Transaction(LOCTEXT("Edit Comparison", "Edit Comparison Operation")); Chooser->Modify(true); // cycle through comparison options EEnumColumnCellValueComparison& Comparison = EnumColumn->RowValues[Row].Comparison; const int32 NextComparison = (static_cast<int32>(Comparison) + 1) % static_cast<int32>(EEnumColumnCellValueComparison::Modulus); Comparison = static_cast<EEnumColumnCellValueComparison>(NextComparison); } return FReply::Handled(); }) ] ] + SHorizontalBox::Slot().FillWidth(1) [ SNew(SEnumCell) .Enum_Lambda([EnumColumn]() { return EnumColumn->GetEnum(); }) .OnValueSet_Lambda([Chooser, EnumColumn, Row](int Value) { FScopedTransaction Transaction(LOCTEXT("Set Enum Value", "Set Enum Value")); Chooser->Modify(); if (EnumColumn->RowValues.IsValidIndex(Row)) { EnumColumn->RowValues[Row].Value = static_cast<uint8>(Value); if (EnumColumn->InputValue.IsValid()) { if (const UEnum* Enum = EnumColumn->InputValue.Get<FChooserParameterEnumBase>().GetEnum()) { EnumColumn->RowValues[Row].ValueName = Enum->GetNameByValue(Value); } } } }) .EnumValue_Lambda([EnumColumn, Row]() { return EnumColumn->RowValues.IsValidIndex(Row) ? static_cast<int32>(EnumColumn->RowValues[Row].Value) : 0; }) .Visibility_Lambda([EnumColumn,Column, Row]() { return (EnumColumn->RowValues.IsValidIndex(Row) && EnumColumn->RowValues[Row].Comparison == EEnumColumnCellValueComparison::MatchAny) ? EVisibility::Collapsed : EVisibility::Visible; }) ]
```

<a id="sym-124461"></a>

## UE::ChooserEditor::CreateEnumColumnWidget::__anon4ffdbba60402

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.cpp, строка 102 · function

```
UE::ChooserEditor::CreateEnumColumnWidget::__anon4ffdbba60402()
```

Лямбда AST · строки 102–102

```
102 Захват лямбды — [EnumColumn]
102 Возвращает EnumColumn->GetEnum()
```

<a id="sym-124462"></a>

## UE::ChooserEditor::CreateEnumColumnWidget::__anon4ffdbba60502

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.cpp, строка 103 · function

```
UE::ChooserEditor::CreateEnumColumnWidget::__anon4ffdbba60502(int Value)
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — [EnumColumn]
103 Записывает в EnumColumn->TestValue значение Value
```

<a id="sym-124463"></a>

## UE::ChooserEditor::CreateEnumColumnWidget::__anon4ffdbba60602

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.cpp, строка 104 · function

```
UE::ChooserEditor::CreateEnumColumnWidget::__anon4ffdbba60602()
```

Лямбда AST · строки 104–104

```
104 Захват лямбды — [EnumColumn]
104 Возвращает EnumColumn->TestValue
```

<a id="sym-124464"></a>

## UE::ChooserEditor::CreateEnumColumnWidget::__anon4ffdbba60702

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.cpp, строка 105 · function

```
UE::ChooserEditor::CreateEnumColumnWidget::__anon4ffdbba60702
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — [Chooser]
105 Возвращает !Chooser->HasDebugTarget()
```

<a id="sym-124465"></a>

## UE::ChooserEditor::CreateEnumColumnWidget::__anon4ffdbba60802

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.cpp, строка 110 · function

```
UE::ChooserEditor::CreateEnumColumnWidget::__anon4ffdbba60802()
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — [EnumColumn]
111 Вызывает EnumColumn->EnumChanged(EnumColumn->InputValue.Get<FChooserParameterEnumBase>().GetEnum())
```

<a id="sym-124466"></a>

## UE::ChooserEditor::CreateEnumColumnWidget::__anon4ffdbba60902

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.cpp, строка 125 · function

```
UE::ChooserEditor::CreateEnumColumnWidget::__anon4ffdbba60902()
```

Лямбда AST · строки 125–141

```
124 Захват лямбды — [EnumColumn, Row]
126 Если (EnumColumn->RowValues.IsValidIndex(Row))
128   Выбор ветви — switch (EnumColumn->RowValues[Row].Comparison)
130     Ветка EEnumColumnCellValueComparison::MatchEqual
131       Возвращает LOCTEXT("CompEqual", "=")
133     Ветка EEnumColumnCellValueComparison::MatchNotEqual
134       Возвращает LOCTEXT("CompNotEqual", "Not")
136     Ветка EEnumColumnCellValueComparison::MatchAny
137       Возвращает LOCTEXT("CompAny", "Any")
140 Возвращает FText::GetEmpty()
```

<a id="sym-124467"></a>

## UE::ChooserEditor::CreateEnumColumnWidget::__anon4ffdbba60a02

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.cpp, строка 143 · function

```
UE::ChooserEditor::CreateEnumColumnWidget::__anon4ffdbba60a02()
```

Лямбда AST · строки 143–154

```
142 Захват лямбды — [EnumColumn, Chooser, Row]
144 Если (EnumColumn->RowValues.IsValidIndex(Row))
146   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Edit Comparison", "Edit Comparison Operation"));
147   Вызывает Chooser->Modify(true)
149   Объявляет — EEnumColumnCellValueComparison& Comparison = EnumColumn->RowValues[Row].Comparison;
150   Объявляет — const int32 NextComparison = (static_cast<int32>(Comparison) + 1) % static_cast<int32>(EEnumColumnCellValueComparison::Modulus);
151   Записывает в Comparison значение static_cast<EEnumColumnCellValueComparison>(NextComparison)
153 Возвращает FReply::Handled()
```

<a id="sym-124468"></a>

## UE::ChooserEditor::CreateEnumColumnWidget::__anon4ffdbba60b02

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.cpp, строка 160 · function

```
UE::ChooserEditor::CreateEnumColumnWidget::__anon4ffdbba60b02()
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — [EnumColumn]
160 Возвращает EnumColumn->GetEnum()
```

<a id="sym-124469"></a>

## UE::ChooserEditor::CreateEnumColumnWidget::__anon4ffdbba60c02

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.cpp, строка 162 · function

```
UE::ChooserEditor::CreateEnumColumnWidget::__anon4ffdbba60c02(int Value)
```

Лямбда AST · строки 162–178

```
161 Захват лямбды — [Chooser, EnumColumn, Row]
163 Объявляет — FScopedTransaction Transaction(LOCTEXT("Set Enum Value", "Set Enum Value"));
164 Вызывает Chooser->Modify()
166 Если (EnumColumn->RowValues.IsValidIndex(Row))
168   Записывает в EnumColumn->RowValues[Row].Value значение static_cast<uint8>(Value)
170   Если (EnumColumn->InputValue.IsValid())
172     Если (const UEnum* Enum = EnumColumn->InputValue.Get<FChooserParameterEnumBase>().GetEnum())
174       Записывает в EnumColumn->RowValues[Row].ValueName значение Enum->GetNameByValue(Value)
```

<a id="sym-124470"></a>

## UE::ChooserEditor::CreateEnumColumnWidget::__anon4ffdbba60d02

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.cpp, строка 180 · function

```
UE::ChooserEditor::CreateEnumColumnWidget::__anon4ffdbba60d02()
```

Лямбда AST · строки 180–182

```
179 Захват лямбды — [EnumColumn, Row]
181 Возвращает EnumColumn->RowValues.IsValidIndex(Row) ? static_cast<int32>(EnumColumn->RowValues[Row].Value) : 0
```

<a id="sym-124471"></a>

## UE::ChooserEditor::CreateEnumColumnWidget::__anon4ffdbba60e02

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.cpp, строка 184 · function

```
UE::ChooserEditor::CreateEnumColumnWidget::__anon4ffdbba60e02()
```

Лямбда AST · строки 184–189

```
183 Захват лямбды — [EnumColumn,Column, Row]
185 Возвращает (EnumColumn->RowValues.IsValidIndex(Row) && EnumColumn->RowValues[Row].Comparison == EEnumColumnCellValueComparison::MatchAny) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-124472"></a>

## UE::ChooserEditor::CreateEnumPropertyWidget

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.cpp, строка 193 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateEnumPropertyWidget(bool bReadOnly,UObject * TransactionObject,void * Value,UClass * ResultBaseClass,FChooserWidgetValueChanged ValueChanged)
```

AST · строки 193–202

```
195 Объявляет — IHasContextClass* HasContextClass = Cast<IHasContextClass>(TransactionObject);
197 Объявляет — FEnumContextProperty* ContextProperty = reinterpret_cast<FEnumContextProperty*>(Value);
199 Возвращает SNew(SPropertyAccessChainWidget).ContextClassOwner(HasContextClass).AllowFunctions(false).BindingColor("BytePinTypeColor").TypeFilter("enum") .PropertyBindingValue(&ContextProperty->Binding) .OnValueChanged(ValueChanged)
```

<a id="sym-124473"></a>

## UE::ChooserEditor::CreateEnumPropertyMenus

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.cpp, строка 204 · function

```
void UE::ChooserEditor::CreateEnumPropertyMenus(UObject * TransactionObject,const IHasContextClass * ContextClassOwner,FInstancedStruct * Parameter,FMenuBuilder & MenuBuilder,TFunction<void ()> BindingChanged)
```

AST · строки 204–207

```
206 Вызывает CreatePropertyAccessMenus<FEnumContextProperty>("enum", TransactionObject, ContextClassOwner, Parameter, MenuBuilder, BindingChanged)
```

<a id="sym-124474"></a>

## UE::ChooserEditor::RegisterEnumWidgets

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.cpp, строка 209 · function

```
void UE::ChooserEditor::RegisterEnumWidgets()
```

AST · строки 209–215

```
211 Вызывает FObjectChooserWidgetFactories::RegisterParameterMenuCreator(FChooserParameterEnumBase::StaticStruct(), CreateEnumPropertyMenus)
213 Вызывает FObjectChooserWidgetFactories::RegisterWidgetCreator(FEnumContextProperty::StaticStruct(), CreateEnumPropertyWidget)
214 Вызывает FObjectChooserWidgetFactories::RegisterColumnWidgetCreator(FEnumColumn::StaticStruct(), CreateEnumColumnWidget)
```

<a id="sym-124475"></a>

## UE::ChooserEditor::SEnumCell::DECLARE_DELEGATE_OneParam

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.h, строка 18 · prototype

```
UE::ChooserEditor::SEnumCell::DECLARE_DELEGATE_OneParam(FOnValueSet,int)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueSet,int). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-124476"></a>

## UE::ChooserEditor::SEnumCell::SLATE_BEGIN_ARGS

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.h, строка 20 · function

```
UE::ChooserEditor::SEnumCell::SLATE_BEGIN_ARGS(SEnumCell)
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-124477"></a>

## UE::ChooserEditor::SEnumCell::SLATE_ATTRIBUTE

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.h, строка 23 · prototype

```
UE::ChooserEditor::SEnumCell::SLATE_ATTRIBUTE(const UEnum *,Enum)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-124478"></a>

## UE::ChooserEditor::SEnumCell::SLATE_ATTRIBUTE

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.h, строка 24 · prototype

```
UE::ChooserEditor::SEnumCell::SLATE_ATTRIBUTE(int32,EnumValue)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-124479"></a>

## UE::ChooserEditor::SEnumCell::SLATE_EVENT

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.h, строка 25 · prototype

```
UE::ChooserEditor::SEnumCell::SLATE_EVENT(FOnValueSet,OnValueSet)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-124480"></a>

## UE::ChooserEditor::SEnumCell::CreateEnumComboBox

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.h, строка 30 · prototype

```
TSharedRef<SWidget> UE::ChooserEditor::SEnumCell::CreateEnumComboBox()
```

[Разбор связанной реализации](symbols-0125.md#sym-124456)

<a id="sym-124481"></a>

## UE::ChooserEditor::SEnumCell::Construct

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.h, строка 32 · prototype

```
void UE::ChooserEditor::SEnumCell::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0125.md#sym-124459)

<a id="sym-124482"></a>

## UE::ChooserEditor::SEnumCell::~SEnumCell

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.h, строка 34 · prototype

```
UE::ChooserEditor::SEnumCell::~SEnumCell()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-124483"></a>

## UE::ChooserEditor::RegisterEnumWidgets

Plugins/Chooser/Source/ChooserEditor/Private/EnumColumnEditor.h, строка 42 · prototype

```
void UE::ChooserEditor::RegisterEnumWidgets()
```

[Разбор связанной реализации](symbols-0125.md#sym-124474)

<a id="sym-124484"></a>

## UE::ChooserEditor::CreateFloatDistanceColumnWidget

Plugins/Chooser/Source/ChooserEditor/Private/FloatDistanceColumnEditor.cpp, строка 23 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateFloatDistanceColumnWidget(UChooserTable * Chooser,FChooserColumnBase * Column,int Row)
```

AST · строки 23–66

```
25 Объявляет — FFloatDistanceColumn* FloatDistanceColumn = static_cast<FFloatDistanceColumn*>(Column);
27 Если (Row == ColumnWidget_SpecialIndex_Fallback)
29   Возвращает SNullWidget::NullWidget
31 Иначе
31   Если (Row == ColumnWidget_SpecialIndex_Header)
35     Объявляет — const FSlateBrush* ColumnIcon = FCoreStyle::Get().GetBrush("Icons.SortUp");
36     Объявляет — const FText ColumnTooltip = LOCTEXT("Float difference tooltip", "Float Difference Column: rows receive a Score based on how different the input float is from the row value");
37     Объявляет — const FText ColumnName = LOCTEXT("Float Difference","Float Difference");
39     Объявляет — TSharedPtr<SWidget> DebugWidget = nullptr;
40     Если (Chooser->GetEnableDebugTesting())
42       Записывает в DebugWidget значение SNew(SNumericEntryBox<float>) .IsEnabled_Lambda([Chooser](){ return !Chooser->HasDebugTarget(); }) .Value_Lambda([FloatDistanceColumn]() { return FloatDistanceColumn->TestValue; }) .OnValueCommitted_Lambda([Chooser, FloatDistanceColumn](float NewValue, ETextCommit::Type CommitType) { FloatDistanceColumn->TestValue = NewValue; })
48     Возвращает MakeColumnHeaderWidget(Chooser, Column, ColumnName, ColumnTooltip, ColumnIcon, DebugWidget)
52 Возвращает SNew(SNumericEntryBox<float>) .Value_Lambda([FloatDistanceColumn, Row]() { return (FloatDistanceColumn->RowValues.IsValidIndex(Row)) ? FloatDistanceColumn->RowValues[Row].Value : 0; }) .OnValueCommitted_Lambda([Chooser, FloatDistanceColumn, Row](float NewValue, ETextCommit::Type CommitType) { if (FloatDistanceColumn->RowValues.IsValidIndex(Row)) { const FScopedTransaction Transaction(LOCTEXT("Edit Float Distance Value", "Edit Float Distance Value")); Chooser->Modify(true); FloatDistanceColumn->RowValues[Row].Value = NewValue; } })
```

<a id="sym-124485"></a>

## UE::ChooserEditor::CreateFloatDistanceColumnWidget::__anonccff35520102

Plugins/Chooser/Source/ChooserEditor/Private/FloatDistanceColumnEditor.cpp, строка 43 · function

```
UE::ChooserEditor::CreateFloatDistanceColumnWidget::__anonccff35520102()
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — [Chooser]
43 Возвращает !Chooser->HasDebugTarget()
```

<a id="sym-124486"></a>

## UE::ChooserEditor::CreateFloatDistanceColumnWidget::__anonccff35520202

Plugins/Chooser/Source/ChooserEditor/Private/FloatDistanceColumnEditor.cpp, строка 44 · function

```
UE::ChooserEditor::CreateFloatDistanceColumnWidget::__anonccff35520202()
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — [FloatDistanceColumn]
44 Возвращает FloatDistanceColumn->TestValue
```

<a id="sym-124487"></a>

## UE::ChooserEditor::CreateFloatDistanceColumnWidget::__anonccff35520302

Plugins/Chooser/Source/ChooserEditor/Private/FloatDistanceColumnEditor.cpp, строка 45 · function

```
UE::ChooserEditor::CreateFloatDistanceColumnWidget::__anonccff35520302(float NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — [Chooser, FloatDistanceColumn]
45 Записывает в FloatDistanceColumn->TestValue значение NewValue
```

<a id="sym-124488"></a>

## UE::ChooserEditor::CreateFloatDistanceColumnWidget::__anonccff35520402

Plugins/Chooser/Source/ChooserEditor/Private/FloatDistanceColumnEditor.cpp, строка 54 · function

```
UE::ChooserEditor::CreateFloatDistanceColumnWidget::__anonccff35520402()
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — [FloatDistanceColumn, Row]
55 Возвращает (FloatDistanceColumn->RowValues.IsValidIndex(Row)) ? FloatDistanceColumn->RowValues[Row].Value : 0
```

<a id="sym-124489"></a>

## UE::ChooserEditor::CreateFloatDistanceColumnWidget::__anonccff35520502

Plugins/Chooser/Source/ChooserEditor/Private/FloatDistanceColumnEditor.cpp, строка 58 · function

```
UE::ChooserEditor::CreateFloatDistanceColumnWidget::__anonccff35520502(float NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 58–65

```
57 Захват лямбды — [Chooser, FloatDistanceColumn, Row]
59 Если (FloatDistanceColumn->RowValues.IsValidIndex(Row))
61   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Edit Float Distance Value", "Edit Float Distance Value"));
62   Вызывает Chooser->Modify(true)
63   Записывает в FloatDistanceColumn->RowValues[Row].Value значение NewValue
```

<a id="sym-124490"></a>

## UE::ChooserEditor::RegisterFloatDistanceWidgets

Plugins/Chooser/Source/ChooserEditor/Private/FloatDistanceColumnEditor.cpp, строка 69 · function

```
void UE::ChooserEditor::RegisterFloatDistanceWidgets()
```

AST · строки 69–72

```
71 Вызывает FObjectChooserWidgetFactories::RegisterColumnWidgetCreator(FFloatDistanceColumn::StaticStruct(), CreateFloatDistanceColumnWidget)
```

<a id="sym-124491"></a>

## UE::ChooserEditor::RegisterFloatDistanceWidgets

Plugins/Chooser/Source/ChooserEditor/Private/FloatDistanceColumnEditor.h, строка 11 · prototype

```
void UE::ChooserEditor::RegisterFloatDistanceWidgets()
```

[Разбор связанной реализации](symbols-0125.md#sym-124490)

<a id="sym-124492"></a>

## UFloatAutoPopulatorBlueprint::AutoPopulate

Plugins/Chooser/Source/ChooserEditor/Private/FloatDistanceColumnEditor.h, строка 20 · prototype

```
void UFloatAutoPopulatorBlueprint::AutoPopulate(UObject * Object,bool & Success,float & Value)
```

Явное объявление · строки 20–20

```
20 Объявляет событие UFloatAutoPopulatorBlueprint::AutoPopulate для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-124493"></a>

## UFloatAutoPopulatorBlueprint::NativeAutoPopulate

Plugins/Chooser/Source/ChooserEditor/Private/FloatDistanceColumnEditor.h, строка 22 · function

```
void UFloatAutoPopulatorBlueprint::NativeAutoPopulate(UObject * InObject,bool & OutSuccess,float & OutValue)
```

Передаёт управление AutoPopulate с аргументами InObject, OutSuccess, OutValue. Сам вызов записан как отдельная инструкция.

AST · строки 22–22

```
22 Вызывает AutoPopulate(InObject, OutSuccess, OutValue)
```

<a id="sym-124494"></a>

## UE::ChooserEditor::CreateFloatPropertyWidget

Plugins/Chooser/Source/ChooserEditor/Private/FloatRangeColumnEditor.cpp, строка 27 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateFloatPropertyWidget(bool bReadOnly,UObject * TransactionObject,void * Value,UClass * ResultBaseClass,FChooserWidgetValueChanged ValueChanged)
```

AST · строки 27–36

```
29 Объявляет — IHasContextClass* HasContextClass = Cast<IHasContextClass>(TransactionObject);
31 Объявляет — FFloatContextProperty* ContextProperty = reinterpret_cast<FFloatContextProperty*>(Value);
33 Возвращает SNew(SPropertyAccessChainWidget).ContextClassOwner(HasContextClass).AllowFunctions(true).BindingColor("FloatPinTypeColor").TypeFilter("double") .PropertyBindingValue(&ContextProperty->Binding) .OnValueChanged(ValueChanged)
```

<a id="sym-124495"></a>

## UE::ChooserEditor::CreateFloatRangeColumnWidget

Plugins/Chooser/Source/ChooserEditor/Private/FloatRangeColumnEditor.cpp, строка 38 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateFloatRangeColumnWidget(UChooserTable * Chooser,FChooserColumnBase * Column,int Row)
```

AST · строки 38–155

```
40 Объявляет — FFloatRangeColumn* FloatRangeColumn = static_cast<FFloatRangeColumn*>(Column);
42 Если (Row == ColumnWidget_SpecialIndex_Fallback)
44   Возвращает SNullWidget::NullWidget
46 Иначе
46   Если (Row == ColumnWidget_SpecialIndex_Header)
49     Объявляет — const FSlateBrush* ColumnIcon = FCoreStyle::Get().GetBrush("Icons.Filter");
50     Объявляет — const FText ColumnTooltip = LOCTEXT("Float Range Tooltip", "Float Range: cells pass if the input value is within the range specified in the cell");
51     Объявляет — const FText ColumnName = LOCTEXT("Float Range","Float Range");
53     Объявляет — TSharedPtr<SWidget> DebugWidget = nullptr;
54     Если (Chooser->GetEnableDebugTesting())
56       Записывает в DebugWidget значение SNew(SNumericEntryBox<float>).IsEnabled_Lambda([Chooser](){ return !Chooser->HasDebugTarget(); }) .Value_Lambda([FloatRangeColumn]() { return FloatRangeColumn->TestValue; }) .OnValueCommitted_Lambda([Chooser, FloatRangeColumn](float NewValue, ETextCommit::Type CommitType) { FloatRangeColumn->TestValue = NewValue; })
64     Возвращает MakeColumnHeaderWidget(Chooser, Column, ColumnName, ColumnTooltip, ColumnIcon, DebugWidget)
68 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ SNew(STextBlock).Text(LOCTEXT("FloatRangeLeft", "(")) ] + SHorizontalBox::Slot().FillWidth(0.5f) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SNumericEntryBox<float>) .Visibility_Lambda([FloatRangeColumn, Row] { return (FloatRangeColumn->RowValues.IsValidIndex(Row) && FloatRangeColumn->RowValues[Row].bNoMin) ? EVisibility::Hidden : EVisibility::Visible; }) .MaxValue_Lambda([FloatRangeColumn, Row]() { return (FloatRangeColumn->RowValues.IsValidIndex(Row)) ? FloatRangeColumn->RowValues[Row].Max : 0; }) .Value_Lambda([FloatRangeColumn, Row]() { return (FloatRangeColumn->RowValues.IsValidIndex(Row)) ? FloatRangeColumn->RowValues[Row].Min : 0; }) .OnValueCommitted_Lambda([Chooser, FloatRangeColumn, Row](float NewValue, ETextCommit::Type CommitType) { if (FloatRangeColumn->RowValues.IsValidIndex(Row)) { const FScopedTransaction Transaction(LOCTEXT("Edit Min Value", "Edit Min Value")); Chooser->Modify(true); FloatRangeColumn->RowValues[Row].Min = NewValue; } }) ] + SOverlay::Slot() [ SNew(SEditableTextBox).IsReadOnly(true).Text(LOCTEXT("negativeinfinity","-∞")) .Visibility_Lambda([FloatRangeColumn, Row] { return (FloatRangeColumn->RowValues.IsValidIndex(Row) && FloatRangeColumn->RowValues[Row].bNoMin) ? EVisibility::Visible : EVisibility::Hidden; }) ] ] + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ SNew(STextBlock).Text(LOCTEXT("FloatRangeComma", " ,")) ] + SHorizontalBox::Slot().FillWidth(0.5f) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SNumericEntryBox<float>) .Visibility_Lambda([FloatRangeColumn, Row] { return (FloatRangeColumn->RowValues.IsValidIndex(Row) && FloatRangeColumn->RowValues[Row].bNoMax) ? EVisibility::Hidden : EVisibility::Visible; }) .MinValue_Lambda([FloatRangeColumn, Row]() { return (FloatRangeColumn->RowValues.IsValidIndex(Row)) ? FloatRangeColumn->RowValues[Row].Min : 0; }) .Value_Lambda([FloatRangeColumn, Row]() { return (FloatRangeColumn->RowValues.IsValidIndex(Row)) ? FloatRangeColumn->RowValues[Row].Max : 0; }) .OnValueCommitted_Lambda([Chooser, FloatRangeColumn, Row](float NewValue, ETextCommit::Type CommitType) { if (FloatRangeColumn->RowValues.IsValidIndex(Row)) { const FScopedTransaction Transaction(LOCTEXT("Edit Max", "Edit Max Value")); Chooser->Modify(true); FloatRangeColumn->RowValues[Row].Max = NewValue; } }) ] + SOverlay::Slot() [ SNew(SEditableTextBox).IsReadOnly(true).Text(LOCTEXT("infinity","∞")) .Visibility_Lambda([FloatRangeColumn, Row] { return (FloatRangeColumn->RowValues.IsValidIndex(Row) && FloatRangeColumn->RowValues[Row].bNoMax) ? EVisibility::Visible : EVisibility::Hidden; }) ] ] + SHorizontalBox::Slot().AutoWidth().VAlign(VAlign_Center) [ SNew(STextBlock).Text(LOCTEXT("FloatRangeRight", " )")) ]
```

<a id="sym-124496"></a>

## UE::ChooserEditor::CreateFloatRangeColumnWidget::__anon641335140102

Plugins/Chooser/Source/ChooserEditor/Private/FloatRangeColumnEditor.cpp, строка 56 · function

```
UE::ChooserEditor::CreateFloatRangeColumnWidget::__anon641335140102()
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — [Chooser]
56 Возвращает !Chooser->HasDebugTarget()
```

<a id="sym-124497"></a>

## UE::ChooserEditor::CreateFloatRangeColumnWidget::__anon641335140202

Plugins/Chooser/Source/ChooserEditor/Private/FloatRangeColumnEditor.cpp, строка 57 · function

```
UE::ChooserEditor::CreateFloatRangeColumnWidget::__anon641335140202()
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — [FloatRangeColumn]
57 Возвращает FloatRangeColumn->TestValue
```

<a id="sym-124498"></a>

## UE::ChooserEditor::CreateFloatRangeColumnWidget::__anon641335140302

Plugins/Chooser/Source/ChooserEditor/Private/FloatRangeColumnEditor.cpp, строка 59 · function

```
UE::ChooserEditor::CreateFloatRangeColumnWidget::__anon641335140302(float NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — [Chooser, FloatRangeColumn]
60 Записывает в FloatRangeColumn->TestValue значение NewValue
```

<a id="sym-124499"></a>

## UE::ChooserEditor::CreateFloatRangeColumnWidget::__anon641335140402

Plugins/Chooser/Source/ChooserEditor/Private/FloatRangeColumnEditor.cpp, строка 80 · function

```
UE::ChooserEditor::CreateFloatRangeColumnWidget::__anon641335140402
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [FloatRangeColumn, Row]
81 Возвращает (FloatRangeColumn->RowValues.IsValidIndex(Row) && FloatRangeColumn->RowValues[Row].bNoMin) ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-124500"></a>

## UE::ChooserEditor::CreateFloatRangeColumnWidget::__anon641335140502

Plugins/Chooser/Source/ChooserEditor/Private/FloatRangeColumnEditor.cpp, строка 84 · function

```
UE::ChooserEditor::CreateFloatRangeColumnWidget::__anon641335140502()
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [FloatRangeColumn, Row]
85 Возвращает (FloatRangeColumn->RowValues.IsValidIndex(Row)) ? FloatRangeColumn->RowValues[Row].Max : 0
```

<a id="sym-124501"></a>

## UE::ChooserEditor::CreateFloatRangeColumnWidget::__anon641335140602

Plugins/Chooser/Source/ChooserEditor/Private/FloatRangeColumnEditor.cpp, строка 88 · function

```
UE::ChooserEditor::CreateFloatRangeColumnWidget::__anon641335140602()
```

Лямбда AST · строки 88–90

```
87 Захват лямбды — [FloatRangeColumn, Row]
89 Возвращает (FloatRangeColumn->RowValues.IsValidIndex(Row)) ? FloatRangeColumn->RowValues[Row].Min : 0
```

<a id="sym-124502"></a>

## UE::ChooserEditor::CreateFloatRangeColumnWidget::__anon641335140702

Plugins/Chooser/Source/ChooserEditor/Private/FloatRangeColumnEditor.cpp, строка 92 · function

```
UE::ChooserEditor::CreateFloatRangeColumnWidget::__anon641335140702(float NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 92–99

```
91 Захват лямбды — [Chooser, FloatRangeColumn, Row]
93 Если (FloatRangeColumn->RowValues.IsValidIndex(Row))
95   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Edit Min Value", "Edit Min Value"));
96   Вызывает Chooser->Modify(true)
97   Записывает в FloatRangeColumn->RowValues[Row].Min значение NewValue
```

<a id="sym-124503"></a>

## UE::ChooserEditor::CreateFloatRangeColumnWidget::__anon641335140802

Plugins/Chooser/Source/ChooserEditor/Private/FloatRangeColumnEditor.cpp, строка 105 · function

```
UE::ChooserEditor::CreateFloatRangeColumnWidget::__anon641335140802
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — [FloatRangeColumn, Row]
106 Возвращает (FloatRangeColumn->RowValues.IsValidIndex(Row) && FloatRangeColumn->RowValues[Row].bNoMin) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-124504"></a>

## UE::ChooserEditor::CreateFloatRangeColumnWidget::__anon641335140902

Plugins/Chooser/Source/ChooserEditor/Private/FloatRangeColumnEditor.cpp, строка 121 · function

```
UE::ChooserEditor::CreateFloatRangeColumnWidget::__anon641335140902
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [FloatRangeColumn, Row]
122 Возвращает (FloatRangeColumn->RowValues.IsValidIndex(Row) && FloatRangeColumn->RowValues[Row].bNoMax) ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-124505"></a>

## UE::ChooserEditor::CreateFloatRangeColumnWidget::__anon641335140a02

Plugins/Chooser/Source/ChooserEditor/Private/FloatRangeColumnEditor.cpp, строка 125 · function

```
UE::ChooserEditor::CreateFloatRangeColumnWidget::__anon641335140a02()
```

Лямбда AST · строки 125–127

```
124 Захват лямбды — [FloatRangeColumn, Row]
126 Возвращает (FloatRangeColumn->RowValues.IsValidIndex(Row)) ? FloatRangeColumn->RowValues[Row].Min : 0
```

<a id="sym-124506"></a>

## UE::ChooserEditor::CreateFloatRangeColumnWidget::__anon641335140b02

Plugins/Chooser/Source/ChooserEditor/Private/FloatRangeColumnEditor.cpp, строка 129 · function

```
UE::ChooserEditor::CreateFloatRangeColumnWidget::__anon641335140b02()
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [FloatRangeColumn, Row]
130 Возвращает (FloatRangeColumn->RowValues.IsValidIndex(Row)) ? FloatRangeColumn->RowValues[Row].Max : 0
```

<a id="sym-124507"></a>

## UE::ChooserEditor::CreateFloatRangeColumnWidget::__anon641335140c02

Plugins/Chooser/Source/ChooserEditor/Private/FloatRangeColumnEditor.cpp, строка 133 · function

```
UE::ChooserEditor::CreateFloatRangeColumnWidget::__anon641335140c02(float NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 133–140

```
132 Захват лямбды — [Chooser, FloatRangeColumn, Row]
134 Если (FloatRangeColumn->RowValues.IsValidIndex(Row))
136   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Edit Max", "Edit Max Value"));
137   Вызывает Chooser->Modify(true)
138   Записывает в FloatRangeColumn->RowValues[Row].Max значение NewValue
```

<a id="sym-124508"></a>

## UE::ChooserEditor::CreateFloatRangeColumnWidget::__anon641335140d02

Plugins/Chooser/Source/ChooserEditor/Private/FloatRangeColumnEditor.cpp, строка 146 · function

```
UE::ChooserEditor::CreateFloatRangeColumnWidget::__anon641335140d02
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — [FloatRangeColumn, Row]
147 Возвращает (FloatRangeColumn->RowValues.IsValidIndex(Row) && FloatRangeColumn->RowValues[Row].bNoMax) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-124509"></a>

## UE::ChooserEditor::CreateFloatPropertyMenus

Plugins/Chooser/Source/ChooserEditor/Private/FloatRangeColumnEditor.cpp, строка 157 · function

```
void UE::ChooserEditor::CreateFloatPropertyMenus(UObject * TransactionObject,const IHasContextClass * ContextClassOwner,FInstancedStruct * Parameter,FMenuBuilder & MenuBuilder,TFunction<void ()> BindingChanged)
```

AST · строки 157–160

```
159 Вызывает CreatePropertyAccessMenus<FFloatContextProperty>("double", TransactionObject, ContextClassOwner, Parameter, MenuBuilder, BindingChanged)
```

<a id="sym-124510"></a>

## UE::ChooserEditor::RegisterFloatRangeWidgets

Plugins/Chooser/Source/ChooserEditor/Private/FloatRangeColumnEditor.cpp, строка 162 · function

```
void UE::ChooserEditor::RegisterFloatRangeWidgets()
```

AST · строки 162–168

```
164 Вызывает FObjectChooserWidgetFactories::RegisterWidgetCreator(FFloatContextProperty::StaticStruct(), CreateFloatPropertyWidget)
165 Вызывает FObjectChooserWidgetFactories::RegisterColumnWidgetCreator(FFloatRangeColumn::StaticStruct(), CreateFloatRangeColumnWidget)
167 Вызывает FObjectChooserWidgetFactories::RegisterParameterMenuCreator(FChooserParameterFloatBase::StaticStruct(), CreateFloatPropertyMenus)
```

<a id="sym-124511"></a>

## UE::ChooserEditor::RegisterFloatRangeWidgets

Plugins/Chooser/Source/ChooserEditor/Private/FloatRangeColumnEditor.h, строка 9 · prototype

```
void UE::ChooserEditor::RegisterFloatRangeWidgets()
```

[Разбор связанной реализации](symbols-0125.md#sym-124510)

<a id="sym-124512"></a>

## UE::ChooserEditor::FFrameTimeCustomization::CustomizeHeader

Plugins/Chooser/Source/ChooserEditor/Private/FrameTimeCustomization.cpp, строка 27 · function

```
void UE::ChooserEditor::FFrameTimeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 27–84

```
29 Объявляет — UEnum* TimeFloatFormatEnum = StaticEnum<ETimeFloatFormat>();
30 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SBox).WidthOverride(125).HeightOverride(20) [ SNew(SNumericEntryBox<float>) .MinFractionalDigits(0) .MaxFractionalDigits(3) .Font(FAppStyle::GetFontStyle("PropertyWindow.BoldFont")) .OverrideTextMargin(FMargin(8,0,8,0)) .Value_Lambda([PropertyHandle]() { float Value; PropertyHandle->GetValue(Value); return GTimeFloatDisplayFormat == ETimeFloatFormat::Frames ? Value * SecondsToFrames : Value; }) .OnValueCommitted_Lambda([PropertyHandle](float NewValue, ETextCommit::Type CommitType) { FScopedTransaction ScopedTransaction(LOCTEXT("Set Frame Time Value", "Set Frame Time Value")); PropertyHandle->NotifyPreChange(); PropertyHandle->EnumerateRawData([NewValue](void* RawData,int32 Index, int32 Num) { *static_cast<float*>(RawData) = GTimeFloatDisplayFormat == ETimeFloatFormat::Frames ? NewValue*FramesToSeconds : NewValue; return true; }); PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet); }) ] ] +SHorizontalBox::Slot().AutoWidth() [ SNew(SBox).WidthOverride(80).HeightOverride(20) [ SNew(SEnumComboBox, TimeFloatFormatEnum) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .CurrentValue_Lambda([]{return static_cast<int32>(GTimeFloatDisplayFormat);}) .ContentPadding(FMargin(0.0f, 0.0f)) .ToolTipText(LOCTEXT("FrameTimeToolTip","Select whether to display and edit the time as Seconds, or Frames (at 30 fps)")) .OnEnumSelectionChanged_Lambda([](uint32 NewValue, ESelectInfo::Type) { FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::Cleared); GTimeFloatDisplayFormat = static_cast<ETimeFloatFormat>(NewValue); }) ] ] ]
```

<a id="sym-124513"></a>

## UE::ChooserEditor::FFrameTimeCustomization::CustomizeHeader::__anon5ea578af0102

Plugins/Chooser/Source/ChooserEditor/Private/FrameTimeCustomization.cpp, строка 48 · function

```
UE::ChooserEditor::FFrameTimeCustomization::CustomizeHeader::__anon5ea578af0102()
```

Лямбда AST · строки 48–52

```
47 Захват лямбды — [PropertyHandle]
49 Объявляет — float Value;
50 Вызывает PropertyHandle->GetValue(Value)
51 Возвращает GTimeFloatDisplayFormat == ETimeFloatFormat::Frames ? Value * SecondsToFrames : Value
```

<a id="sym-124514"></a>

## UE::ChooserEditor::FFrameTimeCustomization::CustomizeHeader::__anon5ea578af0202

Plugins/Chooser/Source/ChooserEditor/Private/FrameTimeCustomization.cpp, строка 54 · function

```
UE::ChooserEditor::FFrameTimeCustomization::CustomizeHeader::__anon5ea578af0202(float NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 54–64

```
53 Захват лямбды — [PropertyHandle]
55 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("Set Frame Time Value", "Set Frame Time Value"));
56 Вызывает PropertyHandle->NotifyPreChange()
57 Вызывает PropertyHandle->EnumerateRawData([NewValue](void* RawData,int32 Index, int32 Num) { *static_cast<float*>(RawData) = GTimeFloatDisplayFormat == ETimeFloatFormat::Frames ? NewValue*FramesToSeconds : NewValue; return true; })
62 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-124515"></a>

## UE::ChooserEditor::FFrameTimeCustomization::CustomizeHeader::__anon5ea578af0202::__anon5ea578af0302

Plugins/Chooser/Source/ChooserEditor/Private/FrameTimeCustomization.cpp, строка 58 · function

```
UE::ChooserEditor::FFrameTimeCustomization::CustomizeHeader::__anon5ea578af0202::__anon5ea578af0302(void* RawData,int32 Index, int32 Num)
```

Лямбда AST · строки 58–61

```
57 Захват лямбды — [NewValue]
59 Записывает в *static_cast<float*>(RawData) значение GTimeFloatDisplayFormat == ETimeFloatFormat::Frames ? NewValue*FramesToSeconds : NewValue
60 Возвращает true
```

<a id="sym-124516"></a>

## UE::ChooserEditor::FFrameTimeCustomization::CustomizeHeader::__anon5ea578af0402

Plugins/Chooser/Source/ChooserEditor/Private/FrameTimeCustomization.cpp, строка 73 · function

```
UE::ChooserEditor::FFrameTimeCustomization::CustomizeHeader::__anon5ea578af0402
```

Лямбда AST · строки 73–73

```
73 Захват лямбды — []
73 Возвращает static_cast<int32>(GTimeFloatDisplayFormat)
```

<a id="sym-124517"></a>

## UE::ChooserEditor::FFrameTimeCustomization::CustomizeHeader::__anon5ea578af0502

Plugins/Chooser/Source/ChooserEditor/Private/FrameTimeCustomization.cpp, строка 77 · function

```
UE::ChooserEditor::FFrameTimeCustomization::CustomizeHeader::__anon5ea578af0502(uint32 NewValue, ESelectInfo::Type)
```

Лямбда AST · строки 77–80

```
76 Захват лямбды — []
78 Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::Cleared)
79 Записывает в GTimeFloatDisplayFormat значение static_cast<ETimeFloatFormat>(NewValue)
```

<a id="sym-124518"></a>

## UE::ChooserEditor::FFrameTimeCustomization::CustomizeChildren

Plugins/Chooser/Source/ChooserEditor/Private/FrameTimeCustomization.cpp, строка 87 · function

```
void UE::ChooserEditor::FFrameTimeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 87–89

```
88 Пустое тело функции.
```

<a id="sym-124519"></a>

## UE::ChooserEditor::FFrameTimePropertyTypeIdentifier::IsPropertyTypeCustomized

Plugins/Chooser/Source/ChooserEditor/Private/FrameTimeCustomization.h, строка 23 · function

```
bool UE::ChooserEditor::FFrameTimePropertyTypeIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & PropertyHandle) const
```

AST · строки 23–26

```
25 Возвращает PropertyHandle.HasMetaData(TEXT("FrameTimeEditor"))
```

<a id="sym-124520"></a>

## UE::ChooserEditor::FFrameTimeCustomization::CustomizeHeader

Plugins/Chooser/Source/ChooserEditor/Private/FrameTimeCustomization.h, строка 33 · prototype

```
void UE::ChooserEditor::FFrameTimeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0125.md#sym-124512)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-124521"></a>

## UE::ChooserEditor::FFrameTimeCustomization::CustomizeChildren

Plugins/Chooser/Source/ChooserEditor/Private/FrameTimeCustomization.h, строка 34 · prototype

```
void UE::ChooserEditor::FFrameTimeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0125.md#sym-124518)

<a id="sym-124522"></a>

## UE::ChooserEditor::CreateGameplayTagColumnWidget

Plugins/Chooser/Source/ChooserEditor/Private/GameplayTagColumnEditor.cpp, строка 22 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateGameplayTagColumnWidget(UChooserTable * Chooser,FChooserColumnBase * Column,int Row)
```

AST · строки 22–80

```
24 Объявляет — FGameplayTagColumn* GameplayTagColumn = static_cast<struct FGameplayTagColumn*>(Column);
26 Если (Row == ColumnWidget_SpecialIndex_Fallback)
28   Возвращает SNullWidget::NullWidget
30 Иначе
30   Если (Row == ColumnWidget_SpecialIndex_Header)
33     Объявляет — const FSlateBrush* ColumnIcon = FCoreStyle::Get().GetBrush("Icons.Filter");
34     Объявляет — const FText ColumnTooltip = LOCTEXT("Gameplay Tag Tooltip", "Gameplay Tag: cells pass if the input gameplay tag collection matches the cell data (according to comparison settings in the column properties).");
35     Объявляет — const FText ColumnName = LOCTEXT("Gameplay Tag","Gameplay Tag");
37     Объявляет — TSharedPtr<SWidget> DebugWidget = nullptr;
38     Если (Chooser->GetEnableDebugTesting())
40       Записывает в DebugWidget значение SNew(SGameplayTagContainerCombo) .IsEnabled_Lambda([Chooser]() { return !Chooser->HasDebugTarget(); }) .TagContainer_Lambda([GameplayTagColumn]() { return GameplayTagColumn->TestValue; }) .OnTagContainerChanged_Lambda([GameplayTagColumn](const FGameplayTagContainer& UpdatedTags) { GameplayTagColumn->TestValue = UpdatedTags; })
55     Возвращает MakeColumnHeaderWidget(Chooser, Column, ColumnName, ColumnTooltip, ColumnIcon, DebugWidget)
59 Возвращает SNew(SGameplayTagContainerCombo) .ReadOnly(false) .TagContainer_Lambda([GameplayTagColumn, Row]() { if (GameplayTagColumn->RowValues.IsValidIndex(Row)) { return GameplayTagColumn->RowValues[Row]; } else { return FGameplayTagContainer::EmptyContainer; } }) .OnTagContainerChanged_Lambda([GameplayTagColumn, Row](const FGameplayTagContainer& UpdatedTags) { if (GameplayTagColumn->RowValues.IsValidIndex(Row)) { GameplayTagColumn->RowValues[Row] = UpdatedTags; } } )
```

<a id="sym-124523"></a>

## UE::ChooserEditor::CreateGameplayTagColumnWidget::__anone4b2ebbd0102

Plugins/Chooser/Source/ChooserEditor/Private/GameplayTagColumnEditor.cpp, строка 42 · function

```
UE::ChooserEditor::CreateGameplayTagColumnWidget::__anone4b2ebbd0102()
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [Chooser]
43 Возвращает !Chooser->HasDebugTarget()
```

<a id="sym-124524"></a>

## UE::ChooserEditor::CreateGameplayTagColumnWidget::__anone4b2ebbd0202

Plugins/Chooser/Source/ChooserEditor/Private/GameplayTagColumnEditor.cpp, строка 46 · function

```
UE::ChooserEditor::CreateGameplayTagColumnWidget::__anone4b2ebbd0202()
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — [GameplayTagColumn]
47 Возвращает GameplayTagColumn->TestValue
```

<a id="sym-124525"></a>

## UE::ChooserEditor::CreateGameplayTagColumnWidget::__anone4b2ebbd0302

Plugins/Chooser/Source/ChooserEditor/Private/GameplayTagColumnEditor.cpp, строка 50 · function

```
UE::ChooserEditor::CreateGameplayTagColumnWidget::__anone4b2ebbd0302(const FGameplayTagContainer& UpdatedTags)
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — [GameplayTagColumn]
51 Записывает в GameplayTagColumn->TestValue значение UpdatedTags
```

<a id="sym-124526"></a>

## UE::ChooserEditor::CreateGameplayTagColumnWidget::__anone4b2ebbd0402

Plugins/Chooser/Source/ChooserEditor/Private/GameplayTagColumnEditor.cpp, строка 62 · function

```
UE::ChooserEditor::CreateGameplayTagColumnWidget::__anone4b2ebbd0402()
```

Лямбда AST · строки 62–71

```
61 Захват лямбды — [GameplayTagColumn, Row]
63 Если (GameplayTagColumn->RowValues.IsValidIndex(Row))
65   Возвращает GameplayTagColumn->RowValues[Row]
67 Иначе
69   Возвращает FGameplayTagContainer::EmptyContainer
```

<a id="sym-124527"></a>

## UE::ChooserEditor::CreateGameplayTagColumnWidget::__anone4b2ebbd0502

Plugins/Chooser/Source/ChooserEditor/Private/GameplayTagColumnEditor.cpp, строка 73 · function

```
UE::ChooserEditor::CreateGameplayTagColumnWidget::__anone4b2ebbd0502(const FGameplayTagContainer& UpdatedTags)
```

Лямбда AST · строки 73–78

```
72 Захват лямбды — [GameplayTagColumn, Row]
74 Если (GameplayTagColumn->RowValues.IsValidIndex(Row))
76   Записывает в GameplayTagColumn->RowValues[Row] значение UpdatedTags
```

<a id="sym-124528"></a>

## UE::ChooserEditor::CreateOutputGameplayTagColumnWidget

Plugins/Chooser/Source/ChooserEditor/Private/GameplayTagColumnEditor.cpp, строка 82 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateOutputGameplayTagColumnWidget(UChooserTable * Chooser,FChooserColumnBase * Column,int Row)
```

AST · строки 82–123

```
84 Объявляет — FOutputGameplayTagColumn* OutputGameplayTagColumn = static_cast<struct FOutputGameplayTagColumn*>(Column);
86 Если (Row == ColumnWidget_SpecialIndex_Fallback)
88   Возвращает SNullWidget::NullWidget
90 Иначе
90   Если (Row == ColumnWidget_SpecialIndex_Header)
93     Объявляет — const FSlateBrush* ColumnIcon = FCoreStyle::Get().GetBrush("Icons.ArrowRight");
94     Объявляет — const FText ColumnTooltip = LOCTEXT("Output Gameplay Tag Tooltip", "Output Gameplay Tag: writes the value from cell in the result row to the bound variable");
95     Объявляет — const FText ColumnName = LOCTEXT("Output Gameplay Tag", "Output Gameplay Tag");
97     Объявляет — TSharedPtr<SWidget> DebugWidget = nullptr;
98     Возвращает MakeColumnHeaderWidget(Chooser, Column, ColumnName, ColumnTooltip, ColumnIcon, DebugWidget)
102 Возвращает SNew(SGameplayTagContainerCombo) .ReadOnly(false) .TagContainer_Lambda([OutputGameplayTagColumn, Row]() { if (OutputGameplayTagColumn->RowValues.IsValidIndex(Row)) { return OutputGameplayTagColumn->RowValues[Row]; } else { return FGameplayTagContainer::EmptyContainer; } }) .OnTagContainerChanged_Lambda([OutputGameplayTagColumn, Row](const FGameplayTagContainer& UpdatedTags) { if (OutputGameplayTagColumn->RowValues.IsValidIndex(Row)) { OutputGameplayTagColumn->RowValues[Row] = UpdatedTags; } } )
```

<a id="sym-124529"></a>

## UE::ChooserEditor::CreateOutputGameplayTagColumnWidget::__anone4b2ebbd0602

Plugins/Chooser/Source/ChooserEditor/Private/GameplayTagColumnEditor.cpp, строка 105 · function

```
UE::ChooserEditor::CreateOutputGameplayTagColumnWidget::__anone4b2ebbd0602()
```

Лямбда AST · строки 105–114

```
104 Захват лямбды — [OutputGameplayTagColumn, Row]
106 Если (OutputGameplayTagColumn->RowValues.IsValidIndex(Row))
108   Возвращает OutputGameplayTagColumn->RowValues[Row]
110 Иначе
112   Возвращает FGameplayTagContainer::EmptyContainer
```

<a id="sym-124530"></a>

## UE::ChooserEditor::CreateOutputGameplayTagColumnWidget::__anone4b2ebbd0702

Plugins/Chooser/Source/ChooserEditor/Private/GameplayTagColumnEditor.cpp, строка 116 · function

```
UE::ChooserEditor::CreateOutputGameplayTagColumnWidget::__anone4b2ebbd0702(const FGameplayTagContainer& UpdatedTags)
```

Лямбда AST · строки 116–121

```
115 Захват лямбды — [OutputGameplayTagColumn, Row]
117 Если (OutputGameplayTagColumn->RowValues.IsValidIndex(Row))
119   Записывает в OutputGameplayTagColumn->RowValues[Row] значение UpdatedTags
```

<a id="sym-124531"></a>

## UE::ChooserEditor::CreateGameplayTagPropertyWidget

Plugins/Chooser/Source/ChooserEditor/Private/GameplayTagColumnEditor.cpp, строка 125 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateGameplayTagPropertyWidget(bool bReadOnly,UObject * TransactionObject,void * Value,UClass * ResultBaseClass,FChooserWidgetValueChanged ValueChanged)
```

AST · строки 125–134

```
127 Объявляет — IHasContextClass* HasContextClass = Cast<IHasContextClass>(TransactionObject);
129 Объявляет — FGameplayTagContextProperty* ContextProperty = reinterpret_cast<FGameplayTagContextProperty*>(Value);
131 Возвращает SNew(SPropertyAccessChainWidget).ContextClassOwner(HasContextClass).AllowFunctions(false).BindingColor("StructPinTypeColor").TypeFilter("FGameplayTagContainer") .PropertyBindingValue(&ContextProperty->Binding) .OnValueChanged(ValueChanged)
```

<a id="sym-124532"></a>

## UE::ChooserEditor::CreateGameplayTagPropertyMenus

Plugins/Chooser/Source/ChooserEditor/Private/GameplayTagColumnEditor.cpp, строка 136 · function

```
void UE::ChooserEditor::CreateGameplayTagPropertyMenus(UObject * TransactionObject,const IHasContextClass * ContextClassOwner,FInstancedStruct * Parameter,FMenuBuilder & MenuBuilder,TFunction<void ()> BindingChanged)
```

AST · строки 136–139

```
138 Вызывает CreatePropertyAccessMenus<FGameplayTagContextProperty>("FGameplayTagContainer", TransactionObject, ContextClassOwner, Parameter, MenuBuilder, BindingChanged)
```

<a id="sym-124533"></a>

## UE::ChooserEditor::RegisterGameplayTagWidgets

Plugins/Chooser/Source/ChooserEditor/Private/GameplayTagColumnEditor.cpp, строка 141 · function

```
void UE::ChooserEditor::RegisterGameplayTagWidgets()
```

AST · строки 141–148

```
143 Вызывает FObjectChooserWidgetFactories::RegisterParameterMenuCreator(FChooserParameterGameplayTagBase::StaticStruct(), CreateGameplayTagPropertyMenus)
145 Вызывает FObjectChooserWidgetFactories::RegisterWidgetCreator(FGameplayTagContextProperty::StaticStruct(), CreateGameplayTagPropertyWidget)
146 Вызывает FObjectChooserWidgetFactories::RegisterColumnWidgetCreator(FGameplayTagColumn::StaticStruct(), CreateGameplayTagColumnWidget)
147 Вызывает FObjectChooserWidgetFactories::RegisterColumnWidgetCreator(FOutputGameplayTagColumn::StaticStruct(), CreateOutputGameplayTagColumnWidget)
```

<a id="sym-124534"></a>

## UE::ChooserEditor::RegisterGameplayTagWidgets

Plugins/Chooser/Source/ChooserEditor/Private/GameplayTagColumnEditor.h, строка 9 · prototype

```
void UE::ChooserEditor::RegisterGameplayTagWidgets()
```

[Разбор связанной реализации](symbols-0125.md#sym-124533)

<a id="sym-124535"></a>

## UE::ChooserEditor::CreateGameplayTagQueryColumnWidget

Plugins/Chooser/Source/ChooserEditor/Private/GameplayTagQueryColumnEditor.cpp, строка 21 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateGameplayTagQueryColumnWidget(UChooserTable * Chooser,FChooserColumnBase * Column,int Row)
```

AST · строки 21–83

```
23 Объявляет — FGameplayTagQueryColumn* GameplayTagQueryColumn = static_cast<struct FGameplayTagQueryColumn*>(Column);
25 Если (Row == ColumnWidget_SpecialIndex_Fallback)
27   Возвращает SNullWidget::NullWidget
29 Иначе
29   Если (Row == ColumnWidget_SpecialIndex_Header)
32     Объявляет — const FSlateBrush* ColumnIcon = FCoreStyle::Get().GetBrush("Icons.Filter");
33     Объявляет — const FText ColumnTooltip = LOCTEXT("Gameplay Tag Query Tooltip", "Gameplay Tag Query: cells pass if the input gameplay tag collection matches the query specified in the column properties. Note that empty queries never pass.");
34     Объявляет — const FText ColumnName = LOCTEXT("Gameplay Tag Query","Gameplay Tag Query");
36     Объявляет — TSharedPtr<SWidget> DebugWidget = nullptr;
37     Если (Chooser->GetEnableDebugTesting())
39       Записывает в DebugWidget значение SNew(SSimpleComboButton) .IsEnabled_Lambda([Chooser]() { return !Chooser->HasDebugTarget(); }) .Text_Lambda([GameplayTagQueryColumn]() { FText Text = FText::FromString(GameplayTagQueryColumn->TestValue.ToStringSimple(false)); if (Text.IsEmpty()) { Text = LOCTEXT("None", "None"); } return Text; }) .OnGetMenuContent_Lambda([Chooser, GameplayTagQueryColumn]() { TArray<SGameplayTagWidget::FEditableGameplayTagContainerDatum> EditableContainers; EditableContainers.Emplace(Chooser, &(GameplayTagQueryColumn->TestValue)); return TSharedRef<SWidget>(SNew(SGameplayTagWidget, EditableContainers)); })
61     Возвращает MakeColumnHeaderWidget(Chooser, Column, ColumnName, ColumnTooltip, ColumnIcon, DebugWidget)
65 Возвращает SNew(SGameplayTagQueryEntryBox) .TagQuery_Lambda([GameplayTagQueryColumn, Row]() { if (GameplayTagQueryColumn->RowValues.IsValidIndex(Row)) { return GameplayTagQueryColumn->RowValues[Row]; } return FGameplayTagQuery::EmptyQuery; }) .ReadOnly(false) .DescriptionMaxWidth(1000.f) .OnTagQueryChanged_Lambda([GameplayTagQueryColumn, Row](const FGameplayTagQuery& UpdatedQuery) { if (GameplayTagQueryColumn->RowValues.IsValidIndex(Row)) { GameplayTagQueryColumn->RowValues[Row] = UpdatedQuery; } })
```

<a id="sym-124536"></a>

## UE::ChooserEditor::CreateGameplayTagQueryColumnWidget::__anon15a28c130102

Plugins/Chooser/Source/ChooserEditor/Private/GameplayTagQueryColumnEditor.cpp, строка 41 · function

```
UE::ChooserEditor::CreateGameplayTagQueryColumnWidget::__anon15a28c130102()
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — [Chooser]
42 Возвращает !Chooser->HasDebugTarget()
```

<a id="sym-124537"></a>

## UE::ChooserEditor::CreateGameplayTagQueryColumnWidget::__anon15a28c130202

Plugins/Chooser/Source/ChooserEditor/Private/GameplayTagQueryColumnEditor.cpp, строка 45 · function

```
UE::ChooserEditor::CreateGameplayTagQueryColumnWidget::__anon15a28c130202()
```

Лямбда AST · строки 45–52

```
44 Захват лямбды — [GameplayTagQueryColumn]
46 Объявляет — FText Text = FText::FromString(GameplayTagQueryColumn->TestValue.ToStringSimple(false));
47 Если (Text.IsEmpty())
49   Записывает в Text значение LOCTEXT("None", "None")
51 Возвращает Text
```

<a id="sym-124538"></a>

## UE::ChooserEditor::CreateGameplayTagQueryColumnWidget::__anon15a28c130302

Plugins/Chooser/Source/ChooserEditor/Private/GameplayTagQueryColumnEditor.cpp, строка 54 · function

```
UE::ChooserEditor::CreateGameplayTagQueryColumnWidget::__anon15a28c130302()
```

Лямбда AST · строки 54–58

```
53 Захват лямбды — [Chooser, GameplayTagQueryColumn]
55 Объявляет — TArray<SGameplayTagWidget::FEditableGameplayTagContainerDatum> EditableContainers;
56 Вызывает EditableContainers.Emplace(Chooser, &(GameplayTagQueryColumn->TestValue))
57 Возвращает TSharedRef<SWidget>(SNew(SGameplayTagWidget, EditableContainers))
```

<a id="sym-124539"></a>

## UE::ChooserEditor::CreateGameplayTagQueryColumnWidget::__anon15a28c130402

Plugins/Chooser/Source/ChooserEditor/Private/GameplayTagQueryColumnEditor.cpp, строка 67 · function

```
UE::ChooserEditor::CreateGameplayTagQueryColumnWidget::__anon15a28c130402()
```

Лямбда AST · строки 67–73

```
66 Захват лямбды — [GameplayTagQueryColumn, Row]
68 Если (GameplayTagQueryColumn->RowValues.IsValidIndex(Row))
70   Возвращает GameplayTagQueryColumn->RowValues[Row]
72 Возвращает FGameplayTagQuery::EmptyQuery
```

<a id="sym-124540"></a>

## UE::ChooserEditor::CreateGameplayTagQueryColumnWidget::__anon15a28c130502

Plugins/Chooser/Source/ChooserEditor/Private/GameplayTagQueryColumnEditor.cpp, строка 77 · function

```
UE::ChooserEditor::CreateGameplayTagQueryColumnWidget::__anon15a28c130502(const FGameplayTagQuery& UpdatedQuery)
```

Лямбда AST · строки 77–82

```
76 Захват лямбды — [GameplayTagQueryColumn, Row]
78 Если (GameplayTagQueryColumn->RowValues.IsValidIndex(Row))
80   Записывает в GameplayTagQueryColumn->RowValues[Row] значение UpdatedQuery
```

<a id="sym-124541"></a>

## UE::ChooserEditor::CreateOutputGameplayTagQueryColumnWidget

Plugins/Chooser/Source/ChooserEditor/Private/GameplayTagQueryColumnEditor.cpp, строка 85 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateOutputGameplayTagQueryColumnWidget(UChooserTable * Chooser,FChooserColumnBase * Column,int Row)
```

AST · строки 85–123

```
87 Объявляет — FOutputGameplayTagQueryColumn* OutputGameplayTagQueryColumn = static_cast<struct FOutputGameplayTagQueryColumn*>(Column);
89 Если (Row == ColumnWidget_SpecialIndex_Fallback)
91   Возвращает SNullWidget::NullWidget
93 Иначе
93   Если (Row == ColumnWidget_SpecialIndex_Header)
96     Объявляет — const FSlateBrush* ColumnIcon = FCoreStyle::Get().GetBrush("Icons.ArrowRight");
97     Объявляет — const FText ColumnTooltip = LOCTEXT("Output Gameplay Tag Query Tooltip", "Output Gameplay Tag Query: writes the value from cell in the result row to the bound variable");
98     Объявляет — const FText ColumnName = LOCTEXT("Output Gameplay Tag Query", "Output Gameplay Tag Query");
100     Объявляет — TSharedPtr<SWidget> DebugWidget = nullptr;
101     Возвращает MakeColumnHeaderWidget(Chooser, Column, ColumnName, ColumnTooltip, ColumnIcon, DebugWidget)
105 Возвращает SNew(SGameplayTagQueryEntryBox) .TagQuery_Lambda([OutputGameplayTagQueryColumn, Row]() { if (OutputGameplayTagQueryColumn->RowValues.IsValidIndex(Row)) { return OutputGameplayTagQueryColumn->RowValues[Row]; } return FGameplayTagQuery::EmptyQuery; }) .ReadOnly(false) .DescriptionMaxWidth(1000.f) .OnTagQueryChanged_Lambda([OutputGameplayTagQueryColumn, Row](const FGameplayTagQuery& UpdatedQuery) { if (OutputGameplayTagQueryColumn->RowValues.IsValidIndex(Row)) { OutputGameplayTagQueryColumn->RowValues[Row] = UpdatedQuery; } })
```

<a id="sym-124542"></a>

## UE::ChooserEditor::CreateOutputGameplayTagQueryColumnWidget::__anon15a28c130602

Plugins/Chooser/Source/ChooserEditor/Private/GameplayTagQueryColumnEditor.cpp, строка 107 · function

```
UE::ChooserEditor::CreateOutputGameplayTagQueryColumnWidget::__anon15a28c130602()
```

Лямбда AST · строки 107–113

```
106 Захват лямбды — [OutputGameplayTagQueryColumn, Row]
108 Если (OutputGameplayTagQueryColumn->RowValues.IsValidIndex(Row))
110   Возвращает OutputGameplayTagQueryColumn->RowValues[Row]
112 Возвращает FGameplayTagQuery::EmptyQuery
```

<a id="sym-124543"></a>

## UE::ChooserEditor::CreateOutputGameplayTagQueryColumnWidget::__anon15a28c130702

Plugins/Chooser/Source/ChooserEditor/Private/GameplayTagQueryColumnEditor.cpp, строка 117 · function

```
UE::ChooserEditor::CreateOutputGameplayTagQueryColumnWidget::__anon15a28c130702(const FGameplayTagQuery& UpdatedQuery)
```

Лямбда AST · строки 117–122

```
116 Захват лямбды — [OutputGameplayTagQueryColumn, Row]
118 Если (OutputGameplayTagQueryColumn->RowValues.IsValidIndex(Row))
120   Записывает в OutputGameplayTagQueryColumn->RowValues[Row] значение UpdatedQuery
```

<a id="sym-124544"></a>

## UE::ChooserEditor::CreateGameplayTagQueryPropertyWidget

Plugins/Chooser/Source/ChooserEditor/Private/GameplayTagQueryColumnEditor.cpp, строка 125 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateGameplayTagQueryPropertyWidget(bool bReadOnly,UObject * TransactionObject,void * Value,UClass * ResultBaseClass,FChooserWidgetValueChanged ValueChanged)
```

AST · строки 125–134

```
127 Объявляет — IHasContextClass* HasContextClass = Cast<IHasContextClass>(TransactionObject);
129 Объявляет — FGameplayTagQueryContextProperty* ContextProperty = reinterpret_cast<FGameplayTagQueryContextProperty*>(Value);
131 Возвращает SNew(SPropertyAccessChainWidget).ContextClassOwner(HasContextClass).BindingColor("StructPinTypeColor").TypeFilter("FGameplayTagQuery") .PropertyBindingValue(&ContextProperty->Binding) .OnValueChanged(ValueChanged)
```

<a id="sym-124545"></a>

## UE::ChooserEditor::CreateGameplayTagQueryPropertyMenus

Plugins/Chooser/Source/ChooserEditor/Private/GameplayTagQueryColumnEditor.cpp, строка 136 · function

```
void UE::ChooserEditor::CreateGameplayTagQueryPropertyMenus(UObject * TransactionObject,const IHasContextClass * ContextClassOwner,FInstancedStruct * Parameter,FMenuBuilder & MenuBuilder,TFunction<void ()> BindingChanged)
```

AST · строки 136–139

```
138 Вызывает CreatePropertyAccessMenus<FGameplayTagQueryContextProperty>("FGameplayTagQuery", TransactionObject, ContextClassOwner, Parameter, MenuBuilder, BindingChanged)
```

<a id="sym-124546"></a>

## UE::ChooserEditor::RegisterGameplayTagQueryWidgets

Plugins/Chooser/Source/ChooserEditor/Private/GameplayTagQueryColumnEditor.cpp, строка 141 · function

```
void UE::ChooserEditor::RegisterGameplayTagQueryWidgets()
```

AST · строки 141–149

```
143 Вызывает FObjectChooserWidgetFactories::RegisterParameterMenuCreator(FChooserParameterGameplayTagQueryBase::StaticStruct(), CreateGameplayTagQueryPropertyMenus)
145 Вызывает FObjectChooserWidgetFactories::RegisterWidgetCreator(FGameplayTagQueryContextProperty::StaticStruct(), CreateGameplayTagQueryPropertyWidget)
146 Вызывает FObjectChooserWidgetFactories::RegisterColumnWidgetCreator(FGameplayTagQueryColumn::StaticStruct(), CreateGameplayTagQueryColumnWidget)
147 Вызывает FObjectChooserWidgetFactories::RegisterColumnWidgetCreator(FOutputGameplayTagQueryColumn::StaticStruct(), CreateOutputGameplayTagQueryColumnWidget)
```

<a id="sym-124547"></a>

## UE::ChooserEditor::RegisterGameplayTagQueryWidgets

Plugins/Chooser/Source/ChooserEditor/Private/GameplayTagQueryColumnEditor.h, строка 7 · prototype

```
void UE::ChooserEditor::RegisterGameplayTagQueryWidgets()
```

[Разбор связанной реализации](symbols-0125.md#sym-124546)

<a id="sym-124548"></a>

## UE::ChooserEditor::SMultiEnumCell::DECLARE_DELEGATE_OneParam

Plugins/Chooser/Source/ChooserEditor/Private/MultiEnumColumnEditor.cpp, строка 28 · prototype

```
UE::ChooserEditor::SMultiEnumCell::DECLARE_DELEGATE_OneParam(FOnValueSet,int)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueSet,int). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-124549"></a>

## UE::ChooserEditor::SMultiEnumCell::SLATE_BEGIN_ARGS

Plugins/Chooser/Source/ChooserEditor/Private/MultiEnumColumnEditor.cpp, строка 30 · function

```
UE::ChooserEditor::SMultiEnumCell::SLATE_BEGIN_ARGS(SMultiEnumCell)
```

AST · строки 30–31

```
31 Пустое тело функции.
```

<a id="sym-124550"></a>

## UE::ChooserEditor::SMultiEnumCell::SLATE_ARGUMENT

Plugins/Chooser/Source/ChooserEditor/Private/MultiEnumColumnEditor.cpp, строка 33 · prototype

```
UE::ChooserEditor::SMultiEnumCell::SLATE_ARGUMENT(UObject *,TransactionObject)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-124551"></a>

## UE::ChooserEditor::SMultiEnumCell::SLATE_EVENT

Plugins/Chooser/Source/ChooserEditor/Private/MultiEnumColumnEditor.cpp, строка 36 · function

```
UE::ChooserEditor::SMultiEnumCell::SLATE_EVENT(FOnValueSet,OnValueSet)
```

Границы Ctags · строки 36–64

```
42 Если (const ColumnType* MultiEnumColumnPointer = MultiEnumColumn)
44   Если (MultiEnumColumnPointer->InputValue.IsValid())
46     Если (const UEnum* Enum = MultiEnumColumnPointer->InputValue.template Get<FChooserParameterEnumBase>().GetEnum())
48       Возвращает SNew(SEnumComboBox, Enum) .bForceBitFlags(true) .OverrideNoFlagsSetText(LOCTEXT("(Any)", "(Any)")) .IsEnabled_Lambda([this](){ return IsEnabled(); } ) .CurrentValue(EnumValue) .OnEnumSelectionChanged_Lambda([this](int32 InEnumValue, ESelectInfo::Type) { const FScopedTransaction Transaction(LOCTEXT("Edit RHS", "Edit Enum Value")); TransactionObject->Modify(true); OnValueSet.ExecuteIfBound(InEnumValue); })
63 Возвращает SNullWidget::NullWidget
```

<a id="sym-124552"></a>

## UE::ChooserEditor::SMultiEnumCell::SLATE_EVENT::__anonae1933f10102

Plugins/Chooser/Source/ChooserEditor/Private/MultiEnumColumnEditor.cpp, строка 51 · function

```
UE::ChooserEditor::SMultiEnumCell::SLATE_EVENT::__anonae1933f10102()
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — [this]
51 Возвращает IsEnabled()
```

<a id="sym-124553"></a>

## UE::ChooserEditor::SMultiEnumCell::SLATE_EVENT::__anonae1933f10202

Plugins/Chooser/Source/ChooserEditor/Private/MultiEnumColumnEditor.cpp, строка 54 · function

```
UE::ChooserEditor::SMultiEnumCell::SLATE_EVENT::__anonae1933f10202(int32 InEnumValue, ESelectInfo::Type)
```

Лямбда AST · строки 54–58

```
53 Захват лямбды — [this]
55 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Edit RHS", "Edit Enum Value"));
56 Вызывает TransactionObject->Modify(true)
57 Вызывает OnValueSet.ExecuteIfBound(InEnumValue)
```

<a id="sym-124554"></a>

## UE::ChooserEditor::SMultiEnumCell::UpdateEnumComboBox

Plugins/Chooser/Source/ChooserEditor/Private/MultiEnumColumnEditor.cpp, строка 66 · function

```
void UE::ChooserEditor::SMultiEnumCell::UpdateEnumComboBox()
```

AST · строки 66–69

```
68 Операция — ChildSlot[ CreateEnumComboBox() ]
```

<a id="sym-124555"></a>

## UE::ChooserEditor::SMultiEnumCell::Tick

Plugins/Chooser/Source/ChooserEditor/Private/MultiEnumColumnEditor.cpp, строка 71 · function

```
void UE::ChooserEditor::SMultiEnumCell::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 71–83

```
73 Объявляет — const UEnum* CurrentEnumSource = nullptr;
74 Если (MultiEnumColumn->InputValue.IsValid())
76   Записывает в CurrentEnumSource значение MultiEnumColumn->InputValue.template Get<FChooserParameterEnumBase>().GetEnum()
78 Если (EnumSource != CurrentEnumSource)
80   Вызывает EnumComboBorder->SetContent(CreateEnumComboBox())
81   Записывает в EnumSource значение CurrentEnumSource
```

<a id="sym-124556"></a>

## UE::ChooserEditor::SMultiEnumCell::Construct

Plugins/Chooser/Source/ChooserEditor/Private/MultiEnumColumnEditor.cpp, строка 86 · function

```
void UE::ChooserEditor::SMultiEnumCell::Construct(const FArguments & InArgs)
```

AST · строки 86–116

```
88 Вызывает SetEnabled(InArgs._IsEnabled)
90 Вызывает SetCanTick(true)
91 Записывает в MultiEnumColumn значение InArgs._MultiEnumColumn
92 Записывает в TransactionObject значение InArgs._TransactionObject
93 Записывает в EnumValue значение InArgs._EnumValue
94 Записывает в OnValueSet значение InArgs._OnValueSet
96 Если (MultiEnumColumn)
98   Если (MultiEnumColumn->InputValue.IsValid())
100     Записывает в EnumSource значение MultiEnumColumn->InputValue.template Get<FChooserParameterEnumBase>().GetEnum()
104 Вызывает UpdateEnumComboBox()
106 Объявляет — int Row = RowIndex.Get();
108 Операция — ChildSlot [ SAssignNew(EnumComboBorder, SBorder).Padding(0).BorderBackgroundColor(FLinearColor(0,0,0,0)) [ CreateEnumComboBox() ] ]
```

<a id="sym-124557"></a>

## UE::ChooserEditor::SMultiEnumCell::~SMultiEnumCell

Plugins/Chooser/Source/ChooserEditor/Private/MultiEnumColumnEditor.cpp, строка 118 · function

```
UE::ChooserEditor::SMultiEnumCell::~SMultiEnumCell()
```

AST · строки 118–120

```
119 Пустое тело функции.
```

<a id="sym-124558"></a>

## UE::ChooserEditor::CreateMultiEnumColumnWidget

Plugins/Chooser/Source/ChooserEditor/Private/MultiEnumColumnEditor.cpp, строка 134 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateMultiEnumColumnWidget(UChooserTable * Chooser,FChooserColumnBase * Column,int Row)
```

AST · строки 134–182

```
136 Объявляет — FMultiEnumColumn* MultiEnumColumn = static_cast<FMultiEnumColumn*>(Column);
138 Если (Row == ColumnWidget_SpecialIndex_Fallback)
140   Возвращает SNullWidget::NullWidget
142 Если (Row == ColumnWidget_SpecialIndex_Header)
144   Объявляет — const FSlateBrush* ColumnIcon = FCoreStyle::Get().GetBrush("Icons.Filter");
145   Объявляет — const FText ColumnTooltip = LOCTEXT("Multi Enum Tooltip", "Enum Any: cells will pass if the input value is any of the enum values checked in the cell");
146   Объявляет — const FText ColumnName = LOCTEXT("Enum Or","Enum (Or)");
149   Объявляет — TSharedPtr<SWidget> DebugWidget = nullptr;
150   Если (Chooser->GetEnableDebugTesting())
152     Записывает в DebugWidget значение SNew(SEnumCell) .Enum_Lambda([MultiEnumColumn] () { return MultiEnumColumn->GetEnum(); }) .OnValueSet_Lambda([MultiEnumColumn](int Value) { MultiEnumColumn->TestValue = Value; }) .EnumValue_Lambda([MultiEnumColumn]() { return MultiEnumColumn->TestValue; }) .IsEnabled_Lambda([Chooser] { return !Chooser->HasDebugTarget(); })
165   Возвращает MakeColumnHeaderWidget(Chooser, Column, ColumnName, ColumnTooltip, ColumnIcon, DebugWidget)
170 Возвращает SNew(SMultiEnumCell<FMultiEnumColumn>).TransactionObject(Chooser).MultiEnumColumn(MultiEnumColumn) .OnValueSet_Lambda([MultiEnumColumn, Row](int Value) { if (MultiEnumColumn->RowValues.IsValidIndex(Row)) { MultiEnumColumn->RowValues[Row].Value = static_cast<uint32>(Value); } }) .EnumValue_Lambda([MultiEnumColumn, Row]() { return MultiEnumColumn->RowValues.IsValidIndex(Row) ? static_cast<int32>(MultiEnumColumn->RowValues[Row].Value) : 0; })
```

<a id="sym-124559"></a>

## UE::ChooserEditor::CreateMultiEnumColumnWidget::__anonae1933f10302

Plugins/Chooser/Source/ChooserEditor/Private/MultiEnumColumnEditor.cpp, строка 153 · function

```
UE::ChooserEditor::CreateMultiEnumColumnWidget::__anonae1933f10302()
```

Лямбда AST · строки 153–153

```
153 Захват лямбды — [MultiEnumColumn]
153 Возвращает MultiEnumColumn->GetEnum()
```

<a id="sym-124560"></a>

## UE::ChooserEditor::CreateMultiEnumColumnWidget::__anonae1933f10402

Plugins/Chooser/Source/ChooserEditor/Private/MultiEnumColumnEditor.cpp, строка 154 · function

```
UE::ChooserEditor::CreateMultiEnumColumnWidget::__anonae1933f10402(int Value)
```

Лямбда AST · строки 154–154

```
154 Захват лямбды — [MultiEnumColumn]
154 Записывает в MultiEnumColumn->TestValue значение Value
```

<a id="sym-124561"></a>

## UE::ChooserEditor::CreateMultiEnumColumnWidget::__anonae1933f10502

Plugins/Chooser/Source/ChooserEditor/Private/MultiEnumColumnEditor.cpp, строка 155 · function

```
UE::ChooserEditor::CreateMultiEnumColumnWidget::__anonae1933f10502()
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — [MultiEnumColumn]
155 Возвращает MultiEnumColumn->TestValue
```

<a id="sym-124562"></a>

## UE::ChooserEditor::CreateMultiEnumColumnWidget::__anonae1933f10602

Plugins/Chooser/Source/ChooserEditor/Private/MultiEnumColumnEditor.cpp, строка 156 · function

```
UE::ChooserEditor::CreateMultiEnumColumnWidget::__anonae1933f10602
```

Лямбда AST · строки 156–156

```
156 Захват лямбды — [Chooser]
156 Возвращает !Chooser->HasDebugTarget()
```

<a id="sym-124563"></a>

## UE::ChooserEditor::CreateMultiEnumColumnWidget::__anonae1933f10702

Plugins/Chooser/Source/ChooserEditor/Private/MultiEnumColumnEditor.cpp, строка 172 · function

```
UE::ChooserEditor::CreateMultiEnumColumnWidget::__anonae1933f10702(int Value)
```

Лямбда AST · строки 172–177

```
171 Захват лямбды — [MultiEnumColumn, Row]
173 Если (MultiEnumColumn->RowValues.IsValidIndex(Row))
175   Записывает в MultiEnumColumn->RowValues[Row].Value значение static_cast<uint32>(Value)
```

<a id="sym-124564"></a>

## UE::ChooserEditor::CreateMultiEnumColumnWidget::__anonae1933f10802

Plugins/Chooser/Source/ChooserEditor/Private/MultiEnumColumnEditor.cpp, строка 179 · function

```
UE::ChooserEditor::CreateMultiEnumColumnWidget::__anonae1933f10802()
```

Лямбда AST · строки 179–181

```
178 Захват лямбды — [MultiEnumColumn, Row]
180 Возвращает MultiEnumColumn->RowValues.IsValidIndex(Row) ? static_cast<int32>(MultiEnumColumn->RowValues[Row].Value) : 0
```

<a id="sym-124565"></a>

## UE::ChooserEditor::RegisterMultiEnumWidgets

Plugins/Chooser/Source/ChooserEditor/Private/MultiEnumColumnEditor.cpp, строка 184 · function

```
void UE::ChooserEditor::RegisterMultiEnumWidgets()
```

AST · строки 184–187

```
186 Вызывает FObjectChooserWidgetFactories::RegisterColumnWidgetCreator(FMultiEnumColumn::StaticStruct(), CreateMultiEnumColumnWidget)
```

<a id="sym-124566"></a>

## UE::ChooserEditor::RegisterMultiEnumWidgets

Plugins/Chooser/Source/ChooserEditor/Private/MultiEnumColumnEditor.h, строка 9 · prototype

```
void UE::ChooserEditor::RegisterMultiEnumWidgets()
```

[Разбор связанной реализации](symbols-0125.md#sym-124565)

<a id="sym-124567"></a>

## UE::ChooserEditor::CreateNameColumnWidget

Plugins/Chooser/Source/ChooserEditor/Private/NameColumnEditor.cpp, строка 23 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateNameColumnWidget(UChooserTable * Chooser,FChooserColumnBase * Column,int32 Row)
```

AST · строки 23–118

```
25 Объявляет — FChooserNameColumn* NameColumn = static_cast<FChooserNameColumn*>(Column);
27 Если (Row == ColumnWidget_SpecialIndex_Fallback)
29   Возвращает SNullWidget::NullWidget
31 Иначе
31   Если (Row == ColumnWidget_SpecialIndex_Header)
33     Объявляет — const FSlateBrush* ColumnIcon = FCoreStyle::Get().GetBrush("Icons.Filter");
34     Объявляет — const FText ColumnTooltip = LOCTEXT("Name Tooltip", "Name: cells pass if the Name in the cell matches the input Name, using the compare type");
35     Объявляет — const FText ColumnName = LOCTEXT("Name","Name");
37     Объявляет — TSharedPtr<SWidget> DebugWidget = nullptr;
38     Если (Chooser->GetEnableDebugTesting())
40       Записывает в DebugWidget значение SNew(SEditableTextBox).IsEnabled_Lambda([Chooser](){ return !Chooser->HasDebugTarget(); }) .Text_Lambda([NameColumn]() { return FText::FromName(NameColumn->TestValue); }) .OnTextCommitted_Lambda([Chooser, NameColumn](const FText& NewValue, ETextCommit::Type CommitType) { NameColumn->TestValue = FName(NewValue.ToString()); })
47     Возвращает MakeColumnHeaderWidget(Chooser, Column, ColumnName, ColumnTooltip, ColumnIcon, DebugWidget)
52 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(55) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton") .TextStyle(FAppStyle::Get(), "RichTextBlock.Bold") .HAlign(HAlign_Center) .Text_Lambda([NameColumn, Row]() { if (NameColumn->RowValues.IsValidIndex(Row)) { switch (NameColumn->RowValues[Row].Comparison) { case ENameColumnCellValueComparison::MatchEqual: return LOCTEXT("CompEqual", "="); case ENameColumnCellValueComparison::MatchNotEqual: return LOCTEXT("CompNotEqual", "Not"); case ENameColumnCellValueComparison::MatchAny: return LOCTEXT("CompAny", "Any"); } } return FText::GetEmpty(); }) .OnClicked_Lambda([Chooser, NameColumn, Row]() { if (NameColumn->RowValues.IsValidIndex(Row)) { const FScopedTransaction Transaction(LOCTEXT("Edit Comparison", "Edit Comparison Operation")); Chooser->Modify(true); // cycle through comparison options ENameColumnCellValueComparison& Comparison = NameColumn->RowValues[Row].Comparison; const int32 NextComparison = (static_cast<int32>(Comparison) + 1) % static_cast<int32>(ENameColumnCellValueComparison::Modulus); Comparison = static_cast<ENameColumnCellValueComparison>(NextComparison); } return FReply::Handled(); }) ] ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SEditableTextBox) .Visibility_Lambda([NameColumn, Row]() { return (NameColumn->RowValues.IsValidIndex(Row) && NameColumn->RowValues[Row].Comparison == ENameColumnCellValueComparison::MatchAny) ? EVisibility::Collapsed : EVisibility::Visible; }) .Text_Lambda([NameColumn, Row]() { return NameColumn->RowValues.IsValidIndex(Row) ? FText::FromName(NameColumn->RowValues[Row].Value) : FText(); }) .OnTextCommitted_Lambda([Chooser, NameColumn, Row](const FText& NewValue, ETextCommit::Type CommitType) { const FScopedTransaction Transaction(LOCTEXT("Edit Name", "Edit Name")); Chooser->Modify(true); if (NameColumn->RowValues.IsValidIndex(Row)) { NameColumn->RowValues[Row].Value = FName(NewValue.ToString()); } }) ]
```

<a id="sym-124568"></a>

## UE::ChooserEditor::CreateNameColumnWidget::__anon7ac70ab20102

Plugins/Chooser/Source/ChooserEditor/Private/NameColumnEditor.cpp, строка 40 · function

```
UE::ChooserEditor::CreateNameColumnWidget::__anon7ac70ab20102()
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — [Chooser]
40 Возвращает !Chooser->HasDebugTarget()
```

<a id="sym-124569"></a>

## UE::ChooserEditor::CreateNameColumnWidget::__anon7ac70ab20202

Plugins/Chooser/Source/ChooserEditor/Private/NameColumnEditor.cpp, строка 41 · function

```
UE::ChooserEditor::CreateNameColumnWidget::__anon7ac70ab20202()
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — [NameColumn]
41 Возвращает FText::FromName(NameColumn->TestValue)
```

<a id="sym-124570"></a>

## UE::ChooserEditor::CreateNameColumnWidget::__anon7ac70ab20302

Plugins/Chooser/Source/ChooserEditor/Private/NameColumnEditor.cpp, строка 43 · function

```
UE::ChooserEditor::CreateNameColumnWidget::__anon7ac70ab20302(const FText& NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — [Chooser, NameColumn]
44 Записывает в NameColumn->TestValue значение FName(NewValue.ToString())
```

<a id="sym-124571"></a>

## UE::ChooserEditor::CreateNameColumnWidget::__anon7ac70ab20402

Plugins/Chooser/Source/ChooserEditor/Private/NameColumnEditor.cpp, строка 63 · function

```
UE::ChooserEditor::CreateNameColumnWidget::__anon7ac70ab20402()
```

Лямбда AST · строки 63–79

```
63 Захват лямбды — [NameColumn, Row]
64 Если (NameColumn->RowValues.IsValidIndex(Row))
66   Выбор ветви — switch (NameColumn->RowValues[Row].Comparison)
68     Ветка ENameColumnCellValueComparison::MatchEqual
69       Возвращает LOCTEXT("CompEqual", "=")
71     Ветка ENameColumnCellValueComparison::MatchNotEqual
72       Возвращает LOCTEXT("CompNotEqual", "Not")
74     Ветка ENameColumnCellValueComparison::MatchAny
75       Возвращает LOCTEXT("CompAny", "Any")
78 Возвращает FText::GetEmpty()
```

<a id="sym-124572"></a>

## UE::ChooserEditor::CreateNameColumnWidget::__anon7ac70ab20502

Plugins/Chooser/Source/ChooserEditor/Private/NameColumnEditor.cpp, строка 80 · function

```
UE::ChooserEditor::CreateNameColumnWidget::__anon7ac70ab20502()
```

Лямбда AST · строки 80–91

```
80 Захват лямбды — [Chooser, NameColumn, Row]
81 Если (NameColumn->RowValues.IsValidIndex(Row))
83   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Edit Comparison", "Edit Comparison Operation"));
84   Вызывает Chooser->Modify(true)
86   Объявляет — ENameColumnCellValueComparison& Comparison = NameColumn->RowValues[Row].Comparison;
87   Объявляет — const int32 NextComparison = (static_cast<int32>(Comparison) + 1) % static_cast<int32>(ENameColumnCellValueComparison::Modulus);
88   Записывает в Comparison значение static_cast<ENameColumnCellValueComparison>(NextComparison)
90 Возвращает FReply::Handled()
```

<a id="sym-124573"></a>

## UE::ChooserEditor::CreateNameColumnWidget::__anon7ac70ab20602

Plugins/Chooser/Source/ChooserEditor/Private/NameColumnEditor.cpp, строка 99 · function

```
UE::ChooserEditor::CreateNameColumnWidget::__anon7ac70ab20602()
```

Лямбда AST · строки 99–103

```
98 Захват лямбды — [NameColumn, Row]
100 Возвращает (NameColumn->RowValues.IsValidIndex(Row) && NameColumn->RowValues[Row].Comparison == ENameColumnCellValueComparison::MatchAny) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-124574"></a>

## UE::ChooserEditor::CreateNameColumnWidget::__anon7ac70ab20702

Plugins/Chooser/Source/ChooserEditor/Private/NameColumnEditor.cpp, строка 105 · function

```
UE::ChooserEditor::CreateNameColumnWidget::__anon7ac70ab20702()
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — [NameColumn, Row]
106 Возвращает NameColumn->RowValues.IsValidIndex(Row) ? FText::FromName(NameColumn->RowValues[Row].Value) : FText()
```

<a id="sym-124575"></a>

## UE::ChooserEditor::CreateNameColumnWidget::__anon7ac70ab20802

Plugins/Chooser/Source/ChooserEditor/Private/NameColumnEditor.cpp, строка 109 · function

```
UE::ChooserEditor::CreateNameColumnWidget::__anon7ac70ab20802(const FText& NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 109–116

```
108 Захват лямбды — [Chooser, NameColumn, Row]
110 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Edit Name", "Edit Name"));
111 Вызывает Chooser->Modify(true)
112 Если (NameColumn->RowValues.IsValidIndex(Row))
114   Записывает в NameColumn->RowValues[Row].Value значение FName(NewValue.ToString())
```

<a id="sym-124576"></a>

## UE::ChooserEditor::CreateNamePropertyMenus

Plugins/Chooser/Source/ChooserEditor/Private/NameColumnEditor.cpp, строка 120 · function

```
void UE::ChooserEditor::CreateNamePropertyMenus(UObject * TransactionObject,const IHasContextClass * ContextClassOwner,FInstancedStruct * Parameter,FMenuBuilder & MenuBuilder,TFunction<void ()> BindingChanged)
```

AST · строки 120–123

```
122 Вызывает CreatePropertyAccessMenus<FNameContextProperty>("FName", TransactionObject, ContextClassOwner, Parameter, MenuBuilder, BindingChanged)
```

<a id="sym-124577"></a>

## UE::ChooserEditor::RegisterNameWidgets

Plugins/Chooser/Source/ChooserEditor/Private/NameColumnEditor.cpp, строка 125 · function

```
void UE::ChooserEditor::RegisterNameWidgets()
```

AST · строки 125–129

```
127 Вызывает FObjectChooserWidgetFactories::RegisterParameterMenuCreator(FChooserParameterNameBase::StaticStruct(), CreateNamePropertyMenus)
128 Вызывает FObjectChooserWidgetFactories::RegisterColumnWidgetCreator(FChooserNameColumn::StaticStruct(), CreateNameColumnWidget)
```

<a id="sym-124578"></a>

## UE::ChooserEditor::RegisterNameWidgets

Plugins/Chooser/Source/ChooserEditor/Private/NameColumnEditor.h, строка 9 · prototype

```
void UE::ChooserEditor::RegisterNameWidgets()
```

[Разбор связанной реализации](symbols-0125.md#sym-124577)

<a id="sym-124579"></a>

## UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterWidgetCreator

Plugins/Chooser/Source/ChooserEditor/Private/ObjectChooserWidgetFactories.cpp, строка 22 · function

```
void UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterWidgetCreator(const UStruct * Type,FNewChooserWidgetCreator Creator)
```

Передаёт управление NewChooserWidgetCreators.Add с аргументами Type, Creator. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает NewChooserWidgetCreators.Add(Type, Creator)
```

<a id="sym-124580"></a>

## UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterWidgetCreator

Plugins/Chooser/Source/ChooserEditor/Private/ObjectChooserWidgetFactories.cpp, строка 27 · function

```
void UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterWidgetCreator(const UStruct * Type,FChooserWidgetCreator Creator)
```

Передаёт управление ChooserWidgetCreators.Add с аргументами Type, Creator. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает ChooserWidgetCreators.Add(Type, Creator)
```

<a id="sym-124581"></a>

## UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterColumnWidgetCreator

Plugins/Chooser/Source/ChooserEditor/Private/ObjectChooserWidgetFactories.cpp, строка 32 · function

```
void UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterColumnWidgetCreator(const UStruct * ColumnType,FColumnWidgetCreator Creator)
```

Передаёт управление ColumnWidgetCreators.Add с аргументами ColumnType, Creator. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает ColumnWidgetCreators.Add(ColumnType, Creator)
```

<a id="sym-124582"></a>

## UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterParameterMenuCreator

Plugins/Chooser/Source/ChooserEditor/Private/ObjectChooserWidgetFactories.cpp, строка 37 · function

```
void UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterParameterMenuCreator(const UStruct * ParameterBaseType,FParameterMenuCreator Creator)
```

Передаёт управление ParameterMenuCreators.Add с аргументами ParameterBaseType, Creator. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает ParameterMenuCreators.Add(ParameterBaseType, Creator)
```

<a id="sym-124583"></a>

## UE::ChooserEditor::FObjectChooserWidgetFactories::CreateParametersMenu

Plugins/Chooser/Source/ChooserEditor/Private/ObjectChooserWidgetFactories.cpp, строка 42 · function

```
void UE::ChooserEditor::FObjectChooserWidgetFactories::CreateParametersMenu(const UStruct * ParameterBaseType,UObject * TransactionObject,const IHasContextClass * ContextOwner,FInstancedStruct * Parameter,FMenuBuilder & MenuBuilder,TFunction<void ()> BindingChanged)
```

AST · строки 42–48

```
44 Цикл — for (FParameterMenuCreatorMap::TConstKeyIterator It = ParameterMenuCreators.CreateConstKeyIterator(ParameterBaseType); It; ++It)
46   Вызывает It->Value(TransactionObject, ContextOwner, Parameter, MenuBuilder, BindingChanged)
```

<a id="sym-124584"></a>

## UE::ChooserEditor::FObjectChooserWidgetFactories::CreateColumnWidget

Plugins/Chooser/Source/ChooserEditor/Private/ObjectChooserWidgetFactories.cpp, строка 50 · function

```
TSharedPtr<SWidget> UE::ChooserEditor::FObjectChooserWidgetFactories::CreateColumnWidget(FChooserColumnBase * Column,const UStruct * ColumnType,UChooserTable * Chooser,int RowIndex)
```

AST · строки 50–65

```
52 Если (Column)
54   Цикл с условием — while (ColumnType)
56     Если (FColumnWidgetCreator* Creator = FObjectChooserWidgetFactories::ColumnWidgetCreators.Find(ColumnType))
58       Возвращает (*Creator)(Chooser, Column, RowIndex)
60     Записывает в ColumnType значение ColumnType->GetSuperStruct()
64 Возвращает nullptr
```

<a id="sym-124585"></a>

## UE::ChooserEditor::FObjectChooserWidgetFactories::CreateWidget

Plugins/Chooser/Source/ChooserEditor/Private/ObjectChooserWidgetFactories.cpp, строка 68 · function

```
TSharedPtr<SWidget> UE::ChooserEditor::FObjectChooserWidgetFactories::CreateWidget(bool bReadOnly,UObject * TransactionObject,void * Value,const UStruct * ValueType,UClass * ResultBaseClass,FChooserWidgetValueChanged ValueChanged,IChooserTableWidgetInterface * ChooserWidgetInterface)
```

AST · строки 68–88

```
70 Если (Value)
72   Цикл с условием — while (ValueType)
75     Если (FNewChooserWidgetCreator* NewCreator = NewChooserWidgetCreators.Find(ValueType))
77       Возвращает (*NewCreator)(bReadOnly, TransactionObject, Value, ResultBaseClass, ValueChanged, ChooserWidgetInterface)
79     Иначе
79       Если (FChooserWidgetCreator* Creator = ChooserWidgetCreators.Find(ValueType))
81         Возвращает (*Creator)(bReadOnly, TransactionObject, Value, ResultBaseClass, ValueChanged)
83     Записывает в ValueType значение ValueType->GetSuperStruct()
87 Возвращает nullptr
```

<a id="sym-124586"></a>

## UE::ChooserEditor::SObjectChooserWidget::SLATE_BEGIN_ARGS

Plugins/Chooser/Source/ChooserEditor/Private/ObjectChooserWidgetFactories.cpp, строка 94 · function

```
UE::ChooserEditor::SObjectChooserWidget::SLATE_BEGIN_ARGS(SObjectChooserWidget)
```

AST · строки 94–101

```
96 Записывает в _TransactionObject значение nullptr
97 Записывает в _Data значение nullptr
98 Записывает в _NullValueDisplayText значение LOCTEXT("SelectDataType", "Select Data Type...")
99 Записывает в _bReadOnly значение false
```

<a id="sym-124587"></a>

## UE::ChooserEditor::SObjectChooserWidget::SLATE_ARGUMENT

Plugins/Chooser/Source/ChooserEditor/Private/ObjectChooserWidgetFactories.cpp, строка 103 · prototype

```
UE::ChooserEditor::SObjectChooserWidget::SLATE_ARGUMENT(UObject *,TransactionObject)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-124588"></a>

## UE::ChooserEditor::SObjectChooserWidget::SLATE_ARGUMENT

Plugins/Chooser/Source/ChooserEditor/Private/ObjectChooserWidgetFactories.cpp, строка 110 · prototype

```
UE::ChooserEditor::SObjectChooserWidget::SLATE_ARGUMENT(IChooserTableWidgetInterface *,ChooserWidgetInterface)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-124589"></a>

## UE::ChooserEditor::SObjectChooserWidget::SLATE_END_ARGS

Plugins/Chooser/Source/ChooserEditor/Private/ObjectChooserWidgetFactories.cpp, строка 112 · function

```
UE::ChooserEditor::SObjectChooserWidget::SLATE_END_ARGS()
```

Границы Ctags · строки 112–176

```
116 Записывает в TransactionObject значение InArgs._TransactionObject
117 Записывает в Data значение InArgs._Data
118 Записывает в DataBaseType значение InArgs._DataBaseType
119 Записывает в ResultBaseClass значение InArgs._ResultBaseClass
120 Записывает в bReadOnly значение InArgs._bReadOnly
121 Записывает в ValueChanged значение InArgs._ValueChanged
122 Записывает в ChooserWidgetInterface значение InArgs._ChooserWidgetInterface
124 Если (!InArgs._NullValueDisplayText.IsEmpty())
126   Записывает в NullValueDisplayText значение InArgs._NullValueDisplayText
129 Записывает в Border значение SNew(SBorder)
130 Вызывает UpdateValueWidget()
132 Объявляет — TSharedPtr<SWidget> Widget = Border;
135 Если (!bReadOnly)
138   Объявляет — TSharedPtr<SComboButton> Button = SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton");
141   Вызывает Button->SetOnGetMenuContent(FOnGetContent::CreateLambda([this, Button]() { FStructViewerInitializationOptions Options; Options.StructFilter = MakeShared<FStructFilter>(DataBaseType); Options.NameTypeToDisplay = EStructViewerNameTypeToDisplay::DisplayName; Options.bShowNoneOption = true; TSharedRef<SWidget> StructViewerWidget = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer").CreateStructViewer(Options, FOnStructPicked::CreateLambda( [this, Button](const UScriptStruct* ChosenStruct) { Button->SetIsOpen(false); const FScopedTransaction Transaction(LOCTEXT("Change Object Type", "Change Object Type")); TransactionObject->Modify(true); Data->InitializeAs(ChosenStruct); UpdateValueWidget(); })); return StructViewerWidget; }))
160   Записывает в Widget значение SNew(SHorizontalBox) +SHorizontalBox::Slot().FillWidth(100) [ Border.ToSharedRef() ] +SHorizontalBox::Slot().AutoWidth() [ Button.ToSharedRef() ]
171 Операция — ChildSlot [ Widget.ToSharedRef() ]
```

<a id="sym-124590"></a>

## UE::ChooserEditor::SObjectChooserWidget::SLATE_END_ARGS::__anon85c9032a0102

Plugins/Chooser/Source/ChooserEditor/Private/ObjectChooserWidgetFactories.cpp, строка 142 · function

```
UE::ChooserEditor::SObjectChooserWidget::SLATE_END_ARGS::__anon85c9032a0102()
```

Лямбда AST · строки 142–158

```
141 Захват лямбды — [this, Button]
143 Объявляет — FStructViewerInitializationOptions Options;
144 Записывает в Options.StructFilter значение MakeShared<FStructFilter>(DataBaseType)
145 Записывает в Options.NameTypeToDisplay значение EStructViewerNameTypeToDisplay::DisplayName
146 Записывает в Options.bShowNoneOption значение true
148 Объявляет — TSharedRef<SWidget> StructViewerWidget = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer").CreateStructViewer(Options, FOnStructPicked::CreateLambda( [this, Button](const UScriptStruct* ChosenStruct) { Button->SetIsOpen(false); const FScopedTransaction Transaction(LOCTEXT("Change Object Type", "Change Object Type")); TransactionObject->Modify(true); Data->InitializeAs(ChosenStruct); UpdateValueWidget(); }));
157 Возвращает StructViewerWidget
```

<a id="sym-124591"></a>

## UE::ChooserEditor::SObjectChooserWidget::SLATE_END_ARGS::__anon85c9032a0102::__anon85c9032a0202

Plugins/Chooser/Source/ChooserEditor/Private/ObjectChooserWidgetFactories.cpp, строка 150 · function

```
UE::ChooserEditor::SObjectChooserWidget::SLATE_END_ARGS::__anon85c9032a0102::__anon85c9032a0202(const UScriptStruct* ChosenStruct)
```

Лямбда AST · строки 150–156

```
149 Захват лямбды — [this, Button]
151 Вызывает Button->SetIsOpen(false)
152 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Change Object Type", "Change Object Type"));
153 Вызывает TransactionObject->Modify(true)
154 Вызывает Data->InitializeAs(ChosenStruct)
155 Вызывает UpdateValueWidget()
```

<a id="sym-124592"></a>

## UE::ChooserEditor::SObjectChooserWidget::~SObjectChooserWidget

Plugins/Chooser/Source/ChooserEditor/Private/ObjectChooserWidgetFactories.cpp, строка 178 · function

```
UE::ChooserEditor::SObjectChooserWidget::~SObjectChooserWidget()
```

AST · строки 178–180

```
179 Пустое тело функции.
```

<a id="sym-124593"></a>

## UE::ChooserEditor::SObjectChooserWidget::UpdateValueWidget

Plugins/Chooser/Source/ChooserEditor/Private/ObjectChooserWidgetFactories.cpp, строка 184 · function

```
void UE::ChooserEditor::SObjectChooserWidget::UpdateValueWidget()
```

AST · строки 184–197

```
186 Объявляет — TSharedPtr<SWidget> NewWidget = FObjectChooserWidgetFactories::CreateWidget(bReadOnly, TransactionObject, Data->GetMutableMemory(), Data->GetScriptStruct(), ResultBaseClass, ValueChanged, ChooserWidgetInterface);
188 Если (!NewWidget.IsValid())
190   Записывает в NewWidget значение SNew(STextBlock) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Margin(2) .Text(NullValueDisplayText)
196 Вызывает Border->SetContent(NewWidget.ToSharedRef())
```

<a id="sym-124594"></a>

## UE::ChooserEditor::FObjectChooserWidgetFactories::CreateWidget

Plugins/Chooser/Source/ChooserEditor/Private/ObjectChooserWidgetFactories.cpp, строка 211 · function

```
TSharedPtr<SWidget> UE::ChooserEditor::FObjectChooserWidgetFactories::CreateWidget(bool bReadOnly,UObject * TransactionObject,UScriptStruct * DataBaseType,FInstancedStruct * Data,UClass * ResultBaseClass,FChooserWidgetValueChanged ValueChanged,IChooserTableWidgetInterface * ChooserWidgetInterface,FText NullValueDisplayText)
```

AST · строки 211–221

```
213 Возвращает SNew(SObjectChooserWidget) .bReadOnly(bReadOnly) .TransactionObject(TransactionObject) .Data(Data).DataBaseType(DataBaseType) .ResultBaseClass(ResultBaseClass) .ValueChanged(ValueChanged) .ChooserWidgetInterface(ChooserWidgetInterface) .NullValueDisplayText(NullValueDisplayText)
```

<a id="sym-124595"></a>

## UE::ChooserEditor::FObjectChooserWidgetFactories::CreateWidget

Plugins/Chooser/Source/ChooserEditor/Private/ObjectChooserWidgetFactories.cpp, строка 223 · function

```
TSharedPtr<SWidget> UE::ChooserEditor::FObjectChooserWidgetFactories::CreateWidget(bool bReadOnly,UObject * TransactionObject,const UScriptStruct * BaseType,void * Value,const UStruct * ValueType,UClass * ResultBaseClass,const FOnStructPicked & CreateClassCallback,TSharedPtr<SBorder> * InnerWidget,FChooserWidgetValueChanged ValueChanged,IChooserTableWidgetInterface * ChooserWidgetInterface,FText NullValueDisplayText)
```

AST · строки 223–290

```
226 Объявляет — TSharedPtr<SWidget> LeftWidget = CreateWidget(bReadOnly, TransactionObject, Value, ValueType, ResultBaseClass, ValueChanged, ChooserWidgetInterface);
227 Если (bReadOnly)
230   Возвращает LeftWidget
233 Если (!LeftWidget.IsValid())
235   Записывает в LeftWidget значение SNew(STextBlock) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Margin(2) .Text(NullValueDisplayText.IsEmpty() ? LOCTEXT("SelectDataType", "Select Data Type..." ) : NullValueDisplayText)
242 Объявляет — TSharedPtr<SComboButton> Button = SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton");
245 Вызывает Button->SetOnGetMenuContent(FOnGetContent::CreateLambda([BaseType, Button, CreateClassCallback]() { FStructViewerInitializationOptions Options; Options.StructFilter = MakeShared<FStructFilter>(BaseType); Options.NameTypeToDisplay = EStructViewerNameTypeToDisplay::DisplayName; Options.bShowNoneOption = true; TSharedRef<SWidget> Widget = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer").CreateStructViewer(Options, FOnStructPicked::CreateLambda( [Button, CreateClassCallback](const UScriptStruct* ChosenStruct) { Button->SetIsOpen(false); CreateClassCallback.Execute(ChosenStruct); })); return Widget; }))
261 Объявляет — TSharedPtr <SBorder> Border;
262 Если (InnerWidget && InnerWidget->IsValid())
264   Записывает в Border значение *InnerWidget
266 Иначе
268   Записывает в Border значение SNew(SBorder)
271 Если (InnerWidget)
273   Записывает в *InnerWidget значение Border
276 Вызывает Border->SetContent(LeftWidget.ToSharedRef())
278 Объявляет — TSharedPtr<SWidget> Widget = SNew(SHorizontalBox) +SHorizontalBox::Slot().FillWidth(100) [ Border.ToSharedRef() ] +SHorizontalBox::Slot().AutoWidth() [ Button.ToSharedRef() ] ;
289 Возвращает Widget
```

<a id="sym-124596"></a>

## UE::ChooserEditor::FObjectChooserWidgetFactories::CreateWidget::__anon85c9032a0302

Plugins/Chooser/Source/ChooserEditor/Private/ObjectChooserWidgetFactories.cpp, строка 246 · function

```
UE::ChooserEditor::FObjectChooserWidgetFactories::CreateWidget::__anon85c9032a0302()
```

Лямбда AST · строки 246–259

```
245 Захват лямбды — [BaseType, Button, CreateClassCallback]
247 Объявляет — FStructViewerInitializationOptions Options;
248 Записывает в Options.StructFilter значение MakeShared<FStructFilter>(BaseType)
249 Записывает в Options.NameTypeToDisplay значение EStructViewerNameTypeToDisplay::DisplayName
250 Записывает в Options.bShowNoneOption значение true
252 Объявляет — TSharedRef<SWidget> Widget = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer").CreateStructViewer(Options, FOnStructPicked::CreateLambda( [Button, CreateClassCallback](const UScriptStruct* ChosenStruct) { Button->SetIsOpen(false); CreateClassCallback.Execute(ChosenStruct); }));
258 Возвращает Widget
```

<a id="sym-124597"></a>

## UE::ChooserEditor::FObjectChooserWidgetFactories::CreateWidget::__anon85c9032a0302::__anon85c9032a0402

Plugins/Chooser/Source/ChooserEditor/Private/ObjectChooserWidgetFactories.cpp, строка 254 · function

```
UE::ChooserEditor::FObjectChooserWidgetFactories::CreateWidget::__anon85c9032a0302::__anon85c9032a0402(const UScriptStruct* ChosenStruct)
```

Лямбда AST · строки 254–257

```
253 Захват лямбды — [Button, CreateClassCallback]
255 Вызывает Button->SetIsOpen(false)
256 Вызывает CreateClassCallback.Execute(ChosenStruct)
```

<a id="sym-124598"></a>

## UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterWidgets

Plugins/Chooser/Source/ChooserEditor/Private/ObjectChooserWidgetFactories.cpp, строка 297 · function

```
void UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterWidgets()
```

AST · строки 297–299

```
298 Пустое тело функции.
```

<a id="sym-124599"></a>

## UE::ChooserEditor::FBaseClassFilter::IsClassAllowed

Plugins/Chooser/Source/ChooserEditor/Private/ObjectClassColumnEditor.cpp, строка 31 · function

```
bool UE::ChooserEditor::FBaseClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 31–34

```
33 Возвращает BaseClass == nullptr || InClass->IsChildOf(BaseClass)
```

<a id="sym-124600"></a>

## UE::ChooserEditor::FBaseClassFilter::IsUnloadedClassAllowed

Plugins/Chooser/Source/ChooserEditor/Private/ObjectClassColumnEditor.cpp, строка 36 · function

```
bool UE::ChooserEditor::FBaseClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 36–39

```
38 Возвращает BaseClass == nullptr || InUnloadedClassData->IsChildOf(BaseClass)
```

<a id="sym-124601"></a>

## UE::ChooserEditor::CreateObjectClassColumnWidget

Plugins/Chooser/Source/ChooserEditor/Private/ObjectClassColumnEditor.cpp, строка 42 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateObjectClassColumnWidget(UChooserTable * Chooser,FChooserColumnBase * Column,int32 Row)
```

AST · строки 42–156

```
44 Объявляет — FObjectClassColumn* ObjectClassColumn = static_cast<FObjectClassColumn*>(Column);
46 Если (Row == ColumnWidget_SpecialIndex_Fallback)
48   Возвращает SNullWidget::NullWidget
50 Иначе
50   Если (Row == ColumnWidget_SpecialIndex_Header)
52     Объявляет — const FSlateBrush* ColumnIcon = FCoreStyle::Get().GetBrush("Icons.Filter");
53     Объявляет — const FText ColumnTooltip = LOCTEXT("Object Class Tooltip", "Object Class: cells pass if the Object input has a type that matches the cell's Class setting");
54     Объявляет — const FText ColumnName = LOCTEXT("Object Class","Object Class");
56     Объявляет — TSharedPtr<SWidget> DebugWidget = nullptr;
57     Если (Chooser->GetEnableDebugTesting())
59       Объявляет — UClass* AllowedClass = UObject::StaticClass();
60       Если (ObjectClassColumn->InputValue.IsValid())
62         Объявляет — const FChooserParameterObjectBase& Parameter = ObjectClassColumn->InputValue.Get<FChooserParameterObjectBase>();
63         Записывает в AllowedClass значение Parameter.GetAllowedClass()
67       Объявляет — TSharedRef<SWidget> ObjectPicker = SNew(SObjectPropertyEntryBox) .ObjectPath_Lambda([ObjectClassColumn]() { return ObjectClassColumn->TestValue.ToString(); }) .OnObjectChanged_Lambda([ObjectClassColumn](const FAssetData& AssetData) { ObjectClassColumn->TestValue = AssetData.ToSoftObjectPath(); }) .AllowedClass(AllowedClass) .DisplayUseSelected(false) .DisplayBrowse(false) .DisplayThumbnail(false);
79       Вызывает ObjectPicker->SetEnabled(TAttribute<bool>::CreateLambda([Chooser]() { return !Chooser->HasDebugTarget(); }))
80       Записывает в DebugWidget значение ObjectPicker
82     Возвращает MakeColumnHeaderWidget(Chooser, Column, ColumnName, ColumnTooltip, ColumnIcon, DebugWidget)
86 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SEnumComboBox, StaticEnum<EObjectClassColumnCellValueComparison>()) .CurrentValue_Lambda([ObjectClassColumn, Row]() { if (ObjectClassColumn->RowValues.IsValidIndex(Row)) { return static_cast<int32>(ObjectClassColumn->RowValues[Row].Comparison); } else { return 0; } }) .OnEnumSelectionChanged_Lambda([ObjectClassColumn, Chooser, Row](int32 NewValue, ESelectInfo::Type SelectionType) { if (ObjectClassColumn->RowValues.IsValidIndex(Row)) { FScopedTransaction ScopedTransaction(LOCTEXT("Change Comparison Type", "Change Comparison Type")); Chooser->Modify(); ObjectClassColumn->RowValues[Row].Comparison = static_cast<EObjectClassColumnCellValueComparison>(NewValue); } }) ] + SHorizontalBox::Slot() [ SNew(SComboButton) .OnGetMenuContent_Lambda([ObjectClassColumn, Chooser, Row]() { FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer"); FClassViewerInitializationOptions Options; Options.Mode = EClassViewerMode::ClassPicker; TSharedRef<FBaseClassFilter> BaseClassFilter = MakeShared<FBaseClassFilter>(); if (ObjectClassColumn->InputValue.IsValid()) { const FChooserParameterObjectBase& Parameter = ObjectClassColumn->InputValue.Get<FChooserParameterObjectBase>(); BaseClassFilter->BaseClass = Parameter.GetAllowedClass(); } Options.ClassFilters.Add(BaseClassFilter); return ClassViewerModule.CreateClassViewer( Options, FOnClassPicked::CreateLambda([ObjectClassColumn, Chooser, Row](UClass* InNewClass) { if (ObjectClassColumn->RowValues.IsValidIndex(Row)) { FScopedTransaction ScopedTransaction(LOCTEXT("Change Class", "Change Class")); Chooser->Modify(); ObjectClassColumn->RowValues[Row].Value = InNewClass; } FSlateApplication::Get().DismissAllMenus(); })); }) .ButtonContent() [ SNew(STextBlock).Text_Lambda([ObjectClassColumn, Row]() { if (ObjectClassColumn->RowValues.IsValidIndex(Row)) { if (ObjectClassColumn->RowValues[Row].Value) { return FText::FromString(ObjectClassColumn->RowValues[Row].Value->GetName()); } } return LOCTEXT("None","None"); }) ] ]
```

<a id="sym-124602"></a>

## UE::ChooserEditor::CreateObjectClassColumnWidget::__anond3581ebe0102

Plugins/Chooser/Source/ChooserEditor/Private/ObjectClassColumnEditor.cpp, строка 68 · function

```
UE::ChooserEditor::CreateObjectClassColumnWidget::__anond3581ebe0102()
```

Лямбда AST · строки 68–70

```
68 Захват лямбды — [ObjectClassColumn]
69 Возвращает ObjectClassColumn->TestValue.ToString()
```

<a id="sym-124603"></a>

## UE::ChooserEditor::CreateObjectClassColumnWidget::__anond3581ebe0202

Plugins/Chooser/Source/ChooserEditor/Private/ObjectClassColumnEditor.cpp, строка 71 · function

```
UE::ChooserEditor::CreateObjectClassColumnWidget::__anond3581ebe0202(const FAssetData& AssetData)
```

Лямбда AST · строки 71–73

```
71 Захват лямбды — [ObjectClassColumn]
72 Записывает в ObjectClassColumn->TestValue значение AssetData.ToSoftObjectPath()
```

<a id="sym-124604"></a>

## UE::ChooserEditor::CreateObjectClassColumnWidget::__anond3581ebe0302

Plugins/Chooser/Source/ChooserEditor/Private/ObjectClassColumnEditor.cpp, строка 79 · function

```
UE::ChooserEditor::CreateObjectClassColumnWidget::__anond3581ebe0302()
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — [Chooser]
79 Возвращает !Chooser->HasDebugTarget()
```

<a id="sym-124605"></a>

## UE::ChooserEditor::CreateObjectClassColumnWidget::__anond3581ebe0402

Plugins/Chooser/Source/ChooserEditor/Private/ObjectClassColumnEditor.cpp, строка 91 · function

```
UE::ChooserEditor::CreateObjectClassColumnWidget::__anond3581ebe0402()
```

Лямбда AST · строки 91–100

```
90 Захват лямбды — [ObjectClassColumn, Row]
92 Если (ObjectClassColumn->RowValues.IsValidIndex(Row))
94   Возвращает static_cast<int32>(ObjectClassColumn->RowValues[Row].Comparison)
96 Иначе
98   Возвращает 0
```

<a id="sym-124606"></a>

## UE::ChooserEditor::CreateObjectClassColumnWidget::__anond3581ebe0502

Plugins/Chooser/Source/ChooserEditor/Private/ObjectClassColumnEditor.cpp, строка 102 · function

```
UE::ChooserEditor::CreateObjectClassColumnWidget::__anond3581ebe0502(int32 NewValue, ESelectInfo::Type SelectionType)
```

Лямбда AST · строки 102–109

```
101 Захват лямбды — [ObjectClassColumn, Chooser, Row]
103 Если (ObjectClassColumn->RowValues.IsValidIndex(Row))
105   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("Change Comparison Type", "Change Comparison Type"));
106   Вызывает Chooser->Modify()
107   Записывает в ObjectClassColumn->RowValues[Row].Comparison значение static_cast<EObjectClassColumnCellValueComparison>(NewValue)
```

<a id="sym-124607"></a>

## UE::ChooserEditor::CreateObjectClassColumnWidget::__anond3581ebe0602

Plugins/Chooser/Source/ChooserEditor/Private/ObjectClassColumnEditor.cpp, строка 115 · function

```
UE::ChooserEditor::CreateObjectClassColumnWidget::__anond3581ebe0602()
```

Лямбда AST · строки 115–140

```
114 Захват лямбды — [ObjectClassColumn, Chooser, Row]
116 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
117 Объявляет — FClassViewerInitializationOptions Options;
118 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
120 Объявляет — TSharedRef<FBaseClassFilter> BaseClassFilter = MakeShared<FBaseClassFilter>();
121 Если (ObjectClassColumn->InputValue.IsValid())
123   Объявляет — const FChooserParameterObjectBase& Parameter = ObjectClassColumn->InputValue.Get<FChooserParameterObjectBase>();
124   Записывает в BaseClassFilter->BaseClass значение Parameter.GetAllowedClass()
126 Вызывает Options.ClassFilters.Add(BaseClassFilter)
128 Возвращает ClassViewerModule.CreateClassViewer( Options, FOnClassPicked::CreateLambda([ObjectClassColumn, Chooser, Row](UClass* InNewClass) { if (ObjectClassColumn->RowValues.IsValidIndex(Row)) { FScopedTransaction ScopedTransaction(LOCTEXT("Change Class", "Change Class")); Chooser->Modify(); ObjectClassColumn->RowValues[Row].Value = InNewClass; } FSlateApplication::Get().DismissAllMenus(); }))
```

<a id="sym-124608"></a>

## UE::ChooserEditor::CreateObjectClassColumnWidget::__anond3581ebe0602::__anond3581ebe0702

Plugins/Chooser/Source/ChooserEditor/Private/ObjectClassColumnEditor.cpp, строка 131 · function

```
UE::ChooserEditor::CreateObjectClassColumnWidget::__anond3581ebe0602::__anond3581ebe0702(UClass* InNewClass)
```

Лямбда AST · строки 131–139

```
130 Захват лямбды — [ObjectClassColumn, Chooser, Row]
132 Если (ObjectClassColumn->RowValues.IsValidIndex(Row))
134   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("Change Class", "Change Class"));
135   Вызывает Chooser->Modify()
136   Записывает в ObjectClassColumn->RowValues[Row].Value значение InNewClass
138 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-124609"></a>

## UE::ChooserEditor::CreateObjectClassColumnWidget::__anond3581ebe0802

Plugins/Chooser/Source/ChooserEditor/Private/ObjectClassColumnEditor.cpp, строка 144 · function

```
UE::ChooserEditor::CreateObjectClassColumnWidget::__anond3581ebe0802()
```

Лямбда AST · строки 144–153

```
143 Захват лямбды — [ObjectClassColumn, Row]
145 Если (ObjectClassColumn->RowValues.IsValidIndex(Row))
147   Если (ObjectClassColumn->RowValues[Row].Value)
149     Возвращает FText::FromString(ObjectClassColumn->RowValues[Row].Value->GetName())
152 Возвращает LOCTEXT("None","None")
```

<a id="sym-124610"></a>

## UE::ChooserEditor::RegisterObjectClassWidgets

Plugins/Chooser/Source/ChooserEditor/Private/ObjectClassColumnEditor.cpp, строка 158 · function

```
void UE::ChooserEditor::RegisterObjectClassWidgets()
```

AST · строки 158–161

```
160 Вызывает FObjectChooserWidgetFactories::RegisterColumnWidgetCreator(FObjectClassColumn::StaticStruct(), CreateObjectClassColumnWidget)
```

<a id="sym-124611"></a>

## UE::ChooserEditor::RegisterObjectClassWidgets

Plugins/Chooser/Source/ChooserEditor/Private/ObjectClassColumnEditor.h, строка 9 · prototype

```
void UE::ChooserEditor::RegisterObjectClassWidgets()
```

[Разбор связанной реализации](symbols-0125.md#sym-124610)

<a id="sym-124612"></a>

## UE::ChooserEditor::GetAllowedClass

Plugins/Chooser/Source/ChooserEditor/Private/ObjectColumnEditor.cpp, строка 22 · function

```
UClass * UE::ChooserEditor::GetAllowedClass(const FObjectColumn * ObjectColumn)
```

AST · строки 22–36

```
24 Объявляет — UClass* AllowedClass = nullptr;
25 Если (const FChooserParameterObjectBase* InputValue = ObjectColumn->InputValue.GetPtr<FChooserParameterObjectBase>())
27   Записывает в AllowedClass значение InputValue->GetAllowedClass()
30 Если (AllowedClass == nullptr)
32   Записывает в AllowedClass значение UObject::StaticClass()
35 Возвращает AllowedClass
```

<a id="sym-124613"></a>

## UE::ChooserEditor::CreateObjectPicker

Plugins/Chooser/Source/ChooserEditor/Private/ObjectColumnEditor.cpp, строка 38 · function

```
TSharedRef<SObjectPropertyEntryBox> UE::ChooserEditor::CreateObjectPicker(UObject * TransactionObject,FObjectColumn * ObjectColumn,int32 Row)
```

AST · строки 38–71

```
40 Объявляет — TSharedRef<SObjectPropertyEntryBox> ObjectPicker = SNew(SObjectPropertyEntryBox) .ObjectPath_Lambda([ObjectColumn, Row]() { return ObjectColumn->RowValues.IsValidIndex(Row) ? ObjectColumn->RowValues[Row].Value.ToString() : ObjectColumn->TestValue.ToString(); }) .AllowedClass(GetAllowedClass(ObjectColumn)) .OnObjectChanged_Lambda([TransactionObject, ObjectColumn, Row](const FAssetData& AssetData) { if (ObjectColumn->RowValues.IsValidIndex(Row)) { const FScopedTransaction Transaction(LOCTEXT("Edit RHS", "Edit Object Value")); TransactionObject->Modify(true); ObjectColumn->RowValues[Row].Value = AssetData.ToSoftObjectPath(); } else { ObjectColumn->TestValue = AssetData.ToSoftObjectPath(); } }) .DisplayUseSelected(false) .DisplayBrowse(false) .DisplayThumbnail(false);
61 Если (Row >= 0)
63   Вызывает ObjectPicker->SetVisibility(TAttribute<EVisibility>::CreateLambda([ObjectColumn, Row]() { return (ObjectColumn->RowValues.IsValidIndex(Row) && ObjectColumn->RowValues[Row].Comparison == EObjectColumnCellValueComparison::MatchAny) ? EVisibility::Collapsed : EVisibility::Visible; }))
70 Возвращает ObjectPicker
```

<a id="sym-124614"></a>

## UE::ChooserEditor::CreateObjectPicker::__anon1c7d62e80102

Plugins/Chooser/Source/ChooserEditor/Private/ObjectColumnEditor.cpp, строка 41 · function

```
UE::ChooserEditor::CreateObjectPicker::__anon1c7d62e80102()
```

Лямбда AST · строки 41–43

```
41 Захват лямбды — [ObjectColumn, Row]
42 Возвращает ObjectColumn->RowValues.IsValidIndex(Row) ? ObjectColumn->RowValues[Row].Value.ToString() : ObjectColumn->TestValue.ToString()
```

<a id="sym-124615"></a>

## UE::ChooserEditor::CreateObjectPicker::__anon1c7d62e80202

Plugins/Chooser/Source/ChooserEditor/Private/ObjectColumnEditor.cpp, строка 45 · function

```
UE::ChooserEditor::CreateObjectPicker::__anon1c7d62e80202(const FAssetData& AssetData)
```

Лямбда AST · строки 45–56

```
45 Захват лямбды — [TransactionObject, ObjectColumn, Row]
46 Если (ObjectColumn->RowValues.IsValidIndex(Row))
48   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Edit RHS", "Edit Object Value"));
49   Вызывает TransactionObject->Modify(true)
50   Записывает в ObjectColumn->RowValues[Row].Value значение AssetData.ToSoftObjectPath()
52 Иначе
54   Записывает в ObjectColumn->TestValue значение AssetData.ToSoftObjectPath()
```

<a id="sym-124616"></a>

## UE::ChooserEditor::CreateObjectPicker::__anon1c7d62e80302

Plugins/Chooser/Source/ChooserEditor/Private/ObjectColumnEditor.cpp, строка 63 · function

```
UE::ChooserEditor::CreateObjectPicker::__anon1c7d62e80302()
```

Лямбда AST · строки 63–68

```
63 Захват лямбды — [ObjectColumn, Row]
64 Возвращает (ObjectColumn->RowValues.IsValidIndex(Row) && ObjectColumn->RowValues[Row].Comparison == EObjectColumnCellValueComparison::MatchAny) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-124617"></a>

## UE::ChooserEditor::CreateObjectColumnWidget

Plugins/Chooser/Source/ChooserEditor/Private/ObjectColumnEditor.cpp, строка 73 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateObjectColumnWidget(UChooserTable * Chooser,FChooserColumnBase * Column,int32 Row)
```

AST · строки 73–194

```
76 Операция — class SHorizontalBoxEx : public SHorizontalBox { public: virtual void Tick(const FGeometry& AllottedGeometry, const double InCurrentTime, const float InDeltaTime) override { SHorizontalBox::Tick(AllottedGeometry, InCurrentTime, InDeltaTime); UClass* CurrentAllowedClass = GetAllowedClass(ObjectColumn); if (AllowedClass != CurrentAllowedClass) { AllowedClass = CurrentAllowedClass; GetSlot(ObjectPickerSlot)[ObjectPickerFactory()]; } } FObjectColumn* ObjectColumn = nullptr; UClass* AllowedClass = nullptr; TFunction<TSharedRef<SWidget>()> ObjectPickerFactory; int ObjectPickerSlot = 0; }
97 Объявляет — FObjectColumn* ObjectColumn = static_cast<FObjectColumn*>(Column);
99 Если (Row == ColumnWidget_SpecialIndex_Fallback)
101   Возвращает SNullWidget::NullWidget
103 Иначе
103   Если (Row == ColumnWidget_SpecialIndex_Header)
105     Объявляет — const FSlateBrush* ColumnIcon = FCoreStyle::Get().GetBrush("Icons.Filter");
106     Объявляет — const FText ColumnTooltip = LOCTEXT("Object Tooltip", "Object: cells pass if the Object input is equal to the Object set in the cell");
107     Объявляет — const FText ColumnName = LOCTEXT("Object","Object");
109     Объявляет — TSharedPtr<SWidget> DebugWidget = nullptr;
110     Если (Chooser->GetEnableDebugTesting())
112       Объявляет — TSharedRef<SWidget> ObjectPicker = CreateObjectPicker(Chooser, ObjectColumn, Row);
113       Вызывает ObjectPicker->SetEnabled(TAttribute<bool>::CreateLambda([Chooser]() { return !Chooser->HasDebugTarget(); }))
116       Объявляет — TSharedRef<SHorizontalBoxEx> CellWidget = SNew(SHorizontalBoxEx) +SHorizontalBox::Slot() .FillWidth(1) [ ObjectPicker ];
123       Вызывает CellWidget->SetCanTick(true)
124       Записывает в CellWidget->ObjectColumn значение ObjectColumn
125       Записывает в CellWidget->AllowedClass значение GetAllowedClass(ObjectColumn)
126       Записывает в CellWidget->ObjectPickerFactory значение [Chooser, ObjectColumn, Row]() { return CreateObjectPicker(Chooser, ObjectColumn, Row); }
127       Записывает в CellWidget->ObjectPickerSlot значение 0
129       Записывает в DebugWidget значение CellWidget
131     Возвращает MakeColumnHeaderWidget(Chooser, Column, ColumnName, ColumnTooltip, ColumnIcon, DebugWidget)
138 Объявляет — TSharedRef<SHorizontalBoxEx> CellWidget = SNew(SHorizontalBoxEx) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(55) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton") .TextStyle(FAppStyle::Get(), "RichTextBlock.Bold") .HAlign(HAlign_Center) .Text_Lambda([ObjectColumn, Row]() { if (ObjectColumn->RowValues.IsValidIndex(Row)) { switch (ObjectColumn->RowValues[Row].Comparison) { case EObjectColumnCellValueComparison::MatchEqual: return LOCTEXT("CompEqual", "="); case EObjectColumnCellValueComparison::MatchNotEqual: return LOCTEXT("CompNotEqual", "Not"); case EObjectColumnCellValueComparison::MatchAny: return LOCTEXT("CompAny", "Any"); } } return FText::GetEmpty(); }) .OnClicked_Lambda([Chooser, ObjectColumn, Row]() { if (ObjectColumn->RowValues.IsValidIndex(Row)) { const FScopedTransaction Transaction(LOCTEXT("Edit Comparison", "Edit Comparison Operation")); Chooser->Modify(true); // cycle through comparison options EObjectColumnCellValueComparison& Comparison = ObjectColumn->RowValues[Row].Comparison; const int32 NextComparison = (static_cast<int32>(Comparison) + 1) % static_cast<int32>(EObjectColumnCellValueComparison::Modulus); Comparison = static_cast<EObjectColumnCellValueComparison>(NextComparison); } return FReply::Handled(); }) ] ] +SHorizontalBox::Slot() .FillWidth(1) [ CreateObjectPicker(Chooser, ObjectColumn, Row) ];
187 Вызывает CellWidget->SetCanTick(true)
188 Записывает в CellWidget->ObjectColumn значение ObjectColumn
189 Записывает в CellWidget->AllowedClass значение GetAllowedClass(ObjectColumn)
190 Записывает в CellWidget->ObjectPickerFactory значение [Chooser, ObjectColumn, Row]() { return CreateObjectPicker(Chooser, ObjectColumn, Row); }
191 Записывает в CellWidget->ObjectPickerSlot значение 1
193 Возвращает CellWidget
```

<a id="sym-124618"></a>

## UE::ChooserEditor::CreateObjectColumnWidget::SHorizontalBoxEx::Tick

Plugins/Chooser/Source/ChooserEditor/Private/ObjectColumnEditor.cpp, строка 79 · function

```
void UE::ChooserEditor::CreateObjectColumnWidget::SHorizontalBoxEx::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 79–89

```
81 Вызывает SHorizontalBox::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
83 Объявляет — UClass* CurrentAllowedClass = GetAllowedClass(ObjectColumn);
84 Если (AllowedClass != CurrentAllowedClass)
86   Записывает в AllowedClass значение CurrentAllowedClass
87   Операция — GetSlot(ObjectPickerSlot)[ObjectPickerFactory()]
```

<a id="sym-124619"></a>

## UE::ChooserEditor::CreateObjectColumnWidget::__anon1c7d62e80402

Plugins/Chooser/Source/ChooserEditor/Private/ObjectColumnEditor.cpp, строка 113 · function

```
UE::ChooserEditor::CreateObjectColumnWidget::__anon1c7d62e80402()
```

Лямбда AST · строки 113–113

```
113 Захват лямбды — [Chooser]
113 Возвращает !Chooser->HasDebugTarget()
```

<a id="sym-124620"></a>

## UE::ChooserEditor::CreateObjectColumnWidget::__anon1c7d62e80502

Plugins/Chooser/Source/ChooserEditor/Private/ObjectColumnEditor.cpp, строка 126 · function

```
UE::ChooserEditor::CreateObjectColumnWidget::__anon1c7d62e80502()
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — [Chooser, ObjectColumn, Row]
126 Возвращает CreateObjectPicker(Chooser, ObjectColumn, Row)
```

<a id="sym-124621"></a>

## UE::ChooserEditor::CreateObjectColumnWidget::__anon1c7d62e80602

Plugins/Chooser/Source/ChooserEditor/Private/ObjectColumnEditor.cpp, строка 149 · function

```
UE::ChooserEditor::CreateObjectColumnWidget::__anon1c7d62e80602()
```

Лямбда AST · строки 149–165

```
149 Захват лямбды — [ObjectColumn, Row]
150 Если (ObjectColumn->RowValues.IsValidIndex(Row))
152   Выбор ветви — switch (ObjectColumn->RowValues[Row].Comparison)
154     Ветка EObjectColumnCellValueComparison::MatchEqual
155       Возвращает LOCTEXT("CompEqual", "=")
157     Ветка EObjectColumnCellValueComparison::MatchNotEqual
158       Возвращает LOCTEXT("CompNotEqual", "Not")
160     Ветка EObjectColumnCellValueComparison::MatchAny
161       Возвращает LOCTEXT("CompAny", "Any")
164 Возвращает FText::GetEmpty()
```

<a id="sym-124622"></a>

## UE::ChooserEditor::CreateObjectColumnWidget::__anon1c7d62e80702

Plugins/Chooser/Source/ChooserEditor/Private/ObjectColumnEditor.cpp, строка 166 · function

```
UE::ChooserEditor::CreateObjectColumnWidget::__anon1c7d62e80702()
```

Лямбда AST · строки 166–177

```
166 Захват лямбды — [Chooser, ObjectColumn, Row]
167 Если (ObjectColumn->RowValues.IsValidIndex(Row))
169   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Edit Comparison", "Edit Comparison Operation"));
170   Вызывает Chooser->Modify(true)
172   Объявляет — EObjectColumnCellValueComparison& Comparison = ObjectColumn->RowValues[Row].Comparison;
173   Объявляет — const int32 NextComparison = (static_cast<int32>(Comparison) + 1) % static_cast<int32>(EObjectColumnCellValueComparison::Modulus);
174   Записывает в Comparison значение static_cast<EObjectColumnCellValueComparison>(NextComparison)
176 Возвращает FReply::Handled()
```

<a id="sym-124623"></a>

## UE::ChooserEditor::CreateObjectColumnWidget::__anon1c7d62e80802

Plugins/Chooser/Source/ChooserEditor/Private/ObjectColumnEditor.cpp, строка 190 · function

```
UE::ChooserEditor::CreateObjectColumnWidget::__anon1c7d62e80802()
```

Лямбда AST · строки 190–190

```
190 Захват лямбды — [Chooser, ObjectColumn, Row]
190 Возвращает CreateObjectPicker(Chooser, ObjectColumn, Row)
```

<a id="sym-124624"></a>

## UE::ChooserEditor::CreateObjectPropertyWidget

Plugins/Chooser/Source/ChooserEditor/Private/ObjectColumnEditor.cpp, строка 196 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateObjectPropertyWidget(bool bReadOnly,UObject * TransactionObject,void * Value,UClass * ResultBaseClass,FChooserWidgetValueChanged ValueChanged)
```

AST · строки 196–205

```
198 Объявляет — IHasContextClass* HasContextClass = Cast<IHasContextClass>(TransactionObject);
200 Объявляет — FObjectContextProperty* ContextProperty = reinterpret_cast<FObjectContextProperty*>(Value);
202 Возвращает SNew(SPropertyAccessChainWidget).ContextClassOwner(HasContextClass).AllowFunctions(false).BindingColor("ObjectPinTypeColor").TypeFilter("object") .PropertyBindingValue(&ContextProperty->Binding) .OnValueChanged(ValueChanged)
```

<a id="sym-124625"></a>

## UE::ChooserEditor::CreateObjectPropertyMenus

Plugins/Chooser/Source/ChooserEditor/Private/ObjectColumnEditor.cpp, строка 207 · function

```
void UE::ChooserEditor::CreateObjectPropertyMenus(UObject * TransactionObject,const IHasContextClass * ContextClassOwner,FInstancedStruct * Parameter,FMenuBuilder & MenuBuilder,TFunction<void ()> BindingChanged)
```

AST · строки 207–210

```
209 Вызывает CreatePropertyAccessMenus<FObjectContextProperty>("object", TransactionObject, ContextClassOwner, Parameter, MenuBuilder, BindingChanged)
```

<a id="sym-124626"></a>

## UE::ChooserEditor::RegisterObjectWidgets

Plugins/Chooser/Source/ChooserEditor/Private/ObjectColumnEditor.cpp, строка 213 · function

```
void UE::ChooserEditor::RegisterObjectWidgets()
```

AST · строки 213–219

```
215 Вызывает FObjectChooserWidgetFactories::RegisterParameterMenuCreator(FChooserParameterObjectBase::StaticStruct(), CreateObjectPropertyMenus)
217 Вызывает FObjectChooserWidgetFactories::RegisterWidgetCreator(FObjectContextProperty::StaticStruct(), CreateObjectPropertyWidget)
218 Вызывает FObjectChooserWidgetFactories::RegisterColumnWidgetCreator(FObjectColumn::StaticStruct(), CreateObjectColumnWidget)
```

<a id="sym-124627"></a>

## UE::ChooserEditor::RegisterObjectWidgets

Plugins/Chooser/Source/ChooserEditor/Private/ObjectColumnEditor.h, строка 9 · prototype

```
void UE::ChooserEditor::RegisterObjectWidgets()
```

[Разбор связанной реализации](symbols-0125.md#sym-124626)

<a id="sym-124628"></a>

## UE::ChooserEditor::SOutputEnumCell::DECLARE_DELEGATE_OneParam

Plugins/Chooser/Source/ChooserEditor/Private/OutputEnumColumnEditor.cpp, строка 27 · prototype

```
UE::ChooserEditor::SOutputEnumCell::DECLARE_DELEGATE_OneParam(FOnValueSet,int)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueSet,int). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-124629"></a>

## UE::ChooserEditor::SOutputEnumCell::SLATE_BEGIN_ARGS

Plugins/Chooser/Source/ChooserEditor/Private/OutputEnumColumnEditor.cpp, строка 29 · function

```
UE::ChooserEditor::SOutputEnumCell::SLATE_BEGIN_ARGS(SOutputEnumCell)
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-124630"></a>

## UE::ChooserEditor::SOutputEnumCell::SLATE_ARGUMENT

Plugins/Chooser/Source/ChooserEditor/Private/OutputEnumColumnEditor.cpp, строка 32 · prototype

```
UE::ChooserEditor::SOutputEnumCell::SLATE_ARGUMENT(UObject *,TransactionObject)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-124631"></a>

## UE::ChooserEditor::SOutputEnumCell::SLATE_EVENT

Plugins/Chooser/Source/ChooserEditor/Private/OutputEnumColumnEditor.cpp, строка 35 · function

```
UE::ChooserEditor::SOutputEnumCell::SLATE_EVENT(FOnValueSet,OnValueSet)
```

Границы Ctags · строки 35–62

```
41 Если (const FOutputEnumColumn* OutputEnumColumnPointer = OutputEnumColumn)
43   Если (OutputEnumColumnPointer->InputValue.IsValid())
45     Если (const UEnum* Enum = OutputEnumColumnPointer->InputValue.template Get<FChooserParameterEnumBase>().GetEnum())
47       Возвращает SNew(SEnumComboBox, Enum) .bForceBitFlags(Enum->HasAnyEnumFlags(EEnumFlags::Flags) || Enum->HasMetaData(TEXT("Bitflags"))) .IsEnabled_Lambda([this](){ return IsEnabled(); } ) .CurrentValue(EnumValue) .OnEnumSelectionChanged_Lambda([this](int32 InEnumValue, ESelectInfo::Type) { const FScopedTransaction Transaction(LOCTEXT("Edit RHS", "Edit Enum Value")); TransactionObject->Modify(true); OnValueSet.ExecuteIfBound(InEnumValue); })
61 Возвращает SNullWidget::NullWidget
```

<a id="sym-124632"></a>

## UE::ChooserEditor::SOutputEnumCell::SLATE_EVENT::__anon5cfb76f70102

Plugins/Chooser/Source/ChooserEditor/Private/OutputEnumColumnEditor.cpp, строка 49 · function

```
UE::ChooserEditor::SOutputEnumCell::SLATE_EVENT::__anon5cfb76f70102()
```

Лямбда AST · строки 49–49

```
49 Захват лямбды — [this]
49 Возвращает IsEnabled()
```

<a id="sym-124633"></a>

## UE::ChooserEditor::SOutputEnumCell::SLATE_EVENT::__anon5cfb76f70202

Plugins/Chooser/Source/ChooserEditor/Private/OutputEnumColumnEditor.cpp, строка 52 · function

```
UE::ChooserEditor::SOutputEnumCell::SLATE_EVENT::__anon5cfb76f70202(int32 InEnumValue, ESelectInfo::Type)
```

Лямбда AST · строки 52–56

```
51 Захват лямбды — [this]
53 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Edit RHS", "Edit Enum Value"));
54 Вызывает TransactionObject->Modify(true)
55 Вызывает OnValueSet.ExecuteIfBound(InEnumValue)
```

<a id="sym-124634"></a>

## UE::ChooserEditor::SOutputEnumCell::UpdateEnumComboBox

Plugins/Chooser/Source/ChooserEditor/Private/OutputEnumColumnEditor.cpp, строка 64 · function

```
void UE::ChooserEditor::SOutputEnumCell::UpdateEnumComboBox()
```

AST · строки 64–67

```
66 Операция — ChildSlot[ CreateEnumComboBox() ]
```

<a id="sym-124635"></a>

## UE::ChooserEditor::SOutputEnumCell::Tick

Plugins/Chooser/Source/ChooserEditor/Private/OutputEnumColumnEditor.cpp, строка 69 · function

```
void UE::ChooserEditor::SOutputEnumCell::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 69–84

```
71 Если (OutputEnumColumn)
73   Объявляет — const UEnum* CurrentEnumSource = nullptr;
74   Если (OutputEnumColumn->InputValue.IsValid())
76     Записывает в CurrentEnumSource значение OutputEnumColumn->InputValue.template Get<FChooserParameterEnumBase>().GetEnum()
78   Если (EnumSource != CurrentEnumSource)
80     Вызывает EnumComboBorder->SetContent(CreateEnumComboBox())
81     Записывает в EnumSource значение CurrentEnumSource
```

<a id="sym-124636"></a>

## UE::ChooserEditor::SOutputEnumCell::Construct

Plugins/Chooser/Source/ChooserEditor/Private/OutputEnumColumnEditor.cpp, строка 87 · function

```
void UE::ChooserEditor::SOutputEnumCell::Construct(const FArguments & InArgs)
```

AST · строки 87–117

```
89 Вызывает SetEnabled(InArgs._IsEnabled)
91 Вызывает SetCanTick(true)
92 Записывает в OutputEnumColumn значение InArgs._OutputEnumColumn
93 Записывает в TransactionObject значение InArgs._TransactionObject
94 Записывает в EnumValue значение InArgs._EnumValue
95 Записывает в OnValueSet значение InArgs._OnValueSet
97 Если (OutputEnumColumn)
99   Если (OutputEnumColumn->InputValue.IsValid())
101     Записывает в EnumSource значение OutputEnumColumn->InputValue.template Get<FChooserParameterEnumBase>().GetEnum()
105 Вызывает UpdateEnumComboBox()
107 Объявляет — int Row = RowIndex.Get();
109 Операция — ChildSlot [ SAssignNew(EnumComboBorder, SBorder).Padding(0).BorderBackgroundColor(FLinearColor(0,0,0,0)) [ CreateEnumComboBox() ] ]
```

<a id="sym-124637"></a>

## UE::ChooserEditor::SOutputEnumCell::~SOutputEnumCell

Plugins/Chooser/Source/ChooserEditor/Private/OutputEnumColumnEditor.cpp, строка 119 · function

```
UE::ChooserEditor::SOutputEnumCell::~SOutputEnumCell()
```

AST · строки 119–121

```
120 Пустое тело функции.
```

<a id="sym-124638"></a>

## UE::ChooserEditor::CreateOutputEnumColumnWidget

Plugins/Chooser/Source/ChooserEditor/Private/OutputEnumColumnEditor.cpp, строка 135 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateOutputEnumColumnWidget(UChooserTable * Chooser,FChooserColumnBase * Column,int Row)
```

AST · строки 135–200

```
137 Объявляет — FOutputEnumColumn* OutputEnumColumn = static_cast<FOutputEnumColumn*>(Column);
139 Если (Row == ColumnWidget_SpecialIndex_Header)
141   Объявляет — const FSlateBrush* ColumnIcon = FCoreStyle::Get().GetBrush("Icons.ArrowRight");
142   Объявляет — const FText ColumnTooltip = LOCTEXT("Output Enum Tooltip", "Output Enum:  writes the value from cell in the result row to the bound variable");
143   Объявляет — const FText ColumnName = LOCTEXT("Output Enum","Output Enum");
145   Объявляет — TSharedPtr<SWidget> DebugWidget = nullptr;
146   Если (Chooser->GetEnableDebugTesting())
148     Записывает в DebugWidget значение SNew(STextBlock) .Text_Lambda([OutputEnumColumn]() { if (OutputEnumColumn) { if (const UEnum* Enum = OutputEnumColumn->GetEnum()) { if (!Enum->HasAnyEnumFlags(EEnumFlags::Flags) && !Enum->HasMetaData(TEXT("Bitflags"))) { return Enum->GetDisplayNameTextByValue(OutputEnumColumn->TestValue); } if (OutputEnumColumn->TestValue == 0) { return LOCTEXT("No flags set","(None)"); } return Enum->GetValueOrBitfieldAsDisplayNameText(OutputEnumColumn->TestValue); } } return FText(); })
171   Возвращает MakeColumnHeaderWidget(Chooser, Column, ColumnName, ColumnTooltip, ColumnIcon, DebugWidget)
173 Иначе
173   Если (Row == ColumnWidget_SpecialIndex_Fallback)
175     Возвращает SNew(SOutputEnumCell).TransactionObject(Chooser).OutputEnumColumn(OutputEnumColumn) .OnValueSet_Lambda([OutputEnumColumn](int Value) { OutputEnumColumn->FallbackValue.Value = static_cast<uint32>(Value); }) .EnumValue_Lambda([OutputEnumColumn, Row]() { return OutputEnumColumn->FallbackValue.Value; })
188 Возвращает SNew(SOutputEnumCell).TransactionObject(Chooser).OutputEnumColumn(OutputEnumColumn) .OnValueSet_Lambda([OutputEnumColumn, Row](int Value) { if (OutputEnumColumn->RowValues.IsValidIndex(Row)) { OutputEnumColumn->RowValues[Row].Value = static_cast<uint32>(Value); } }) .EnumValue_Lambda([OutputEnumColumn, Row]() { return OutputEnumColumn->RowValues.IsValidIndex(Row) ? static_cast<int32>(OutputEnumColumn->RowValues[Row].Value) : 0; })
```

<a id="sym-124639"></a>

## UE::ChooserEditor::CreateOutputEnumColumnWidget::__anon5cfb76f70302

Plugins/Chooser/Source/ChooserEditor/Private/OutputEnumColumnEditor.cpp, строка 150 · function

```
UE::ChooserEditor::CreateOutputEnumColumnWidget::__anon5cfb76f70302()
```

Лямбда AST · строки 150–168

```
149 Захват лямбды — [OutputEnumColumn]
151 Если (OutputEnumColumn)
153   Если (const UEnum* Enum = OutputEnumColumn->GetEnum())
155     Если (!Enum->HasAnyEnumFlags(EEnumFlags::Flags) && !Enum->HasMetaData(TEXT("Bitflags")))
157       Возвращает Enum->GetDisplayNameTextByValue(OutputEnumColumn->TestValue)
160     Если (OutputEnumColumn->TestValue == 0)
162       Возвращает LOCTEXT("No flags set","(None)")
164     Возвращает Enum->GetValueOrBitfieldAsDisplayNameText(OutputEnumColumn->TestValue)
167 Возвращает FText()
```

<a id="sym-124640"></a>

## UE::ChooserEditor::CreateOutputEnumColumnWidget::__anon5cfb76f70402

Plugins/Chooser/Source/ChooserEditor/Private/OutputEnumColumnEditor.cpp, строка 177 · function

```
UE::ChooserEditor::CreateOutputEnumColumnWidget::__anon5cfb76f70402(int Value)
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — [OutputEnumColumn]
178 Записывает в OutputEnumColumn->FallbackValue.Value значение static_cast<uint32>(Value)
```

<a id="sym-124641"></a>

## UE::ChooserEditor::CreateOutputEnumColumnWidget::__anon5cfb76f70502

Plugins/Chooser/Source/ChooserEditor/Private/OutputEnumColumnEditor.cpp, строка 181 · function

```
UE::ChooserEditor::CreateOutputEnumColumnWidget::__anon5cfb76f70502()
```

Лямбда AST · строки 181–183

```
180 Захват лямбды — [OutputEnumColumn, Row]
182 Возвращает OutputEnumColumn->FallbackValue.Value
```

<a id="sym-124642"></a>

## UE::ChooserEditor::CreateOutputEnumColumnWidget::__anon5cfb76f70602

Plugins/Chooser/Source/ChooserEditor/Private/OutputEnumColumnEditor.cpp, строка 190 · function

```
UE::ChooserEditor::CreateOutputEnumColumnWidget::__anon5cfb76f70602(int Value)
```

Лямбда AST · строки 190–195

```
189 Захват лямбды — [OutputEnumColumn, Row]
191 Если (OutputEnumColumn->RowValues.IsValidIndex(Row))
193   Записывает в OutputEnumColumn->RowValues[Row].Value значение static_cast<uint32>(Value)
```

<a id="sym-124643"></a>

## UE::ChooserEditor::CreateOutputEnumColumnWidget::__anon5cfb76f70702

Plugins/Chooser/Source/ChooserEditor/Private/OutputEnumColumnEditor.cpp, строка 197 · function

```
UE::ChooserEditor::CreateOutputEnumColumnWidget::__anon5cfb76f70702()
```

Лямбда AST · строки 197–199

```
196 Захват лямбды — [OutputEnumColumn, Row]
198 Возвращает OutputEnumColumn->RowValues.IsValidIndex(Row) ? static_cast<int32>(OutputEnumColumn->RowValues[Row].Value) : 0
```

<a id="sym-124644"></a>

## UE::ChooserEditor::RegisterOutputEnumWidgets

Plugins/Chooser/Source/ChooserEditor/Private/OutputEnumColumnEditor.cpp, строка 202 · function

```
void UE::ChooserEditor::RegisterOutputEnumWidgets()
```

AST · строки 202–205

```
204 Вызывает FObjectChooserWidgetFactories::RegisterColumnWidgetCreator(FOutputEnumColumn::StaticStruct(), CreateOutputEnumColumnWidget)
```

<a id="sym-124645"></a>

## UE::ChooserEditor::RegisterOutputEnumWidgets

Plugins/Chooser/Source/ChooserEditor/Private/OutputEnumColumnEditor.h, строка 9 · prototype

```
void UE::ChooserEditor::RegisterOutputEnumWidgets()
```

[Разбор связанной реализации](symbols-0125.md#sym-124644)

<a id="sym-124646"></a>

## UE::ChooserEditor::CreateOutputFloatColumnWidget

Plugins/Chooser/Source/ChooserEditor/Private/OutputFloatColumnEditor.cpp, строка 21 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateOutputFloatColumnWidget(UChooserTable * Chooser,FChooserColumnBase * Column,int Row)
```

AST · строки 21–72

```
23 Объявляет — FOutputFloatColumn* OutputFloatColumn = static_cast<FOutputFloatColumn*>(Column);
25 Если (Row == ColumnWidget_SpecialIndex_Header)
28   Объявляет — const FSlateBrush* ColumnIcon = FCoreStyle::Get().GetBrush("Icons.ArrowRight");
29   Объявляет — const FText ColumnTooltip = LOCTEXT("Output Float Tooltip", "Output Float: writes the value from cell in the result row to the bound variable");
30   Объявляет — const FText ColumnName = LOCTEXT("Output Float","Output Float");
32   Объявляет — TSharedPtr<SWidget> DebugWidget = nullptr;
33   Если (Chooser->GetEnableDebugTesting())
35     Записывает в DebugWidget значение SNew(SNumericEntryBox<float>) .IsEnabled(false) .Value_Lambda([OutputFloatColumn]() { return OutputFloatColumn->TestValue; })
40   Возвращает MakeColumnHeaderWidget(Chooser, Column, ColumnName, ColumnTooltip, ColumnIcon, DebugWidget)
42 Если (Row == ColumnWidget_SpecialIndex_Fallback)
44   Возвращает SNew(SNumericEntryBox<double>) .Value_Lambda([OutputFloatColumn]() { return OutputFloatColumn->FallbackValue; }) .OnValueCommitted_Lambda([Chooser, OutputFloatColumn](double NewValue, ETextCommit::Type CommitType) { const FScopedTransaction Transaction(LOCTEXT("Edit Float Value", "Edit Float Value")); Chooser->Modify(true); OutputFloatColumn->FallbackValue = NewValue; })
58 Возвращает SNew(SNumericEntryBox<double>) .Value_Lambda([OutputFloatColumn, Row]() { return (OutputFloatColumn->RowValues.IsValidIndex(Row)) ? OutputFloatColumn->RowValues[Row] : 0; }) .OnValueCommitted_Lambda([Chooser, OutputFloatColumn, Row](double NewValue, ETextCommit::Type CommitType) { if (OutputFloatColumn->RowValues.IsValidIndex(Row)) { const FScopedTransaction Transaction(LOCTEXT("Edit Float Value", "Edit Float Value")); Chooser->Modify(true); OutputFloatColumn->RowValues[Row] = NewValue; } })
```

<a id="sym-124647"></a>

## UE::ChooserEditor::CreateOutputFloatColumnWidget::__anon780ff0380102

Plugins/Chooser/Source/ChooserEditor/Private/OutputFloatColumnEditor.cpp, строка 37 · function

```
UE::ChooserEditor::CreateOutputFloatColumnWidget::__anon780ff0380102()
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — [OutputFloatColumn]
37 Возвращает OutputFloatColumn->TestValue
```

<a id="sym-124648"></a>

## UE::ChooserEditor::CreateOutputFloatColumnWidget::__anon780ff0380202

Plugins/Chooser/Source/ChooserEditor/Private/OutputFloatColumnEditor.cpp, строка 46 · function

```
UE::ChooserEditor::CreateOutputFloatColumnWidget::__anon780ff0380202()
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — [OutputFloatColumn]
47 Возвращает OutputFloatColumn->FallbackValue
```

<a id="sym-124649"></a>

## UE::ChooserEditor::CreateOutputFloatColumnWidget::__anon780ff0380302

Plugins/Chooser/Source/ChooserEditor/Private/OutputFloatColumnEditor.cpp, строка 50 · function

```
UE::ChooserEditor::CreateOutputFloatColumnWidget::__anon780ff0380302(double NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 50–54

```
49 Захват лямбды — [Chooser, OutputFloatColumn]
51 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Edit Float Value", "Edit Float Value"));
52 Вызывает Chooser->Modify(true)
53 Записывает в OutputFloatColumn->FallbackValue значение NewValue
```

<a id="sym-124650"></a>

## UE::ChooserEditor::CreateOutputFloatColumnWidget::__anon780ff0380402

Plugins/Chooser/Source/ChooserEditor/Private/OutputFloatColumnEditor.cpp, строка 60 · function

```
UE::ChooserEditor::CreateOutputFloatColumnWidget::__anon780ff0380402()
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — [OutputFloatColumn, Row]
61 Возвращает (OutputFloatColumn->RowValues.IsValidIndex(Row)) ? OutputFloatColumn->RowValues[Row] : 0
```

<a id="sym-124651"></a>

## UE::ChooserEditor::CreateOutputFloatColumnWidget::__anon780ff0380502

Plugins/Chooser/Source/ChooserEditor/Private/OutputFloatColumnEditor.cpp, строка 64 · function

```
UE::ChooserEditor::CreateOutputFloatColumnWidget::__anon780ff0380502(double NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 64–71

```
63 Захват лямбды — [Chooser, OutputFloatColumn, Row]
65 Если (OutputFloatColumn->RowValues.IsValidIndex(Row))
67   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Edit Float Value", "Edit Float Value"));
68   Вызывает Chooser->Modify(true)
69   Записывает в OutputFloatColumn->RowValues[Row] значение NewValue
```

<a id="sym-124652"></a>

## UE::ChooserEditor::RegisterOutputFloatWidgets

Plugins/Chooser/Source/ChooserEditor/Private/OutputFloatColumnEditor.cpp, строка 75 · function

```
void UE::ChooserEditor::RegisterOutputFloatWidgets()
```

AST · строки 75–78

```
77 Вызывает FObjectChooserWidgetFactories::RegisterColumnWidgetCreator(FOutputFloatColumn::StaticStruct(), CreateOutputFloatColumnWidget)
```

<a id="sym-124653"></a>

## UE::ChooserEditor::RegisterOutputFloatWidgets

Plugins/Chooser/Source/ChooserEditor/Private/OutputFloatColumnEditor.h, строка 9 · prototype

```
void UE::ChooserEditor::RegisterOutputFloatWidgets()
```

[Разбор связанной реализации](symbols-0125.md#sym-124652)

<a id="sym-124654"></a>

## UE::ChooserEditor::CreateOutputNameColumnWidget

Plugins/Chooser/Source/ChooserEditor/Private/OutputNameColumnEditor.cpp, строка 23 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateOutputNameColumnWidget(UChooserTable * Chooser,FChooserColumnBase * Column,int Row)
```

AST · строки 23–73

```
25 Объявляет — FChooserOutputNameColumn* OutputNameColumn = static_cast<FChooserOutputNameColumn*>(Column);
27 Если (Row == ColumnWidget_SpecialIndex_Header)
30   Объявляет — const FSlateBrush* ColumnIcon = FCoreStyle::Get().GetBrush("Icons.ArrowRight");
31   Объявляет — const FText ColumnTooltip = LOCTEXT("Output Name Tooltip", "Output Name: writes the value from cell in the result row to the bound variable");
32   Объявляет — const FText ColumnName = LOCTEXT("Output Name","Output Name");
34   Объявляет — TSharedPtr<SWidget> DebugWidget = nullptr;
35   Если (Chooser->GetEnableDebugTesting())
37     Записывает в DebugWidget значение SNew(SEditableTextBox) .IsEnabled(false) .Text_Lambda([OutputNameColumn]() { return FText::FromName(OutputNameColumn->TestValue); })
42   Возвращает MakeColumnHeaderWidget(Chooser, Column, ColumnName, ColumnTooltip, ColumnIcon, DebugWidget)
44 Если (Row == ColumnWidget_SpecialIndex_Fallback)
46   Возвращает SNew(SEditableTextBox) .Text_Lambda([OutputNameColumn]() { return FText::FromName(OutputNameColumn->FallbackValue); }) .OnTextCommitted_Lambda([Chooser, OutputNameColumn](const FText& NewValue, ETextCommit::Type CommitType) { const FScopedTransaction Transaction(LOCTEXT("Edit Name Value", "Edit Name Value")); Chooser->Modify(true); OutputNameColumn->FallbackValue = FName(NewValue.ToString()); })
59 Возвращает SNew(SEditableTextBox) .Text_Lambda([OutputNameColumn, Row]() { return OutputNameColumn->RowValues.IsValidIndex(Row) ? FText::FromName(OutputNameColumn->RowValues[Row]) : FText(); }) .OnTextCommitted_Lambda([Chooser, OutputNameColumn, Row](const FText& NewValue, ETextCommit::Type CommitType) { const FScopedTransaction Transaction(LOCTEXT("Edit Name", "Edit Name")); Chooser->Modify(true); if (OutputNameColumn->RowValues.IsValidIndex(Row)) { OutputNameColumn->RowValues[Row] = FName(NewValue.ToString()); } })
```

<a id="sym-124655"></a>

## UE::ChooserEditor::CreateOutputNameColumnWidget::__anon87c4c6030102

Plugins/Chooser/Source/ChooserEditor/Private/OutputNameColumnEditor.cpp, строка 39 · function

```
UE::ChooserEditor::CreateOutputNameColumnWidget::__anon87c4c6030102()
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — [OutputNameColumn]
39 Возвращает FText::FromName(OutputNameColumn->TestValue)
```

<a id="sym-124656"></a>

## UE::ChooserEditor::CreateOutputNameColumnWidget::__anon87c4c6030202

Plugins/Chooser/Source/ChooserEditor/Private/OutputNameColumnEditor.cpp, строка 48 · function

```
UE::ChooserEditor::CreateOutputNameColumnWidget::__anon87c4c6030202()
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [OutputNameColumn]
49 Возвращает FText::FromName(OutputNameColumn->FallbackValue)
```

<a id="sym-124657"></a>

## UE::ChooserEditor::CreateOutputNameColumnWidget::__anon87c4c6030302

Plugins/Chooser/Source/ChooserEditor/Private/OutputNameColumnEditor.cpp, строка 52 · function

```
UE::ChooserEditor::CreateOutputNameColumnWidget::__anon87c4c6030302(const FText& NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 52–56

```
51 Захват лямбды — [Chooser, OutputNameColumn]
53 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Edit Name Value", "Edit Name Value"));
54 Вызывает Chooser->Modify(true)
55 Записывает в OutputNameColumn->FallbackValue значение FName(NewValue.ToString())
```

<a id="sym-124658"></a>

## UE::ChooserEditor::CreateOutputNameColumnWidget::__anon87c4c6030402

Plugins/Chooser/Source/ChooserEditor/Private/OutputNameColumnEditor.cpp, строка 61 · function

```
UE::ChooserEditor::CreateOutputNameColumnWidget::__anon87c4c6030402()
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [OutputNameColumn, Row]
62 Возвращает OutputNameColumn->RowValues.IsValidIndex(Row) ? FText::FromName(OutputNameColumn->RowValues[Row]) : FText()
```

<a id="sym-124659"></a>

## UE::ChooserEditor::CreateOutputNameColumnWidget::__anon87c4c6030502

Plugins/Chooser/Source/ChooserEditor/Private/OutputNameColumnEditor.cpp, строка 65 · function

```
UE::ChooserEditor::CreateOutputNameColumnWidget::__anon87c4c6030502(const FText& NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 65–72

```
64 Захват лямбды — [Chooser, OutputNameColumn, Row]
66 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Edit Name", "Edit Name"));
67 Вызывает Chooser->Modify(true)
68 Если (OutputNameColumn->RowValues.IsValidIndex(Row))
70   Записывает в OutputNameColumn->RowValues[Row] значение FName(NewValue.ToString())
```

<a id="sym-124660"></a>

## UE::ChooserEditor::RegisterOutputNameWidgets

Plugins/Chooser/Source/ChooserEditor/Private/OutputNameColumnEditor.cpp, строка 75 · function

```
void UE::ChooserEditor::RegisterOutputNameWidgets()
```

AST · строки 75–78

```
77 Вызывает FObjectChooserWidgetFactories::RegisterColumnWidgetCreator(FChooserOutputNameColumn::StaticStruct(), CreateOutputNameColumnWidget)
```

<a id="sym-124661"></a>

## UE::ChooserEditor::RegisterOutputNameWidgets

Plugins/Chooser/Source/ChooserEditor/Private/OutputNameColumnEditor.h, строка 9 · prototype

```
void UE::ChooserEditor::RegisterOutputNameWidgets()
```

[Разбор связанной реализации](symbols-0125.md#sym-124660)

<a id="sym-124662"></a>

## UE::ChooserEditor::GetAllowedClass

Plugins/Chooser/Source/ChooserEditor/Private/OutputObjectColumnEditor.cpp, строка 22 · function

```
UClass * UE::ChooserEditor::GetAllowedClass(const FOutputObjectColumn * OutputObjectColumn)
```

AST · строки 22–36

```
24 Объявляет — UClass* AllowedClass = nullptr;
25 Если (const FChooserParameterObjectBase* InputValue = OutputObjectColumn->InputValue.GetPtr<FChooserParameterObjectBase>())
27   Записывает в AllowedClass значение InputValue->GetAllowedClass()
30 Если (AllowedClass == nullptr)
32   Записывает в AllowedClass значение UObject::StaticClass()
35 Возвращает AllowedClass
```

<a id="sym-124663"></a>

## UE::ChooserEditor::SOutputObjectCell::DECLARE_DELEGATE_OneParam

Plugins/Chooser/Source/ChooserEditor/Private/OutputObjectColumnEditor.cpp, строка 45 · prototype

```
UE::ChooserEditor::SOutputObjectCell::DECLARE_DELEGATE_OneParam(FOnValueSet,int)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueSet,int). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-124664"></a>

## UE::ChooserEditor::SOutputObjectCell::SLATE_BEGIN_ARGS

Plugins/Chooser/Source/ChooserEditor/Private/OutputObjectColumnEditor.cpp, строка 47 · function

```
UE::ChooserEditor::SOutputObjectCell::SLATE_BEGIN_ARGS(SOutputObjectCell)
```

AST · строки 47–48

```
48 Пустое тело функции.
```

<a id="sym-124665"></a>

## UE::ChooserEditor::SOutputObjectCell::SLATE_ARGUMENT

Plugins/Chooser/Source/ChooserEditor/Private/OutputObjectColumnEditor.cpp, строка 50 · function

```
UE::ChooserEditor::SOutputObjectCell::SLATE_ARGUMENT(UChooserTable *,Chooser)
```

Границы Ctags · строки 50–106

```
59 Если (Column)
61   Объявляет — int Row = RowIndex.Get();
62   Объявляет — UChooserTable* ContextOwner = Chooser->GetRootChooser();
64   Если (Row == ColumnWidget_SpecialIndex_Fallback)
66     Объявляет — UClass* AllowedClass = UObject::StaticClass();
67     Если (Column->InputValue.IsValid())
69       Записывает в AllowedClass значение Column->InputValue.Get<FChooserParameterObjectBase>().GetAllowedClass()
72     Объявляет — TSharedPtr<SWidget> ResultWidget = FObjectChooserWidgetFactories::CreateWidget(false, ContextOwner, FObjectChooserBase::StaticStruct(), &Column->FallbackValue.Value, AllowedClass, FChooserWidgetValueChanged(), ChooserWidgetInterface, LOCTEXT("None", "(None)"));
74     Возвращает ResultWidget. ToSharedRef()
76   Иначе
76     Если (Row == ColumnWidget_SpecialIndex_Header)
79       Объявляет — const FSlateBrush* ColumnIcon = FCoreStyle::Get().GetBrush("Icons.ArrowRight");
80       Объявляет — const FText ColumnTooltip = LOCTEXT("Output Object Tooltip", "Output Object: writes the value from cell in the result row to the bound variable");
81       Объявляет — const FText ColumnName = LOCTEXT("Output Object","Output Object");
83       Объявляет — TSharedPtr<SWidget> DebugWidget = nullptr;
85       Возвращает MakeColumnHeaderWidget(Chooser, Column, ColumnName, ColumnTooltip, ColumnIcon, DebugWidget)
88   Если (Column->RowValues.IsValidIndex(Row))
90     Объявляет — UClass* AllowedClass = UObject::StaticClass();
91     Если (Column->InputValue.IsValid())
93       Записывает в AllowedClass значение Column->InputValue.Get<FChooserParameterObjectBase>().GetAllowedClass()
96     Объявляет — TSharedPtr<SWidget> ResultWidget = FObjectChooserWidgetFactories::CreateWidget(false, ContextOwner, FObjectChooserBase::StaticStruct(), &Column->RowValues[Row].Value, AllowedClass, FChooserWidgetValueChanged(), ChooserWidgetInterface, LOCTEXT("None", "(None)"));
98     Возвращает ResultWidget. ToSharedRef()
101   Возвращает SNullWidget::NullWidget
105 Возвращает SNullWidget::NullWidget
```

<a id="sym-124666"></a>

## UE::ChooserEditor::SOutputObjectCell::UpdateWidget

Plugins/Chooser/Source/ChooserEditor/Private/OutputObjectColumnEditor.cpp, строка 108 · function

```
void UE::ChooserEditor::SOutputObjectCell::UpdateWidget()
```

AST · строки 108–111

```
110 Операция — ChildSlot[ CreateWidget() ]
```

<a id="sym-124667"></a>

## UE::ChooserEditor::SOutputObjectCell::Tick

Plugins/Chooser/Source/ChooserEditor/Private/OutputObjectColumnEditor.cpp, строка 113 · function

```
void UE::ChooserEditor::SOutputObjectCell::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 113–125

```
115 Объявляет — UClass* CurrentBaseType = nullptr;
116 Если (Column->InputValue.IsValid())
118   Записывает в CurrentBaseType значение Column->InputValue.Get<FChooserParameterObjectBase>().GetAllowedClass()
120 Если (ObjectBaseType != CurrentBaseType)
122   Вызывает UpdateWidget()
123   Записывает в ObjectBaseType значение CurrentBaseType
```

<a id="sym-124668"></a>

## UE::ChooserEditor::SOutputObjectCell::Construct

Plugins/Chooser/Source/ChooserEditor/Private/OutputObjectColumnEditor.cpp, строка 128 · function

```
void UE::ChooserEditor::SOutputObjectCell::Construct(const FArguments & InArgs)
```

AST · строки 128–147

```
130 Вызывает SetEnabled(InArgs._IsEnabled)
132 Вызывает SetCanTick(true)
133 Записывает в Column значение InArgs._Column
134 Записывает в Chooser значение InArgs._Chooser
135 Записывает в RowIndex значение InArgs._Row
136 Записывает в ChooserWidgetInterface значение InArgs._ChooserWidgetInterface
138 Если (Column)
140   Если (Column->InputValue.IsValid())
142     Записывает в ObjectBaseType значение Column->InputValue.Get<FChooserParameterObjectBase>().GetAllowedClass()
146 Вызывает UpdateWidget()
```

<a id="sym-124669"></a>

## UE::ChooserEditor::SOutputObjectCell::~SOutputObjectCell

Plugins/Chooser/Source/ChooserEditor/Private/OutputObjectColumnEditor.cpp, строка 149 · function

```
UE::ChooserEditor::SOutputObjectCell::~SOutputObjectCell()
```

AST · строки 149–151

```
150 Пустое тело функции.
```

<a id="sym-124670"></a>

## UE::ChooserEditor::CreateOutputObjectColumnWidget

Plugins/Chooser/Source/ChooserEditor/Private/OutputObjectColumnEditor.cpp, строка 163 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateOutputObjectColumnWidget(UChooserTable * Chooser,FChooserColumnBase * Column,int32 Row)
```

AST · строки 163–166

```
165 Возвращает SNew(SOutputObjectCell).Chooser(Chooser).Column(static_cast<FOutputObjectColumn*>(Column)).Row(Row)
```

<a id="sym-124671"></a>

## UE::ChooserEditor::RegisterOutputObjectWidgets

Plugins/Chooser/Source/ChooserEditor/Private/OutputObjectColumnEditor.cpp, строка 168 · function

```
void UE::ChooserEditor::RegisterOutputObjectWidgets()
```

AST · строки 168–171

```
170 Вызывает FObjectChooserWidgetFactories::RegisterColumnWidgetCreator(FOutputObjectColumn::StaticStruct(), CreateOutputObjectColumnWidget)
```

<a id="sym-124672"></a>

## UE::ChooserEditor::RegisterOutputObjectWidgets

Plugins/Chooser/Source/ChooserEditor/Private/OutputObjectColumnEditor.h, строка 9 · prototype

```
void UE::ChooserEditor::RegisterOutputObjectWidgets()
```

[Разбор связанной реализации](symbols-0125.md#sym-124671)

<a id="sym-124673"></a>

## UE::ChooserEditor::CreateOutputStructColumnWidget

Plugins/Chooser/Source/ChooserEditor/Private/OutputStructColumnEditor.cpp, строка 22 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateOutputStructColumnWidget(UChooserTable * Chooser,FChooserColumnBase * Column,int Row)
```

AST · строки 22–86

```
24 Если (Row == ColumnWidget_SpecialIndex_Header)
27   Объявляет — const FSlateBrush* ColumnIcon = FCoreStyle::Get().GetBrush("Icons.ArrowRight");
28   Объявляет — const FText ColumnTooltip = LOCTEXT("Output Struct Tooltip", "Output Struct: writes the value from cell in the result row to the bound variable");
29   Объявляет — const FText ColumnName = LOCTEXT("Output Struct","Output Struct");
31   Объявляет — TSharedPtr<SWidget> DebugWidget = nullptr;
33   Возвращает MakeColumnHeaderWidget(Chooser, Column, ColumnName, ColumnTooltip, ColumnIcon, DebugWidget, FChooserWidgetValueChanged::CreateLambda([Column]() { FOutputStructColumn* StructColumn = static_cast<FOutputStructColumn*>(Column); StructColumn->StructTypeChanged(); }) )
42 Объявляет — FOutputStructColumn* StructColumn = static_cast<FOutputStructColumn*>(Column);
44 Объявляет — TAttribute<FText> StructValueAttribute = MakeAttributeLambda([StructColumn, Row]() { const FInstancedStruct* RowValue = nullptr; if (Row == ColumnWidget_SpecialIndex_Fallback) { RowValue = &StructColumn->FallbackValue; } else { if (StructColumn->RowValues.IsValidIndex(Row)) { RowValue = &StructColumn->RowValues[Row]; } } FString Value; if (RowValue) { if (const UScriptStruct* ScriptStruct = RowValue->GetScriptStruct()) { void* DefaultStructMemory = FMemory_Alloca_Aligned(ScriptStruct->GetStructureSize(), ScriptStruct->GetMinAlignment()); ScriptStruct->InitializeStruct(DefaultStructMemory); ScriptStruct->ExportText(Value, RowValue->GetMemory(), DefaultStructMemory, nullptr, PPF_ExternalEditor, nullptr); ScriptStruct->DestroyStruct(DefaultStructMemory); return FText::FromString(Value); } } return FText::FromString(TEXT("()")); });
76 Объявляет — TSharedRef<STextBlock> TextBlock = SNew(STextBlock) .Text(StructValueAttribute);
78 Вызывает TextBlock->SetToolTipText(StructValueAttribute)
80 Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ TextBlock ]
```

<a id="sym-124674"></a>

## UE::ChooserEditor::CreateOutputStructColumnWidget::__anon4c51d5270102

Plugins/Chooser/Source/ChooserEditor/Private/OutputStructColumnEditor.cpp, строка 35 · function

```
UE::ChooserEditor::CreateOutputStructColumnWidget::__anon4c51d5270102()
```

Лямбда AST · строки 35–38

```
34 Захват лямбды — [Column]
36 Объявляет — FOutputStructColumn* StructColumn = static_cast<FOutputStructColumn*>(Column);
37 Вызывает StructColumn->StructTypeChanged()
```

<a id="sym-124675"></a>

## UE::ChooserEditor::CreateOutputStructColumnWidget::__anon4c51d5270202

Plugins/Chooser/Source/ChooserEditor/Private/OutputStructColumnEditor.cpp, строка 45 · function

```
UE::ChooserEditor::CreateOutputStructColumnWidget::__anon4c51d5270202()
```

Лямбда AST · строки 45–74

```
44 Захват лямбды — [StructColumn, Row]
46 Объявляет — const FInstancedStruct* RowValue = nullptr;
47 Если (Row == ColumnWidget_SpecialIndex_Fallback)
49   Записывает в RowValue значение &StructColumn->FallbackValue
51 Иначе
53   Если (StructColumn->RowValues.IsValidIndex(Row))
55     Записывает в RowValue значение &StructColumn->RowValues[Row]
59 Объявляет — FString Value;
60 Если (RowValue)
62   Если (const UScriptStruct* ScriptStruct = RowValue->GetScriptStruct())
64     Объявляет — void* DefaultStructMemory = FMemory_Alloca_Aligned(ScriptStruct->GetStructureSize(), ScriptStruct->GetMinAlignment());
65     Вызывает ScriptStruct->InitializeStruct(DefaultStructMemory)
66     Вызывает ScriptStruct->ExportText(Value, RowValue->GetMemory(), DefaultStructMemory, nullptr, PPF_ExternalEditor, nullptr)
67     Вызывает ScriptStruct->DestroyStruct(DefaultStructMemory)
69     Возвращает FText::FromString(Value)
73 Возвращает FText::FromString(TEXT("()"))
```

<a id="sym-124676"></a>

## UE::ChooserEditor::CreateStructPropertyWidget

Plugins/Chooser/Source/ChooserEditor/Private/OutputStructColumnEditor.cpp, строка 88 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateStructPropertyWidget(bool bReadOnly,UObject * TransactionObject,void * Value,UClass * ResultBaseClass,FChooserWidgetValueChanged ValueChanged)
```

AST · строки 88–97

```
90 Объявляет — IHasContextClass* HasContextClass = Cast<IHasContextClass>(TransactionObject);
92 Объявляет — FStructContextProperty* ContextProperty = reinterpret_cast<FStructContextProperty*>(Value);
94 Возвращает SNew(SPropertyAccessChainWidget).ContextClassOwner(HasContextClass).BindingColor("StructPinTypeColor").TypeFilter("struct") .PropertyBindingValue(&ContextProperty->Binding) .OnValueChanged(ValueChanged)
```

<a id="sym-124677"></a>

## UE::ChooserEditor::CreateStructPropertyMenus

Plugins/Chooser/Source/ChooserEditor/Private/OutputStructColumnEditor.cpp, строка 99 · function

```
void UE::ChooserEditor::CreateStructPropertyMenus(UObject * TransactionObject,const IHasContextClass * ContextClassOwner,FInstancedStruct * Parameter,FMenuBuilder & MenuBuilder,TFunction<void ()> BindingChanged)
```

AST · строки 99–102

```
101 Вызывает CreatePropertyAccessMenus<FStructContextProperty>("struct", TransactionObject, ContextClassOwner, Parameter, MenuBuilder, BindingChanged)
```

<a id="sym-124678"></a>

## UE::ChooserEditor::RegisterStructWidgets

Plugins/Chooser/Source/ChooserEditor/Private/OutputStructColumnEditor.cpp, строка 104 · function

```
void UE::ChooserEditor::RegisterStructWidgets()
```

AST · строки 104–109

```
106 Вызывает FObjectChooserWidgetFactories::RegisterParameterMenuCreator(FChooserParameterStructBase::StaticStruct(), CreateStructPropertyMenus)
107 Вызывает FObjectChooserWidgetFactories::RegisterWidgetCreator(FStructContextProperty::StaticStruct(), CreateStructPropertyWidget)
108 Вызывает FObjectChooserWidgetFactories::RegisterColumnWidgetCreator(FOutputStructColumn::StaticStruct(), CreateOutputStructColumnWidget)
```

<a id="sym-124679"></a>

## UE::ChooserEditor::RegisterStructWidgets

Plugins/Chooser/Source/ChooserEditor/Private/OutputStructColumnEditor.h, строка 9 · prototype

```
void UE::ChooserEditor::RegisterStructWidgets()
```

[Разбор связанной реализации](symbols-0125.md#sym-124678)

<a id="sym-124680"></a>

## UE::ChooserEditor::FPropertyAccessChainCustomization::CustomizeHeader

Plugins/Chooser/Source/ChooserEditor/Private/PropertyAccessChainCustomization.cpp, строка 21 · function

```
void UE::ChooserEditor::FPropertyAccessChainCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 21–96

```
23 Объявляет — FProperty* Property = PropertyHandle->GetProperty();
25 Объявляет — UClass* ContextClass = nullptr;
26 Объявляет — static FName TypeMetaData = "BindingType";
27 Объявляет — static FName ColorMetaData = "BindingColor";
28 Объявляет — static FName AllowFunctionsMetaData = "BindingAllowFunctions";
30 Объявляет — FString TypeFilter = PropertyHandle->GetMetaData(TypeMetaData);
31 Объявляет — FString BindingColor = PropertyHandle->GetMetaData(ColorMetaData);
32 Объявляет — FString BindingAllowFunctions = PropertyHandle->GetMetaData(AllowFunctionsMetaData);
33 Объявляет — bool AllowFunctions = BindingAllowFunctions.ToBool();
36 Объявляет — TArray<UObject*> OuterObjects;
37 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
38 Объявляет — UObject* OuterObject = OuterObjects[0];
40 Цикл с условием — while (OuterObject && !OuterObject->Implements<UHasContextClass>())
42   Записывает в OuterObject значение OuterObject->GetOuter()
45 Объявляет — IHasContextClass* HasContext = nullptr;
46 Если (OuterObject)
48   Записывает в HasContext значение static_cast<IHasContextClass*>(OuterObject->GetInterfaceAddress(UHasContextClass::StaticClass()))
51 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SPropertyAccessChainWidget).ContextClassOwner(HasContext).TypeFilter(TypeFilter).BindingColor(BindingColor).AllowFunctions(AllowFunctions) .PropertyBindingValue_Lambda([PropertyHandle]() { void* data; PropertyHandle->GetValueData(data); return reinterpret_cast<FChooserPropertyBinding*>(data); }) .OnAddBinding_Lambda([PropertyHandle, this, HasContext, TypeFilter](FName /*InPropertyName*/, const TArray<FBindingChainElement>& InBindingChain) { UObject* TransactionObject = Cast<UObject>(HasContext); const FScopedTransaction Transaction(NSLOCTEXT("PropertyAccessChainCustomization", "Set Binding", "Set Binding")); TArray<UObject*> OuterObjects; PropertyHandle->GetOuterObjects(OuterObjects); for (UObject* OuterObject : OuterObjects) { OuterObject->Modify(); } if (FStructProperty* StructProperty = CastField<FStructProperty>(PropertyHandle->GetProperty())) { if (StructProperty->Struct->IsChildOf(FChooserPropertyBinding::StaticStruct())) { TArray<void*> PropertyDatas; PropertyHandle->AccessRawData(PropertyDatas); for (void* PropertyData : PropertyDatas) { SPropertyAccessChainWidget::SetPropertyBinding(HasContext, InBindingChain, *static_cast<FChooserPropertyBinding*>(PropertyData)); } } } PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet); }) ]
```

<a id="sym-124681"></a>

## UE::ChooserEditor::FPropertyAccessChainCustomization::CustomizeHeader::__anon149672af0102

Plugins/Chooser/Source/ChooserEditor/Private/PropertyAccessChainCustomization.cpp, строка 60 · function

```
UE::ChooserEditor::FPropertyAccessChainCustomization::CustomizeHeader::__anon149672af0102()
```

Лямбда AST · строки 60–64

```
59 Захват лямбды — [PropertyHandle]
61 Объявляет — void* data;
62 Вызывает PropertyHandle->GetValueData(data)
63 Возвращает reinterpret_cast<FChooserPropertyBinding*>(data)
```

<a id="sym-124682"></a>

## UE::ChooserEditor::FPropertyAccessChainCustomization::CustomizeHeader::__anon149672af0202

Plugins/Chooser/Source/ChooserEditor/Private/PropertyAccessChainCustomization.cpp, строка 66 · function

```
UE::ChooserEditor::FPropertyAccessChainCustomization::CustomizeHeader::__anon149672af0202(FName , const TArray<FBindingChainElement>& InBindingChain)
```

Лямбда AST · строки 66–94

```
65 Захват лямбды — [PropertyHandle, this, HasContext, TypeFilter]
68 Объявляет — UObject* TransactionObject = Cast<UObject>(HasContext);
70 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("PropertyAccessChainCustomization", "Set Binding", "Set Binding"));
72 Объявляет — TArray<UObject*> OuterObjects;
73 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
74 Перебор — for (UObject* OuterObject : OuterObjects)
76   Вызывает OuterObject->Modify()
80 Если (FStructProperty* StructProperty = CastField<FStructProperty>(PropertyHandle->GetProperty()))
82   Если (StructProperty->Struct->IsChildOf(FChooserPropertyBinding::StaticStruct()))
84     Объявляет — TArray<void*> PropertyDatas;
85     Вызывает PropertyHandle->AccessRawData(PropertyDatas)
86     Перебор — for (void* PropertyData : PropertyDatas)
88       Вызывает SPropertyAccessChainWidget::SetPropertyBinding(HasContext, InBindingChain, *static_cast<FChooserPropertyBinding*>(PropertyData))
93 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-124683"></a>

## UE::ChooserEditor::FPropertyAccessChainCustomization::CustomizeChildren

Plugins/Chooser/Source/ChooserEditor/Private/PropertyAccessChainCustomization.cpp, строка 98 · function

```
void UE::ChooserEditor::FPropertyAccessChainCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 98–100

```
99 Пустое тело функции.
```

<a id="sym-124684"></a>

## UE::ChooserEditor::FPropertyAccessChainCustomization::FPropertyAccessChainCustomization

Plugins/Chooser/Source/ChooserEditor/Private/PropertyAccessChainCustomization.h, строка 13 · function

```
UE::ChooserEditor::FPropertyAccessChainCustomization::FPropertyAccessChainCustomization()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-124685"></a>

## UE::ChooserEditor::FPropertyAccessChainCustomization::CustomizeHeader

Plugins/Chooser/Source/ChooserEditor/Private/PropertyAccessChainCustomization.h, строка 16 · prototype

```
void UE::ChooserEditor::FPropertyAccessChainCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0125.md#sym-124680)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-124686"></a>

## UE::ChooserEditor::FPropertyAccessChainCustomization::CustomizeChildren

Plugins/Chooser/Source/ChooserEditor/Private/PropertyAccessChainCustomization.h, строка 17 · prototype

```
void UE::ChooserEditor::FPropertyAccessChainCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0125.md#sym-124683)

<a id="sym-124687"></a>

## UE::ChooserEditor::CreateRandomizeColumnWidget

Plugins/Chooser/Source/ChooserEditor/Private/RandomizeColumnEditor.cpp, строка 22 · function

```
TSharedRef<SWidget> UE::ChooserEditor::CreateRandomizeColumnWidget(UChooserTable * Chooser,FChooserColumnBase * Column,int Row)
```

AST · строки 22–71

```
24 Объявляет — FRandomizeColumn* RandomizeColumn = static_cast<FRandomizeColumn*>(Column);
26 Если (Row == ColumnWidget_SpecialIndex_Fallback)
28   Возвращает SNullWidget::NullWidget
30 Если (Row == ColumnWidget_SpecialIndex_Header)
33   Объявляет — const FSlateBrush* ColumnIcon = FAppStyle::Get().GetBrush("Icons.Help");
34   Объявляет — const FText ColumnTooltip = LOCTEXT("Randomize Tooltip", "Randomize: randomly selects a single result from the rows which passed all other columns, or the rows with equal, minimum cost, for cost based columns.  Optional Randomization Context variable binding can be used to reduce (or eliminate) the probability of selecting the same entry twice in a row.");
35   Объявляет — const FText ColumnName = LOCTEXT("Randomize","Randomize");
37   Объявляет — TSharedPtr<SWidget> DebugWidget = nullptr;
39   Возвращает MakeColumnHeaderWidget(Chooser, Column, ColumnName, ColumnTooltip, ColumnIcon, DebugWidget)
43 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot().FillWidth(1) + SHorizontalBox::Slot().AutoWidth() [ SNew(SBox).WidthOverride(75).Content() [ SNew(SNumericEntryBox<float>) .Value_Lambda([RandomizeColumn, Row]() { if (!RandomizeColumn->RowValues.IsValidIndex(Row)) { return 0.0f; } return RandomizeColumn->RowValues[Row]; }) .OnValueCommitted_Lambda([Chooser, Row, RandomizeColumn](float Value, ETextCommit::Type CommitType) { if (RandomizeColumn->RowValues.IsValidIndex(Row)) { const FScopedTransaction Transaction(LOCTEXT("Edit Randomize Cell Data", "Edit Randomize Cell Data")); Chooser->Modify(true); RandomizeColumn->RowValues[Row] = FMath::Max(Value, 0.0); } }) ] ] + SHorizontalBox::Slot().FillWidth(1)
```

<a id="sym-124688"></a>

## UE::ChooserEditor::CreateRandomizeColumnWidget::__anonadc4d65a0102

Plugins/Chooser/Source/ChooserEditor/Private/RandomizeColumnEditor.cpp, строка 52 · function

```
UE::ChooserEditor::CreateRandomizeColumnWidget::__anonadc4d65a0102()
```

Лямбда AST · строки 52–58

```
51 Захват лямбды — [RandomizeColumn, Row]
53 Если (!RandomizeColumn->RowValues.IsValidIndex(Row))
55   Возвращает 0.0f
57 Возвращает RandomizeColumn->RowValues[Row]
```

<a id="sym-124689"></a>

## UE::ChooserEditor::CreateRandomizeColumnWidget::__anonadc4d65a0202

Plugins/Chooser/Source/ChooserEditor/Private/RandomizeColumnEditor.cpp, строка 60 · function

```
UE::ChooserEditor::CreateRandomizeColumnWidget::__anonadc4d65a0202(float Value, ETextCommit::Type CommitType)
```

Лямбда AST · строки 60–67

```
59 Захват лямбды — [Chooser, Row, RandomizeColumn]
61 Если (RandomizeColumn->RowValues.IsValidIndex(Row))
63   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Edit Randomize Cell Data", "Edit Randomize Cell Data"));
64   Вызывает Chooser->Modify(true)
65   Записывает в RandomizeColumn->RowValues[Row] значение FMath::Max(Value, 0.0)
```

<a id="sym-124690"></a>

## UE::ChooserEditor::RegisterRandomizeWidgets

Plugins/Chooser/Source/ChooserEditor/Private/RandomizeColumnEditor.cpp, строка 73 · function

```
void UE::ChooserEditor::RegisterRandomizeWidgets()
```

AST · строки 73–76

```
75 Вызывает FObjectChooserWidgetFactories::RegisterColumnWidgetCreator(FRandomizeColumn::StaticStruct(), CreateRandomizeColumnWidget)
```

<a id="sym-124691"></a>

## UE::ChooserEditor::RegisterRandomizeWidgets

Plugins/Chooser/Source/ChooserEditor/Private/RandomizeColumnEditor.h, строка 9 · prototype

```
void UE::ChooserEditor::RegisterRandomizeWidgets()
```

[Разбор связанной реализации](symbols-0125.md#sym-124690)

<a id="sym-124692"></a>

## FRewindDebuggerChooser::FRewindDebuggerChooser

Plugins/Chooser/Source/ChooserEditor/Private/RewindDebuggerChooser.cpp, строка 12 · function

```
FRewindDebuggerChooser::FRewindDebuggerChooser()
```

AST · строки 12–15

```
13 Пустое тело функции.
```

<a id="sym-124693"></a>

## FRewindDebuggerChooser::Update

Plugins/Chooser/Source/ChooserEditor/Private/RewindDebuggerChooser.cpp, строка 17 · function

```
void FRewindDebuggerChooser::Update(float DeltaTime,IRewindDebugger * RewindDebugger)
```

AST · строки 17–120

```
19 Объявляет — const TraceServices::IAnalysisSession* AnalysisSession = RewindDebugger->GetAnalysisSession();
20 Объявляет — const FChooserProvider* ChooserProvider = AnalysisSession->ReadProvider<FChooserProvider>(FChooserProvider::ProviderName);
21 Объявляет — const IGameplayProvider* GameplayProvider = AnalysisSession->ReadProvider<IGameplayProvider>("GameplayProvider");
22 Если (!ChooserProvider || !GameplayProvider)
24   Завершает вызов без значения
27 Объявляет — const float CurrentTraceTime = IRewindDebugger::Instance()->CurrentTraceTime();
29 Объявляет — bool bFrameFound;
30 Объявляет — TraceServices::FFrame Frame;
32 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession);
33 Объявляет — const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(*AnalysisSession);
34 Записывает в bFrameFound значение FrameProvider.GetFrameFromTime(TraceFrameType_Game, CurrentTraceTime, Frame)
37 Если (bFrameFound)
39   Объявляет — TraceServices::FProviderReadScopeLock ChooserProviderReadScope(*ChooserProvider);
40   Объявляет — TraceServices::FProviderReadScopeLock GameplayProviderReadScope(*GameplayProvider);
41   Вызывает ChooserProvider->EnumerateChooserEvaluationTimelines([GameplayProvider, ChooserProvider, RewindDebugger, Frame](uint64 OwnerId, const FChooserProvider::ChooserEvaluationTimeline& ChooserEvaluationTimeline) { double StartTime = RewindDebugger->GetScrubTime(); double EndTime = StartTime + Frame.EndTime - Frame.StartTime; ChooserEvaluationTimeline.EnumerateEvents(StartTime, EndTime, [RewindDebugger, GameplayProvider, ChooserProvider, StartTime, EndTime, OwnerId](double InStartTime, double InEndTime, uint32 InDepth, const FChooserEvaluationData& ChooserEvaluationData) { const FObjectInfo& ChooserInfo = GameplayProvider->GetObjectInfo(ChooserEvaluationData.ChooserId); if (UChooserTable* Chooser = FindObject<UChooserTable>(nullptr, ChooserInfo.PathName)) { const FObjectInfo& ContextObjectInfo = GameplayProvider->GetObjectInfo(OwnerId); FString DebugName = ContextObjectInfo.Name; if (const FObjectInfo* ActorInfo = RewindDebugger->FindTypedOuterInfo<AActor>(GameplayProvider, OwnerId)) { DebugName += " in " + FString(ActorInfo->Name); } if (const FWorldInfo* WorldInfo = GameplayProvider->FindWorldInfoFromObject(OwnerId)) { const FObjectInfo& WorldObjectInfo = GameplayProvider->GetObjectInfo(WorldInfo->Id); if (WorldInfo->Type == FWorldInfo::EType::EditorPreview) { DebugName += " (Preview)"; } else if (WorldInfo->NetMode == FWorldInfo::ENetMode::DedicatedServer) { DebugName += " (Server)"; } else if (WorldInfo->NetMode == FWorldInfo::ENetMode::Client) { DebugName += FString(" (Client ") + FString::FromInt(WorldInfo->PIEInstanceId) + ")"; } } // add to recent context objects list, so that this object is selectable as a target in the chooser editor Chooser->AddRecentContextObject(DebugName); UChooserTable* RootChooser = Chooser->GetRootChooser(); if (RootChooser->HasDebugTarget()) { if (RootChooser->GetDebugTargetName() == DebugName) { Chooser->SetDebugSelectedRows(ChooserEvaluationData.SelectedIndices); Chooser->SetDebugTestValuesValid(true); ChooserProvider->ReadChooserValueTimeline(OwnerId, [StartTime, EndTime, Chooser, &ChooserEvaluationData](const FChooserProvider::ChooserValueTimeline& ValueTimeline) { ValueTimeline.EnumerateEvents(StartTime,EndTime,[Chooser, ChooserEvaluationData](double StartTime, double EndTime, uint32 Depth, const FChooserValueData& ValueData) { if (ChooserEvaluationData.ChooserId == ValueData.ChooserId) { for(FInstancedStruct& ColumnStruct : Chooser->ColumnsStructs) { FChooserColumnBase& Column = ColumnStruct.GetMutable<FChooserColumnBase>(); if (const FChooserParameterBase* InputValue = Column.GetInputValue()) { if (ValueData.Key == InputValue->GetDebugName()) { Column.SetTestValue(ValueData.Value); } } } } return TraceServices::EEventEnumerate::Continue; }); }); } } } return TraceServices::EEventEnumerate::Continue; }); })
```

<a id="sym-124694"></a>

## FRewindDebuggerChooser::Update::__anon4e78633d0102

Plugins/Chooser/Source/ChooserEditor/Private/RewindDebuggerChooser.cpp, строка 42 · function

```
FRewindDebuggerChooser::Update::__anon4e78633d0102(uint64 OwnerId, const FChooserProvider::ChooserEvaluationTimeline& ChooserEvaluationTimeline)
```

Лямбда AST · строки 42–118

```
41 Захват лямбды — [GameplayProvider, ChooserProvider, RewindDebugger, Frame]
43 Объявляет — double StartTime = RewindDebugger->GetScrubTime();
44 Объявляет — double EndTime = StartTime + Frame.EndTime - Frame.StartTime;
46 Вызывает ChooserEvaluationTimeline.EnumerateEvents(StartTime, EndTime, [RewindDebugger, GameplayProvider, ChooserProvider, StartTime, EndTime, OwnerId](double InStartTime, double InEndTime, uint32 InDepth, const FChooserEvaluationData& ChooserEvaluationData) { const FObjectInfo& ChooserInfo = GameplayProvider->GetObjectInfo(ChooserEvaluationData.ChooserId); if (UChooserTable* Chooser = FindObject<UChooserTable>(nullptr, ChooserInfo.PathName)) { const FObjectInfo& ContextObjectInfo = GameplayProvider->GetObjectInfo(OwnerId); FString DebugName = ContextObjectInfo.Name; if (const FObjectInfo* ActorInfo = RewindDebugger->FindTypedOuterInfo<AActor>(GameplayProvider, OwnerId)) { DebugName += " in " + FString(ActorInfo->Name); } if (const FWorldInfo* WorldInfo = GameplayProvider->FindWorldInfoFromObject(OwnerId)) { const FObjectInfo& WorldObjectInfo = GameplayProvider->GetObjectInfo(WorldInfo->Id); if (WorldInfo->Type == FWorldInfo::EType::EditorPreview) { DebugName += " (Preview)"; } else if (WorldInfo->NetMode == FWorldInfo::ENetMode::DedicatedServer) { DebugName += " (Server)"; } else if (WorldInfo->NetMode == FWorldInfo::ENetMode::Client) { DebugName += FString(" (Client ") + FString::FromInt(WorldInfo->PIEInstanceId) + ")"; } } // add to recent context objects list, so that this object is selectable as a target in the chooser editor Chooser->AddRecentContextObject(DebugName); UChooserTable* RootChooser = Chooser->GetRootChooser(); if (RootChooser->HasDebugTarget()) { if (RootChooser->GetDebugTargetName() == DebugName) { Chooser->SetDebugSelectedRows(ChooserEvaluationData.SelectedIndices); Chooser->SetDebugTestValuesValid(true); ChooserProvider->ReadChooserValueTimeline(OwnerId, [StartTime, EndTime, Chooser, &ChooserEvaluationData](const FChooserProvider::ChooserValueTimeline& ValueTimeline) { ValueTimeline.EnumerateEvents(StartTime,EndTime,[Chooser, ChooserEvaluationData](double StartTime, double EndTime, uint32 Depth, const FChooserValueData& ValueData) { if (ChooserEvaluationData.ChooserId == ValueData.ChooserId) { for(FInstancedStruct& ColumnStruct : Chooser->ColumnsStructs) { FChooserColumnBase& Column = ColumnStruct.GetMutable<FChooserColumnBase>(); if (const FChooserParameterBase* InputValue = Column.GetInputValue()) { if (ValueData.Key == InputValue->GetDebugName()) { Column.SetTestValue(ValueData.Value); } } } } return TraceServices::EEventEnumerate::Continue; }); }); } } } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-124695"></a>

## FRewindDebuggerChooser::Update::__anon4e78633d0102::__anon4e78633d0202

Plugins/Chooser/Source/ChooserEditor/Private/RewindDebuggerChooser.cpp, строка 47 · function

```
FRewindDebuggerChooser::Update::__anon4e78633d0102::__anon4e78633d0202(double InStartTime, double InEndTime, uint32 InDepth, const FChooserEvaluationData& ChooserEvaluationData)
```

Лямбда AST · строки 47–115

```
46 Захват лямбды — [RewindDebugger, GameplayProvider, ChooserProvider, StartTime, EndTime, OwnerId]
48 Объявляет — const FObjectInfo& ChooserInfo = GameplayProvider->GetObjectInfo(ChooserEvaluationData.ChooserId);
50 Если (UChooserTable* Chooser = FindObject<UChooserTable>(nullptr, ChooserInfo.PathName))
52   Объявляет — const FObjectInfo& ContextObjectInfo = GameplayProvider->GetObjectInfo(OwnerId);
53   Объявляет — FString DebugName = ContextObjectInfo.Name;
55   Если (const FObjectInfo* ActorInfo = RewindDebugger->FindTypedOuterInfo<AActor>(GameplayProvider, OwnerId))
57     Обновляет DebugName операцией += с " in " + FString(ActorInfo->Name)
60   Если (const FWorldInfo* WorldInfo = GameplayProvider->FindWorldInfoFromObject(OwnerId))
62     Объявляет — const FObjectInfo& WorldObjectInfo = GameplayProvider->GetObjectInfo(WorldInfo->Id);
64     Если (WorldInfo->Type == FWorldInfo::EType::EditorPreview)
66       Обновляет DebugName операцией += с " (Preview)"
68     Иначе
68       Если (WorldInfo->NetMode == FWorldInfo::ENetMode::DedicatedServer)
70         Обновляет DebugName операцией += с " (Server)"
72       Иначе
72         Если (WorldInfo->NetMode == FWorldInfo::ENetMode::Client)
74           Обновляет DebugName операцией += с FString(" (Client ") + FString::FromInt(WorldInfo->PIEInstanceId) + ")"
79   Вызывает Chooser->AddRecentContextObject(DebugName)
81   Объявляет — UChooserTable* RootChooser = Chooser->GetRootChooser();
82   Если (RootChooser->HasDebugTarget())
84     Если (RootChooser->GetDebugTargetName() == DebugName)
86       Вызывает Chooser->SetDebugSelectedRows(ChooserEvaluationData.SelectedIndices)
87       Вызывает Chooser->SetDebugTestValuesValid(true)
89       Вызывает ChooserProvider->ReadChooserValueTimeline(OwnerId, [StartTime, EndTime, Chooser, &ChooserEvaluationData](const FChooserProvider::ChooserValueTimeline& ValueTimeline) { ValueTimeline.EnumerateEvents(StartTime,EndTime,[Chooser, ChooserEvaluationData](double StartTime, double EndTime, uint32 Depth, const FChooserValueData& ValueData) { if (ChooserEvaluationData.ChooserId == ValueData.ChooserId) { for(FInstancedStruct& ColumnStruct : Chooser->ColumnsStructs) { FChooserColumnBase& Column = ColumnStruct.GetMutable<FChooserColumnBase>(); if (const FChooserParameterBase* InputValue = Column.GetInputValue()) { if (ValueData.Key == InputValue->GetDebugName()) { Column.SetTestValue(ValueData.Value); } } } } return TraceServices::EEventEnumerate::Continue; }); })
114 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-124696"></a>

## FRewindDebuggerChooser::Update::__anon4e78633d0102::__anon4e78633d0202::__anon4e78633d0302

Plugins/Chooser/Source/ChooserEditor/Private/RewindDebuggerChooser.cpp, строка 90 · function

```
FRewindDebuggerChooser::Update::__anon4e78633d0102::__anon4e78633d0202::__anon4e78633d0302(const FChooserProvider::ChooserValueTimeline& ValueTimeline)
```

Лямбда AST · строки 90–109

```
89 Захват лямбды — [StartTime, EndTime, Chooser, &ChooserEvaluationData]
91 Вызывает ValueTimeline.EnumerateEvents(StartTime,EndTime,[Chooser, ChooserEvaluationData](double StartTime, double EndTime, uint32 Depth, const FChooserValueData& ValueData) { if (ChooserEvaluationData.ChooserId == ValueData.ChooserId) { for(FInstancedStruct& ColumnStruct : Chooser->ColumnsStructs) { FChooserColumnBase& Column = ColumnStruct.GetMutable<FChooserColumnBase>(); if (const FChooserParameterBase* InputValue = Column.GetInputValue()) { if (ValueData.Key == InputValue->GetDebugName()) { Column.SetTestValue(ValueData.Value); } } } } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-124697"></a>

## FRewindDebuggerChooser::Update::__anon4e78633d0102::__anon4e78633d0202::__anon4e78633d0302::__anon4e78633d0402

Plugins/Chooser/Source/ChooserEditor/Private/RewindDebuggerChooser.cpp, строка 92 · function

```
FRewindDebuggerChooser::Update::__anon4e78633d0102::__anon4e78633d0202::__anon4e78633d0302::__anon4e78633d0402(double StartTime, double EndTime, uint32 Depth, const FChooserValueData& ValueData)
```

Лямбда AST · строки 92–108

```
91 Захват лямбды — [Chooser, ChooserEvaluationData]
93 Если (ChooserEvaluationData.ChooserId == ValueData.ChooserId)
95   Перебор — for(FInstancedStruct& ColumnStruct : Chooser->ColumnsStructs)
97     Объявляет — FChooserColumnBase& Column = ColumnStruct.GetMutable<FChooserColumnBase>();
98     Если (const FChooserParameterBase* InputValue = Column.GetInputValue())
100       Если (ValueData.Key == InputValue->GetDebugName())
102         Вызывает Column.SetTestValue(ValueData.Value)
107 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-124698"></a>

## FRewindDebuggerChooser::FRewindDebuggerChooser

Plugins/Chooser/Source/ChooserEditor/Private/RewindDebuggerChooser.h, строка 13 · prototype

```
FRewindDebuggerChooser::FRewindDebuggerChooser()
```

[Разбор связанной реализации](symbols-0125.md#sym-124692)

<a id="sym-124699"></a>

## FRewindDebuggerChooser::~FRewindDebuggerChooser

Plugins/Chooser/Source/ChooserEditor/Private/RewindDebuggerChooser.h, строка 14 · prototype

```
FRewindDebuggerChooser::~FRewindDebuggerChooser()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-124700"></a>

## FRewindDebuggerChooser::Update

Plugins/Chooser/Source/ChooserEditor/Private/RewindDebuggerChooser.h, строка 16 · prototype

```
void FRewindDebuggerChooser::Update(float DeltaTime,IRewindDebugger * RewindDebugger)
```

[Разбор связанной реализации](symbols-0125.md#sym-124693)

<a id="sym-124701"></a>

## FRewindDebuggerChooser::GetName

Plugins/Chooser/Source/ChooserEditor/Private/RewindDebuggerChooser.h, строка 17 · function

```
FString FRewindDebuggerChooser::GetName()
```

Возвращает результат TEXT с аргументами "ChooserDebugger". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает TEXT("ChooserDebugger")
```

<a id="sym-124702"></a>

## UE::ChooserEditor::FChooserColumnDragDropOp::New

Plugins/Chooser/Source/ChooserEditor/Private/SChooserColumnHandle.cpp, строка 14 · function

```
TSharedRef<FChooserColumnDragDropOp> UE::ChooserEditor::FChooserColumnDragDropOp::New(TSharedPtr<FChooserTableViewModel> InViewModel,uint32 InColumnIndex)
```

AST · строки 14–25

```
16 Объявляет — TSharedRef<FChooserColumnDragDropOp> Operation = MakeShareable(new FChooserColumnDragDropOp());
17 Записывает в Operation->ChooserViewModel значение InViewModel
18 Записывает в Operation->ColumnIndex значение InColumnIndex
19 Записывает в Operation->DefaultHoverText значение LOCTEXT("Chooser Column", "Chooser Column")
20 Записывает в Operation->CurrentHoverText значение Operation->DefaultHoverText
22 Вызывает Operation->Construct()
24 Возвращает Operation
```

<a id="sym-124703"></a>

## UE::ChooserEditor::SChooserColumnHandle::Construct

Plugins/Chooser/Source/ChooserEditor/Private/SChooserColumnHandle.cpp, строка 27 · function

```
void UE::ChooserEditor::SChooserColumnHandle::Construct(const FArguments & InArgs)
```

AST · строки 27–70

```
29 Записывает в TableHasFocus значение InArgs._TableHasFocus
30 Записывает в ChooserViewModel значение InArgs._ViewModel
31 Вызывает check(ChooserViewModel)
32 Записывает в ColumnIndex значение InArgs._ColumnIndex
33 Записывает в bNoDropAfter значение InArgs._NoDropAfter
35 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SColorBlock).Color_Lambda([this](){ return TableHasFocus.Get() ? FStyleColors::Select.GetSpecifiedColor() : FStyleColors::SelectInactive.GetSpecifiedColor(); } ) .Visibility_Lambda( [this]() { if (ChooserViewModel->IsColumnSelected(ColumnIndex)) { return EVisibility::Visible; } return EVisibility::Hidden; }) ] + SOverlay::Slot() [ InArgs._Content.Widget ] + SOverlay::Slot().HAlign(HAlign_Right) [ SNew(SSeparator).Orientation(Orient_Vertical) .SeparatorImage(FAppStyle::GetBrush("PropertyEditor.VerticalDottedLine")) .ColorAndOpacity_Lambda([this]() { return FSlateColor(bDropSupported ? EStyleColor::Select : EStyleColor::Error); }) .Visibility_Lambda([this]() { return bDragActive && !bDropBefore ? EVisibility::Visible : EVisibility::Hidden; }) ] + SOverlay::Slot().HAlign(HAlign_Left) [ SNew(SSeparator).Orientation(Orient_Vertical) .SeparatorImage(FAppStyle::GetBrush("PropertyEditor.VerticalDottedLine")) .ColorAndOpacity_Lambda([this]() { return FSlateColor(bDropSupported ? EStyleColor::Select : EStyleColor::Error); }) .Visibility_Lambda([this]() { return bDragActive && bDropBefore ? EVisibility::Visible : EVisibility::Hidden; }) ] ]
```

<a id="sym-124704"></a>

## UE::ChooserEditor::SChooserColumnHandle::Construct::__anonf411075c0102

Plugins/Chooser/Source/ChooserEditor/Private/SChooserColumnHandle.cpp, строка 40 · function

```
UE::ChooserEditor::SChooserColumnHandle::Construct::__anonf411075c0102()
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — [this]
40 Возвращает TableHasFocus.Get() ? FStyleColors::Select.GetSpecifiedColor() : FStyleColors::SelectInactive.GetSpecifiedColor()
```

<a id="sym-124705"></a>

## UE::ChooserEditor::SChooserColumnHandle::Construct::__anonf411075c0202

Plugins/Chooser/Source/ChooserEditor/Private/SChooserColumnHandle.cpp, строка 43 · function

```
UE::ChooserEditor::SChooserColumnHandle::Construct::__anonf411075c0202()
```

Лямбда AST · строки 43–49

```
42 Захват лямбды — [this]
44 Если (ChooserViewModel->IsColumnSelected(ColumnIndex))
46   Возвращает EVisibility::Visible
48 Возвращает EVisibility::Hidden
```

<a id="sym-124706"></a>

## UE::ChooserEditor::SChooserColumnHandle::Construct::__anonf411075c0302

Plugins/Chooser/Source/ChooserEditor/Private/SChooserColumnHandle.cpp, строка 59 · function

```
UE::ChooserEditor::SChooserColumnHandle::Construct::__anonf411075c0302()
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — [this]
59 Возвращает FSlateColor(bDropSupported ? EStyleColor::Select : EStyleColor::Error)
```

<a id="sym-124707"></a>

## UE::ChooserEditor::SChooserColumnHandle::Construct::__anonf411075c0402

Plugins/Chooser/Source/ChooserEditor/Private/SChooserColumnHandle.cpp, строка 60 · function

```
UE::ChooserEditor::SChooserColumnHandle::Construct::__anonf411075c0402()
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — [this]
60 Возвращает bDragActive && !bDropBefore ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-124708"></a>

## UE::ChooserEditor::SChooserColumnHandle::Construct::__anonf411075c0502

Plugins/Chooser/Source/ChooserEditor/Private/SChooserColumnHandle.cpp, строка 66 · function

```
UE::ChooserEditor::SChooserColumnHandle::Construct::__anonf411075c0502()
```

Лямбда AST · строки 66–66

```
66 Захват лямбды — [this]
66 Возвращает FSlateColor(bDropSupported ? EStyleColor::Select : EStyleColor::Error)
```

<a id="sym-124709"></a>

## UE::ChooserEditor::SChooserColumnHandle::Construct::__anonf411075c0602

Plugins/Chooser/Source/ChooserEditor/Private/SChooserColumnHandle.cpp, строка 67 · function

```
UE::ChooserEditor::SChooserColumnHandle::Construct::__anonf411075c0602()
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — [this]
67 Возвращает bDragActive && bDropBefore ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-124710"></a>

## UE::ChooserEditor::SChooserColumnHandle::OnMouseButtonDown

Plugins/Chooser/Source/ChooserEditor/Private/SChooserColumnHandle.cpp, строка 72 · function

```
FReply UE::ChooserEditor::SChooserColumnHandle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 72–88

```
74 Вызывает ChooserViewModel->SelectColumn(ChooserViewModel->GetChooser(), ColumnIndex)
77 Если (MouseEvent.GetEffectingButton() != EKeys::RightMouseButton && !MouseEvent.IsControlDown() && !MouseEvent.IsShiftDown() && ChooserViewModel->IsColumnSelected(ColumnIndex))
80   Объявляет — UChooserTable* Chooser = ChooserViewModel->GetChooser();
81   Если (!Chooser->ColumnsStructs[ColumnIndex].GetPtr<FRandomizeColumn>())
83     Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
87 Возвращает SCompoundWidget::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-124711"></a>

## UE::ChooserEditor::SChooserColumnHandle::OnDragDetected

Plugins/Chooser/Source/ChooserEditor/Private/SChooserColumnHandle.cpp, строка 90 · function

```
FReply UE::ChooserEditor::SChooserColumnHandle::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 90–97

```
93 Вызывает ChooserViewModel->ClearSelectedColumn()
95 Объявляет — TSharedRef<FChooserColumnDragDropOp> DragDropOp = FChooserColumnDragDropOp::New(ChooserViewModel, ColumnIndex);
96 Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
```

<a id="sym-124712"></a>

## UE::ChooserEditor::SChooserColumnHandle::OnDragEnter

Plugins/Chooser/Source/ChooserEditor/Private/SChooserColumnHandle.cpp, строка 100 · function

```
void UE::ChooserEditor::SChooserColumnHandle::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 100–119

```
102 Записывает в bDropSupported значение false
104 Объявляет — UChooserTable* Chooser = ChooserViewModel->GetChooser();
106 Если (!Chooser->ColumnsStructs.IsValidIndex(ColumnIndex))
108   Завершает вызов без значения
111 Если (TSharedPtr<FChooserColumnDragDropOp> Operation = DragDropEvent.GetOperationAs<FChooserColumnDragDropOp>())
113   Записывает в bDropSupported значение true
116 Объявляет — float Center = MyGeometry.Position.X + MyGeometry.Size.X;
117 Записывает в bDropBefore значение bNoDropAfter || DragDropEvent.GetScreenSpacePosition().X < Center
118 Записывает в bDragActive значение true
```

<a id="sym-124713"></a>

## UE::ChooserEditor::SChooserColumnHandle::OnDragLeave

Plugins/Chooser/Source/ChooserEditor/Private/SChooserColumnHandle.cpp, строка 120 · function

```
void UE::ChooserEditor::SChooserColumnHandle::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

Выполняет присваивание bDragActive из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–123

```
122 Записывает в bDragActive значение false
```

<a id="sym-124714"></a>

## UE::ChooserEditor::SChooserColumnHandle::OnDragOver

Plugins/Chooser/Source/ChooserEditor/Private/SChooserColumnHandle.cpp, строка 125 · function

```
FReply UE::ChooserEditor::SChooserColumnHandle::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 125–132

```
127 Записывает в DragActiveCounter значение 2
128 Записывает в bDragActive значение true
129 Объявляет — float Center = MyGeometry.AbsolutePosition.X + MyGeometry.Size.X/2;
130 Записывает в bDropBefore значение bNoDropAfter || DragDropEvent.GetScreenSpacePosition().X < Center
131 Возвращает FReply::Handled()
```

<a id="sym-124715"></a>

## UE::ChooserEditor::SChooserColumnHandle::OnDrop

Plugins/Chooser/Source/ChooserEditor/Private/SChooserColumnHandle.cpp, строка 134 · function

```
FReply UE::ChooserEditor::SChooserColumnHandle::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 134–165

```
136 Записывает в bDragActive значение false
138 Если (!bDropSupported)
140   Возвращает FReply::Unhandled()
143 Если (TSharedPtr<FChooserColumnDragDropOp> Operation = DragDropEvent.GetOperationAs<FChooserColumnDragDropOp>())
145   Если (UChooserTable* Chooser = Operation->ChooserViewModel->GetChooser())
147     Объявляет — int NewColumnIndex = 0;
148     Если (bDropBefore)
150       Записывает в NewColumnIndex значение ChooserViewModel->MoveColumn(Operation->ColumnIndex, ColumnIndex)
152     Иначе
154       Записывает в NewColumnIndex значение ChooserViewModel->MoveColumn(Operation->ColumnIndex, ColumnIndex+1)
157     Если (NewColumnIndex >= 0)
159       Вызывает ChooserViewModel->SelectColumn(Chooser, NewColumnIndex)
164 Возвращает FReply::Handled()
```

<a id="sym-124716"></a>

## UE::ChooserEditor::FChooserColumnDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Chooser/Source/ChooserEditor/Private/SChooserColumnHandle.h, строка 14 · prototype

```
UE::ChooserEditor::FChooserColumnDragDropOp::DRAG_DROP_OPERATOR_TYPE(FChooserColumnDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-124717"></a>

## UE::ChooserEditor::FChooserColumnDragDropOp::New

Plugins/Chooser/Source/ChooserEditor/Private/SChooserColumnHandle.h, строка 20 · prototype

```
TSharedRef<FChooserColumnDragDropOp> UE::ChooserEditor::FChooserColumnDragDropOp::New(TSharedPtr<FChooserTableViewModel> InViewModel,uint32 InColumnIndex)
```

[Разбор связанной реализации](symbols-0125.md#sym-124702)

Комментарий исходника

```
Constructs the drag drop operation
```

<a id="sym-124718"></a>

## UE::ChooserEditor::SChooserColumnHandle::SLATE_BEGIN_ARGS

Plugins/Chooser/Source/ChooserEditor/Private/SChooserColumnHandle.h, строка 26 · function

```
UE::ChooserEditor::SChooserColumnHandle::SLATE_BEGIN_ARGS(SChooserColumnHandle)
```

AST · строки 26–27

```
27 Пустое тело функции.
```

<a id="sym-124719"></a>

## UE::ChooserEditor::SChooserColumnHandle::SLATE_DEFAULT_SLOT

Plugins/Chooser/Source/ChooserEditor/Private/SChooserColumnHandle.h, строка 28 · prototype

```
UE::ChooserEditor::SChooserColumnHandle::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-124720"></a>

## UE::ChooserEditor::SChooserColumnHandle::SLATE_END_ARGS

Plugins/Chooser/Source/ChooserEditor/Private/SChooserColumnHandle.h, строка 33 · prototype

```
UE::ChooserEditor::SChooserColumnHandle::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-124721"></a>

## UE::ChooserEditor::SChooserColumnHandle::OnMouseButtonDown

Plugins/Chooser/Source/ChooserEditor/Private/SChooserColumnHandle.h, строка 37 · prototype

```
FReply UE::ChooserEditor::SChooserColumnHandle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0125.md#sym-124710)

<a id="sym-124722"></a>

## UE::ChooserEditor::SChooserColumnHandle::OnDragDetected

Plugins/Chooser/Source/ChooserEditor/Private/SChooserColumnHandle.h, строка 38 · prototype

```
FReply UE::ChooserEditor::SChooserColumnHandle::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0125.md#sym-124711)

<a id="sym-124723"></a>

## UE::ChooserEditor::SChooserColumnHandle::OnDragEnter

Plugins/Chooser/Source/ChooserEditor/Private/SChooserColumnHandle.h, строка 39 · prototype

```
void UE::ChooserEditor::SChooserColumnHandle::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0125.md#sym-124712)

<a id="sym-124724"></a>

## UE::ChooserEditor::SChooserColumnHandle::OnDragLeave

Plugins/Chooser/Source/ChooserEditor/Private/SChooserColumnHandle.h, строка 40 · prototype

```
void UE::ChooserEditor::SChooserColumnHandle::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0125.md#sym-124713)

<a id="sym-124725"></a>

## UE::ChooserEditor::SChooserColumnHandle::OnDragOver

Plugins/Chooser/Source/ChooserEditor/Private/SChooserColumnHandle.h, строка 41 · prototype

```
FReply UE::ChooserEditor::SChooserColumnHandle::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0125.md#sym-124714)

<a id="sym-124726"></a>

## UE::ChooserEditor::SChooserColumnHandle::OnDrop

Plugins/Chooser/Source/ChooserEditor/Private/SChooserColumnHandle.h, строка 42 · prototype

```
FReply UE::ChooserEditor::SChooserColumnHandle::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0125.md#sym-124715)

<a id="sym-124727"></a>

## UE::ChooserEditor::FColumnTypeInfoStruct::operator <

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateColumnButton.cpp, строка 18 · function

```
bool UE::ChooserEditor::FColumnTypeInfoStruct::operator <(const FColumnTypeInfoStruct & Other) const
```

AST · строки 18–32

```
20 Если (Category == Other.Category)
22   Возвращает Type->GetDisplayNameText().ToString() < Other.Type->GetDisplayNameText().ToString()
24 Иначе
24   Если (SortOrder == Other.SortOrder)
26     Возвращает Category < Other.Category
28   Иначе
30     Возвращает SortOrder < Other.SortOrder
```

<a id="sym-124728"></a>

## UE::ChooserEditor::SChooserCreateColumnButton::MakeCreateColumnMenu

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateColumnButton.cpp, строка 35 · function

```
TSharedRef<SWidget> UE::ChooserEditor::SChooserCreateColumnButton::MakeCreateColumnMenu()
```

AST · строки 35–100

```
37 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
38 Объявляет — static TArray<FColumnTypeInfoStruct> ColumnTypes;
40 Если (ColumnTypes.IsEmpty())
42   Объявляет — UScriptStruct* BaseType = FChooserColumnBase::StaticStruct();
43   Цикл — for (TObjectIterator<UScriptStruct> StructIt; StructIt; ++StructIt)
45     Если (*StructIt != BaseType && StructIt->IsChildOf(BaseType))
47       Если (!StructIt->HasMetaData("Hidden"))
49         Объявляет — FColumnTypeInfoStruct Info;
50         Записывает в Info.Type значение *StructIt
51         Записывает в Info.Category значение StructIt->HasMetaData("Category") ? StructIt->GetMetaData("Category") : "Other"
53         Если (Info.Category == "Filter")
55           Записывает в Info.SortOrder значение 1
57         Иначе
57           Если (Info.Category == "Scoring")
59             Записывает в Info.SortOrder значение 2
61           Иначе
61             Если (Info.Category == "Output")
63               Записывает в Info.SortOrder значение 3
65             Иначе
65               Если (Info.Category == "Random")
67                 Записывает в Info.SortOrder значение 4
70         Вызывает ColumnTypes.Add(Info)
74   Вызывает ColumnTypes.Sort()
77 Объявляет — FString Section = "";
78 Перебор — for(FColumnTypeInfoStruct& Type : ColumnTypes)
80   Если (Section != Type.Category)
82     Если (Section != "")
84       Вызывает MenuBuilder.EndSection()
86     Записывает в Section значение Type.Category
87     Вызывает MenuBuilder.BeginSection(FName(Section), FText::FromString(Section))
90   Вызывает MenuBuilder.AddMenuEntry(Type.Type->GetDisplayNameText(), Type.Type->GetToolTipText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, Type]() { ChooserViewModel->AddColumn(Type.Type); })) )
99 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-124729"></a>

## UE::ChooserEditor::SChooserCreateColumnButton::MakeCreateColumnMenu::__anon369397000102

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateColumnButton.cpp, строка 93 · function

```
UE::ChooserEditor::SChooserCreateColumnButton::MakeCreateColumnMenu::__anon369397000102()
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — [this, Type]
94 Вызывает ChooserViewModel->AddColumn(Type.Type)
```

<a id="sym-124730"></a>

## UE::ChooserEditor::SChooserCreateColumnButton::Construct

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateColumnButton.cpp, строка 102 · function

```
void UE::ChooserEditor::SChooserCreateColumnButton::Construct(const FArguments & InArgs)
```

AST · строки 102–114

```
104 Записывает в ChooserViewModel значение InArgs._ViewModel
105 Вызывает check(ChooserViewModel)
107 Операция — ChildSlot [ SNew(SPositiveActionButton) .Text(LOCTEXT("Add Column", "Add Column")) .OnGetMenuContent(this, &SChooserCreateColumnButton::MakeCreateColumnMenu) ]
```

<a id="sym-124731"></a>

## UE::ChooserEditor::SChooserCreateColumnButton::~SChooserCreateColumnButton

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateColumnButton.cpp, строка 116 · function

```
UE::ChooserEditor::SChooserCreateColumnButton::~SChooserCreateColumnButton()
```

AST · строки 116–118

```
117 Пустое тело функции.
```

<a id="sym-124732"></a>

## UE::ChooserEditor::SChooserCreateColumnButton::SLATE_BEGIN_ARGS

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateColumnButton.h, строка 18 · function

```
UE::ChooserEditor::SChooserCreateColumnButton::SLATE_BEGIN_ARGS(SChooserCreateColumnButton)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-124733"></a>

## UE::ChooserEditor::SChooserCreateColumnButton::SLATE_ARGUMENT

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateColumnButton.h, строка 20 · prototype

```
UE::ChooserEditor::SChooserCreateColumnButton::SLATE_ARGUMENT(TSharedPtr<FChooserTableViewModel>,ViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-124734"></a>

## UE::ChooserEditor::SChooserCreateColumnButton::MakeCreateColumnMenu

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateColumnButton.h, строка 28 · prototype

```
TSharedRef<SWidget> UE::ChooserEditor::SChooserCreateColumnButton::MakeCreateColumnMenu()
```

[Разбор связанной реализации](symbols-0125.md#sym-124728)

<a id="sym-124735"></a>

## SChooserCreateDialog::Construct

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateDialog.cpp, строка 21 · function

```
void SChooserCreateDialog::Construct(const FArguments & InArgs)
```

AST · строки 21–79

```
23 Записывает в bOkClicked значение false
25 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
26 Объявляет — FDetailsViewArgs DetailsViewArgs;
28 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
29 Записывает в DetailsViewArgs.bAllowSearch значение false
30 Записывает в DetailsViewArgs.bShowOptions значение false
31 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
32 Записывает в DetailsViewArgs.bShowLooseProperties значение true
33 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView( DetailsViewArgs )
34 Вызывает DetailsView->SetObject(ChooserFactory.Get())
36 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot().FillHeight(1) [ DetailsView.ToSharedRef() ] // Ok/Cancel buttons +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(10.0f) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0,0) [ SNew(SButton) .ToolTipText(LOCTEXT("CreateAnimBlueprintCreate_Tooltip", "Create a new Chooser Table Asset..")) .IsEnabled_Lambda([this]() { return true; }) .HAlign(HAlign_Center) .ContentPadding( FAppStyle::GetMargin("StandardDialog.ContentPadding") ) .OnClicked(this, &SChooserCreateDialog::OkClicked) .IsEnabled_Lambda([this]() { return ChooserFactory->ChooserInitializer.IsValid(); } ) .Text(LOCTEXT("Create", "Create")) ] +SUniformGridPanel::Slot(1,0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding( FAppStyle::GetMargin("StandardDialog.ContentPadding") ) .OnClicked(this, &SChooserCreateDialog::CancelClicked) .Text(LOCTEXT("Cancel", "Cancel")) ] ] ]
```

<a id="sym-124736"></a>

## SChooserCreateDialog::Construct::__anonb57532860102

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateDialog.cpp, строка 60 · function

```
SChooserCreateDialog::Construct::__anonb57532860102()
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — [this]
61 Возвращает true
```

<a id="sym-124737"></a>

## SChooserCreateDialog::Construct::__anonb57532860202

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateDialog.cpp, строка 66 · function

```
SChooserCreateDialog::Construct::__anonb57532860202()
```

Лямбда AST · строки 66–66

```
66 Захват лямбды — [this]
66 Возвращает ChooserFactory->ChooserInitializer.IsValid()
```

<a id="sym-124738"></a>

## SChooserCreateDialog::ConfigureProperties

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateDialog.cpp, строка 82 · function

```
bool SChooserCreateDialog::ConfigureProperties(TWeakObjectPtr<UChooserSignatureFactory> InChooserFactory)
```

AST · строки 82–112

```
84 Записывает в ChooserFactory значение InChooserFactory
85 Если (!UChooserEditorSettings::Get().DefaultCreateType.IsEmpty())
87   Объявляет — FTopLevelAssetPath StructPath(UChooserEditorSettings::Get().DefaultCreateType);
88   Если (UScriptStruct* DefaultInitializer = FindObject<UScriptStruct>(StructPath))
90     Вызывает ChooserFactory->ChooserInitializer.InitializeAs(DefaultInitializer)
94 Вызывает DetailsView->SetObject(ChooserFactory.Get())
96 Объявляет — const float AppScale = FSlateApplication::Get().GetApplicationScale();
98 Записывает в Window значение SNew(SWindow) .Title( LOCTEXT("Create Chooser Options", "Create Chooser Table") ) .SizingRule(ESizingRule::FixedSize) .ClientSize(FVector2f(AppScale*550, AppScale*300)) .SupportsMinimize(false) .SupportsMaximize(false) [ AsShared() ]
108 Вызывает GEditor->EditorAddModalWindow(Window.ToSharedRef())
109 Вызывает ChooserFactory.Reset()
111 Возвращает bOkClicked
```

<a id="sym-124739"></a>

## SChooserCreateDialog::OkClicked

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateDialog.cpp, строка 116 · function

```
FReply SChooserCreateDialog::OkClicked()
```

AST · строки 116–121

```
118 Вызывает CloseDialog(true)
120 Возвращает FReply::Handled()
```

<a id="sym-124740"></a>

## SChooserCreateDialog::CloseDialog

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateDialog.cpp, строка 123 · function

```
void SChooserCreateDialog::CloseDialog(bool bWasPicked)
```

AST · строки 123–130

```
125 Записывает в bOkClicked значение bWasPicked
126 Если (Window.IsValid())
128   Вызывает Window->RequestDestroyWindow()
```

<a id="sym-124741"></a>

## SChooserCreateDialog::CancelClicked

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateDialog.cpp, строка 133 · function

```
FReply SChooserCreateDialog::CancelClicked()
```

AST · строки 133–137

```
135 Вызывает CloseDialog()
136 Возвращает FReply::Handled()
```

<a id="sym-124742"></a>

## SChooserCreateDialog::OnKeyDown

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateDialog.cpp, строка 139 · function

```
FReply SChooserCreateDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 139–147

```
141 Если (InKeyEvent.GetKey() == EKeys::Escape)
143   Вызывает CloseDialog()
144   Возвращает FReply::Handled()
146 Возвращает SWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-124743"></a>

## SChooserCreateDialog::SLATE_BEGIN_ARGS

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateDialog.h, строка 17 · function

```
SChooserCreateDialog::SLATE_BEGIN_ARGS(SChooserCreateDialog)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-124744"></a>

## SChooserCreateDialog::SLATE_END_ARGS

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateDialog.h, строка 19 · prototype

```
SChooserCreateDialog::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-124745"></a>

## SChooserCreateDialog::ConfigureProperties

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateDialog.h, строка 25 · prototype

```
bool SChooserCreateDialog::ConfigureProperties(TWeakObjectPtr<UChooserSignatureFactory> InChooserFactory)
```

[Разбор связанной реализации](symbols-0125.md#sym-124738)

Комментарий исходника

```
Sets properties for the supplied AnimBlueprintFactory
```

<a id="sym-124746"></a>

## SChooserCreateDialog::OkClicked

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateDialog.h, строка 30 · prototype

```
FReply SChooserCreateDialog::OkClicked()
```

[Разбор связанной реализации](symbols-0125.md#sym-124739)

Комментарий исходника

```
Handler for when ok is clicked
```

<a id="sym-124747"></a>

## SChooserCreateDialog::CloseDialog

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateDialog.h, строка 32 · prototype

```
void SChooserCreateDialog::CloseDialog(bool bWasPicked=false)
```

[Разбор связанной реализации](symbols-0125.md#sym-124740)

<a id="sym-124748"></a>

## SChooserCreateDialog::CancelClicked

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateDialog.h, строка 35 · prototype

```
FReply SChooserCreateDialog::CancelClicked()
```

[Разбор связанной реализации](symbols-0125.md#sym-124741)

Комментарий исходника

```
Handler for when cancel is clicked
```

<a id="sym-124749"></a>

## SChooserCreateDialog::OnKeyDown

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateDialog.h, строка 36 · prototype

```
FReply SChooserCreateDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0125.md#sym-124742)

<a id="sym-124750"></a>

## UE::ChooserEditor::FResultTypeInfoStruct::operator <

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateRowButton.cpp, строка 23 · function

```
bool UE::ChooserEditor::FResultTypeInfoStruct::operator <(const FResultTypeInfoStruct & Other) const
```

AST · строки 23–33

```
25 Если (Category == Other.Category)
27   Возвращает Type->GetDisplayNameText().ToString() < Other.Type->GetDisplayNameText().ToString()
29 Иначе
31   Возвращает Category < Other.Category
```

<a id="sym-124751"></a>

## UE::ChooserEditor::DECLARE_DELEGATE_OneParam

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateRowButton.cpp, строка 36 · prototype

```
UE::ChooserEditor::DECLARE_DELEGATE_OneParam(FCreateStructDelegate,UScriptStruct *)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (FCreateStructDelegate,UScriptStruct *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-124752"></a>

## UE::ChooserEditor::MakeCreateResultMenu

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateRowButton.cpp, строка 38 · function

```
void UE::ChooserEditor::MakeCreateResultMenu(FMenuBuilder & MenuBuilder,EObjectChooserResultType ChooserResultType,FCreateStructDelegate CreateStruct)
```

AST · строки 38–104

```
40 Объявляет — static TArray<FResultTypeInfoStruct> ResultTypes;
42 Если (ResultTypes.IsEmpty())
44   Объявляет — UScriptStruct* BaseType = FObjectChooserBase::StaticStruct();
45   Цикл — for (TObjectIterator<UScriptStruct> StructIt; StructIt; ++StructIt)
47     Если (*StructIt != BaseType && StructIt->IsChildOf(BaseType))
49       Если (!StructIt->HasMetaData("Hidden"))
51         Объявляет — FResultTypeInfoStruct Info;
52         Записывает в Info.Type значение *StructIt
53         Записывает в Info.Category значение StructIt->HasMetaData("Category") ? StructIt->GetMetaData("Category") : "Other"
55         Если (StructIt->HasMetaData("ResultType"))
57           Объявляет — FString ResultTypeString = StructIt->GetMetaData("ResultType");
58           Записывает в Info.ClassOnly значение ResultTypeString == "Class"
59           Записывает в Info.ObjectOnly значение ResultTypeString == "Object"
62         Вызывает ResultTypes.Add(Info)
66   Вызывает ResultTypes.Sort()
69 Объявляет — FString Section = "";
70 Перебор — for(FResultTypeInfoStruct& Type : ResultTypes)
72   Если (Section != Type.Category)
74     Если (Section != "")
76       Вызывает MenuBuilder.EndSection()
78     Записывает в Section значение Type.Category
79     Вызывает MenuBuilder.BeginSection(FName(Section), FText::FromString(Section))
82   Вызывает MenuBuilder.AddMenuEntry(Type.Type->GetDisplayNameText(), Type.Type->GetToolTipText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([Type, CreateStruct]() { CreateStruct.Execute(Type.Type); }), FCanExecuteAction::CreateLambda([Type, ChooserResultType]() { if (Type.ClassOnly && ChooserResultType == EObjectChooserResultType::ObjectResult) { return false; } if (Type.ObjectOnly && ChooserResultType == EObjectChooserResultType::ClassResult) { return false; } return true; }) ) )
```

<a id="sym-124753"></a>

## UE::ChooserEditor::MakeCreateResultMenu::__anon0492320a0102

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateRowButton.cpp, строка 85 · function

```
UE::ChooserEditor::MakeCreateResultMenu::__anon0492320a0102()
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — [Type, CreateStruct]
86 Вызывает CreateStruct.Execute(Type.Type)
```

<a id="sym-124754"></a>

## UE::ChooserEditor::MakeCreateResultMenu::__anon0492320a0202

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateRowButton.cpp, строка 89 · function

```
UE::ChooserEditor::MakeCreateResultMenu::__anon0492320a0202()
```

Лямбда AST · строки 89–99

```
88 Захват лямбды — [Type, ChooserResultType]
90 Если (Type.ClassOnly && ChooserResultType == EObjectChooserResultType::ObjectResult)
92   Возвращает false
94 Если (Type.ObjectOnly && ChooserResultType == EObjectChooserResultType::ClassResult)
96   Возвращает false
98 Возвращает true
```

<a id="sym-124755"></a>

## UE::ChooserEditor::SChooserCreateRowButton::MakeCreateRowMenu

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateRowButton.cpp, строка 108 · function

```
TSharedRef<SWidget> UE::ChooserEditor::SChooserCreateRowButton::MakeCreateRowMenu()
```

AST · строки 108–197

```
110 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
112 Объявляет — UChooserTable* Chooser = ChooserViewModel->GetChooser();
113 Если (!Chooser->FallbackResult.IsValid())
115   Если (Chooser->ResultType == EObjectChooserResultType::NoPrimaryResult)
117     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Add Fallback Output", "Add Fallback Output"), LOCTEXT("Add Fallback Output Tooltip", "Add a Fallback row to the chooser, which will be used in the case where no other rows passed all filter columns"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { UChooserTable* Chooser = ChooserViewModel->GetChooser(); const FScopedTransaction Transaction(LOCTEXT("Add Fallback Row Transaction", "Add Fallback Row")); Chooser->Modify(true); // Just construct a dummy result to make sure all rows always have "valid results" // You can't just leave a null result otherwise rows don't apply their output. Chooser->FallbackResult.InitializeAs(FClassChooser::StaticStruct()); Chooser->FallbackResult.GetMutable<FClassChooser>().Class = UClass::StaticClass(); ChooserViewModel->UpdateTableRows(); })) )
136   Иначе
138     Вызывает MenuBuilder.AddSubMenu( LOCTEXT("Add Fallback", "Add Fallback Result"), LOCTEXT("Add Fallback Tooltip", "Add a Fallback row to the chooser, which will be used in the case where no other rows passed all filter columns"), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) { UChooserTable* Chooser = ChooserViewModel->GetChooser(); MakeCreateResultMenu(MenuBuilder, Chooser->GetContextOwner()->ResultType, FCreateStructDelegate::CreateLambda([this](UScriptStruct* Type) { UChooserTable* Chooser = ChooserViewModel->GetChooser(); const FScopedTransaction Transaction(LOCTEXT("Add Fallback Row Transaction", "Add Fallback Row")); Chooser->Modify(true); Chooser->FallbackResult.InitializeAs(Type); ChooserViewModel->UpdateTableRows(); })); }) )
159 Если (Chooser->ResultType == EObjectChooserResultType::NoPrimaryResult)
161   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("Add Output Row", "Add Output Row"), LOCTEXT("Add Output Row Tooltip", "Add a regular row to the chooser"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { UChooserTable* Chooser = ChooserViewModel->GetChooser(); const FScopedTransaction Transaction(LOCTEXT("Add Row Transaction", "Add Row")); Chooser->Modify(true); // Just construct a dummy result to make sure all rows always have "valid results" // You can't just leave a null result otherwise rows don't apply their output. FInstancedStruct& NewResult = Chooser->ResultsStructs.AddDefaulted_GetRef(); NewResult.InitializeAs(FClassChooser::StaticStruct()); NewResult.GetMutable<FClassChooser>().Class = UClass::StaticClass(); ChooserViewModel->UpdateTableRows(); })) )
181 Иначе
183   Вызывает MakeCreateResultMenu(MenuBuilder, Chooser->GetContextOwner()->ResultType, FCreateStructDelegate::CreateLambda([this](UScriptStruct* Type) { UChooserTable* Chooser = ChooserViewModel->GetChooser(); const FScopedTransaction Transaction(LOCTEXT("Add Row Transaction", "Add Row")); Chooser->Modify(true); FInstancedStruct& NewResult = Chooser->ResultsStructs.AddDefaulted_GetRef(); NewResult.InitializeAs(Type); ChooserViewModel->UpdateTableRows(); }))
196 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-124756"></a>

## UE::ChooserEditor::SChooserCreateRowButton::MakeCreateRowMenu::__anon0492320a0302

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateRowButton.cpp, строка 122 · function

```
UE::ChooserEditor::SChooserCreateRowButton::MakeCreateRowMenu::__anon0492320a0302()
```

Лямбда AST · строки 122–133

```
121 Захват лямбды — [this]
123 Объявляет — UChooserTable* Chooser = ChooserViewModel->GetChooser();
124 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Add Fallback Row Transaction", "Add Fallback Row"));
125 Вызывает Chooser->Modify(true)
129 Вызывает Chooser->FallbackResult.InitializeAs(FClassChooser::StaticStruct())
130 Записывает в Chooser->FallbackResult.GetMutable<FClassChooser>().Class значение UClass::StaticClass()
132 Вызывает ChooserViewModel->UpdateTableRows()
```

<a id="sym-124757"></a>

## UE::ChooserEditor::SChooserCreateRowButton::MakeCreateRowMenu::__anon0492320a0402

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateRowButton.cpp, строка 142 · function

```
UE::ChooserEditor::SChooserCreateRowButton::MakeCreateRowMenu::__anon0492320a0402(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 142–154

```
141 Захват лямбды — [this]
143 Объявляет — UChooserTable* Chooser = ChooserViewModel->GetChooser();
144 Вызывает MakeCreateResultMenu(MenuBuilder, Chooser->GetContextOwner()->ResultType, FCreateStructDelegate::CreateLambda([this](UScriptStruct* Type) { UChooserTable* Chooser = ChooserViewModel->GetChooser(); const FScopedTransaction Transaction(LOCTEXT("Add Fallback Row Transaction", "Add Fallback Row")); Chooser->Modify(true); Chooser->FallbackResult.InitializeAs(Type); ChooserViewModel->UpdateTableRows(); }))
```

<a id="sym-124758"></a>

## UE::ChooserEditor::SChooserCreateRowButton::MakeCreateRowMenu::__anon0492320a0402::__anon0492320a0502

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateRowButton.cpp, строка 145 · function

```
UE::ChooserEditor::SChooserCreateRowButton::MakeCreateRowMenu::__anon0492320a0402::__anon0492320a0502(UScriptStruct* Type)
```

Лямбда AST · строки 145–153

```
144 Захват лямбды — [this]
146 Объявляет — UChooserTable* Chooser = ChooserViewModel->GetChooser();
147 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Add Fallback Row Transaction", "Add Fallback Row"));
148 Вызывает Chooser->Modify(true)
150 Вызывает Chooser->FallbackResult.InitializeAs(Type)
152 Вызывает ChooserViewModel->UpdateTableRows()
```

<a id="sym-124759"></a>

## UE::ChooserEditor::SChooserCreateRowButton::MakeCreateRowMenu::__anon0492320a0602

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateRowButton.cpp, строка 166 · function

```
UE::ChooserEditor::SChooserCreateRowButton::MakeCreateRowMenu::__anon0492320a0602()
```

Лямбда AST · строки 166–178

```
165 Захват лямбды — [this]
167 Объявляет — UChooserTable* Chooser = ChooserViewModel->GetChooser();
168 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Add Row Transaction", "Add Row"));
169 Вызывает Chooser->Modify(true)
173 Объявляет — FInstancedStruct& NewResult = Chooser->ResultsStructs.AddDefaulted_GetRef();
174 Вызывает NewResult.InitializeAs(FClassChooser::StaticStruct())
175 Записывает в NewResult.GetMutable<FClassChooser>().Class значение UClass::StaticClass()
177 Вызывает ChooserViewModel->UpdateTableRows()
```

<a id="sym-124760"></a>

## UE::ChooserEditor::SChooserCreateRowButton::MakeCreateRowMenu::__anon0492320a0702

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateRowButton.cpp, строка 184 · function

```
UE::ChooserEditor::SChooserCreateRowButton::MakeCreateRowMenu::__anon0492320a0702(UScriptStruct* Type)
```

Лямбда AST · строки 184–193

```
183 Захват лямбды — [this]
185 Объявляет — UChooserTable* Chooser = ChooserViewModel->GetChooser();
186 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Add Row Transaction", "Add Row"));
187 Вызывает Chooser->Modify(true)
189 Объявляет — FInstancedStruct& NewResult = Chooser->ResultsStructs.AddDefaulted_GetRef();
190 Вызывает NewResult.InitializeAs(Type)
192 Вызывает ChooserViewModel->UpdateTableRows()
```

<a id="sym-124761"></a>

## UE::ChooserEditor::SChooserCreateRowButton::Construct

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateRowButton.cpp, строка 199 · function

```
void UE::ChooserEditor::SChooserCreateRowButton::Construct(const FArguments & InArgs)
```

AST · строки 199–211

```
201 Записывает в ChooserViewModel значение InArgs._ViewModel
202 Вызывает check(ChooserViewModel)
204 Операция — ChildSlot [ SNew(SPositiveActionButton) .Text(LOCTEXT("Add Row", "Add Row")) .OnGetMenuContent(this, &SChooserCreateRowButton::MakeCreateRowMenu) ]
```

<a id="sym-124762"></a>

## UE::ChooserEditor::SChooserCreateRowButton::~SChooserCreateRowButton

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateRowButton.cpp, строка 213 · function

```
UE::ChooserEditor::SChooserCreateRowButton::~SChooserCreateRowButton()
```

AST · строки 213–215

```
214 Пустое тело функции.
```

<a id="sym-124763"></a>

## UE::ChooserEditor::SChooserCreateRowButton::SLATE_BEGIN_ARGS

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateRowButton.h, строка 18 · function

```
UE::ChooserEditor::SChooserCreateRowButton::SLATE_BEGIN_ARGS(SChooserCreateRowButton)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-124764"></a>

## UE::ChooserEditor::SChooserCreateRowButton::SLATE_ARGUMENT

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateRowButton.h, строка 20 · prototype

```
UE::ChooserEditor::SChooserCreateRowButton::SLATE_ARGUMENT(TSharedPtr<FChooserTableViewModel>,ViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-124765"></a>

## UE::ChooserEditor::SChooserCreateRowButton::MakeCreateRowMenu

Plugins/Chooser/Source/ChooserEditor/Private/SChooserCreateRowButton.h, строка 28 · prototype

```
TSharedRef<SWidget> UE::ChooserEditor::SChooserCreateRowButton::MakeCreateRowMenu()
```

[Разбор связанной реализации](symbols-0125.md#sym-124755)

<a id="sym-124766"></a>

## UE::ChooserEditor::FChooserRowDragDropOp::New

Plugins/Chooser/Source/ChooserEditor/Private/SChooserRowHandle.cpp, строка 12 · function

```
TSharedRef<FChooserRowDragDropOp> UE::ChooserEditor::FChooserRowDragDropOp::New(TSharedPtr<FChooserTableViewModel> InViewModel,uint32 InRowIndex)
```

AST · строки 12–27

```
14 Объявляет — TSharedRef<FChooserRowDragDropOp> Operation = MakeShareable(new FChooserRowDragDropOp());
15 Записывает в Operation->DefaultHoverText значение LOCTEXT("Chooser Row", "Chooser Row")
16 Записывает в Operation->CurrentHoverText значение Operation->DefaultHoverText
18 Записывает в Operation->TransactionIndex значение GEditor->BeginTransaction(LOCTEXT("Drag Chooser Table Rows", "Drag Chooser Table Rows"))
20 Записывает в Operation->RowData значение InViewModel->CopyRowsInternal(InViewModel->GetSelectedRows())
21 Вызывает InViewModel->DeleteRowsInternal(InViewModel->GetSelectedRows())
22 Записывает в Operation->ChooserViewModel значение InViewModel
24 Вызывает Operation->Construct()
26 Возвращает Operation
```

<a id="sym-124767"></a>

## UE::ChooserEditor::FChooserRowDragDropOp::OnDrop

Plugins/Chooser/Source/ChooserEditor/Private/SChooserRowHandle.cpp, строка 29 · function

```
void UE::ChooserEditor::FChooserRowDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

AST · строки 29–41

```
31 Если (!bDropWasHandled)
34   Вызывает GUndo->Apply()
35   Вызывает GEditor->CancelTransaction(TransactionIndex)
38   Вызывает ChooserViewModel->RefreshAll()
40 Вызывает FDecoratedDragDropOp::OnDrop(bDropWasHandled, MouseEvent)
```

<a id="sym-124768"></a>

## UE::ChooserEditor::SChooserRowHandle::Construct

Plugins/Chooser/Source/ChooserEditor/Private/SChooserRowHandle.cpp, строка 43 · function

```
void UE::ChooserEditor::SChooserRowHandle::Construct(const FArguments & InArgs,bool bShowImage)
```

AST · строки 43–75

```
45 Записывает в ChooserViewModel значение InArgs._ViewModel
46 Записывает в RowIndex значение InArgs._RowIndex
48 Если (bShowImage)
50   Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SBox) .Padding(0.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(16.0f) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("VerticalBoxDragIndicatorShort")) ] ] + SOverlay::Slot() [ SNew(SBox).Padding(0.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(16.0f) [ SNew(SImage) .Visibility_Lambda([this]() { return ChooserViewModel->GetChooser()->GetDebugTestValuesValid() && ChooserViewModel->GetChooser()->GetDebugSelectedRows().Contains(RowIndex) ? EVisibility::HitTestInvisible : EVisibility::Hidden; }) .Image(FAppStyle::Get().GetBrush("Icons.ArrowRight")) ] ] ]
```

<a id="sym-124769"></a>

## UE::ChooserEditor::SChooserRowHandle::Construct::__anon80f6b9e60102

Plugins/Chooser/Source/ChooserEditor/Private/SChooserRowHandle.cpp, строка 67 · function

```
UE::ChooserEditor::SChooserRowHandle::Construct::__anon80f6b9e60102()
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — [this]
68 Возвращает ChooserViewModel->GetChooser()->GetDebugTestValuesValid() && ChooserViewModel->GetChooser()->GetDebugSelectedRows().Contains(RowIndex) ? EVisibility::HitTestInvisible : EVisibility::Hidden
```

<a id="sym-124770"></a>

## UE::ChooserEditor::SChooserRowHandle::OnMouseButtonDown

Plugins/Chooser/Source/ChooserEditor/Private/SChooserRowHandle.cpp, строка 77 · function

```
FReply UE::ChooserEditor::SChooserRowHandle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 77–89

```
80 Если (MouseEvent.GetEffectingButton() != EKeys::RightMouseButton && !MouseEvent.IsControlDown() && !MouseEvent.IsShiftDown() && ChooserViewModel->IsRowSelected(RowIndex))
83   Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
85 Иначе
87   Возвращает SCompoundWidget::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-124771"></a>

## UE::ChooserEditor::SChooserRowHandle::OnDragDetected

Plugins/Chooser/Source/ChooserEditor/Private/SChooserRowHandle.cpp, строка 91 · function

```
FReply UE::ChooserEditor::SChooserRowHandle::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 91–95

```
93 Объявляет — TSharedRef<FChooserRowDragDropOp> DragDropOp = FChooserRowDragDropOp::New(ChooserViewModel, RowIndex);
94 Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
```

<a id="sym-124772"></a>

## UE::ChooserEditor::FChooserRowDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Chooser/Source/ChooserEditor/Private/SChooserRowHandle.h, строка 16 · prototype

```
UE::ChooserEditor::FChooserRowDragDropOp::DRAG_DROP_OPERATOR_TYPE(FChooserRowDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-124773"></a>

## UE::ChooserEditor::FChooserRowDragDropOp::New

Plugins/Chooser/Source/ChooserEditor/Private/SChooserRowHandle.h, строка 23 · prototype

```
TSharedRef<FChooserRowDragDropOp> UE::ChooserEditor::FChooserRowDragDropOp::New(TSharedPtr<FChooserTableViewModel> InViewModel,uint32 InRowIndex)
```

[Разбор связанной реализации](symbols-0125.md#sym-124766)

Комментарий исходника

```
Constructs the drag drop operation
```

<a id="sym-124774"></a>

## UE::ChooserEditor::FChooserRowDragDropOp::OnDrop

Plugins/Chooser/Source/ChooserEditor/Private/SChooserRowHandle.h, строка 25 · prototype

```
void UE::ChooserEditor::FChooserRowDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0125.md#sym-124767)

<a id="sym-124775"></a>

## UE::ChooserEditor::SChooserRowHandle::SLATE_BEGIN_ARGS

Plugins/Chooser/Source/ChooserEditor/Private/SChooserRowHandle.h, строка 31 · function

```
UE::ChooserEditor::SChooserRowHandle::SLATE_BEGIN_ARGS(SChooserRowHandle)
```

AST · строки 31–32

```
32 Пустое тело функции.
```

<a id="sym-124776"></a>

## UE::ChooserEditor::SChooserRowHandle::SLATE_DEFAULT_SLOT

Plugins/Chooser/Source/ChooserEditor/Private/SChooserRowHandle.h, строка 33 · prototype

```
UE::ChooserEditor::SChooserRowHandle::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-124777"></a>

## UE::ChooserEditor::SChooserRowHandle::OnMouseButtonDown

Plugins/Chooser/Source/ChooserEditor/Private/SChooserRowHandle.h, строка 40 · prototype

```
FReply UE::ChooserEditor::SChooserRowHandle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0125.md#sym-124770)

<a id="sym-124778"></a>

## UE::ChooserEditor::SChooserRowHandle::OnDragDetected

Plugins/Chooser/Source/ChooserEditor/Private/SChooserRowHandle.h, строка 41 · prototype

```
FReply UE::ChooserEditor::SChooserRowHandle::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0125.md#sym-124771)

<a id="sym-124779"></a>

## UE::ChooserEditor::SChooserTableRow::Construct

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.cpp, строка 30 · function

```
void UE::ChooserEditor::SChooserTableRow::Construct(const FArguments & Args,const TSharedRef<STableViewBase> & OwnerTableView)
```

AST · строки 30–83

```
32 Записывает в TableHasFocus значение Args._TableHasFocus
33 Записывает в RowIndex значение Args._Entry
34 Записывает в Chooser значение Args._Chooser
35 Записывает в ChooserViewModel значение Args._ViewModel
36 Вызывает check(ChooserViewModel)
38 Вызывает SMultiColumnTableRow<TSharedPtr<FChooserTableRow>>::Construct( FSuperRowType::FArguments(), OwnerTableView )
43 Если (RowIndex->RowIndex >=0)
45   Вызывает SetContent(SNew(SOverlay) + SOverlay::Slot() [ Content.Pin().ToSharedRef() ] + SOverlay::Slot().VAlign(VAlign_Bottom) [ SNew(SSeparator) .SeparatorImage(FAppStyle::GetBrush("PropertyEditor.HorizontalDottedLine")) .ColorAndOpacity_Lambda([this]() { return FSlateColor(bDropSupported ? EStyleColor::Select : EStyleColor::Error); }) .Visibility_Lambda([this]() { return bDragActive && !bDropAbove ? EVisibility::Visible : EVisibility::Hidden; }) ] + SOverlay::Slot().VAlign(VAlign_Top) [ SNew(SSeparator) .SeparatorImage(FAppStyle::GetBrush("PropertyEditor.HorizontalDottedLine")) .ColorAndOpacity_Lambda([this]() { return FSlateColor(bDropSupported ? EStyleColor::Select : EStyleColor::Error); }) .Visibility_Lambda([this]() { return bDragActive && bDropAbove ? EVisibility::Visible : EVisibility::Hidden; }) ] )
66 Иначе
66   Если (RowIndex->RowIndex == SpecialIndex_Fallback || RowIndex->RowIndex == SpecialIndex_AddRow )
68     Вызывает SetContent( SNew(SOverlay) + SOverlay::Slot() [ Content.Pin().ToSharedRef() ] + SOverlay::Slot().VAlign(VAlign_Top) [ SNew(SSeparator) .SeparatorImage(FAppStyle::GetBrush("PropertyEditor.HorizontalDottedLine")) .ColorAndOpacity_Lambda([this]() { return FSlateColor(bDropSupported ? EStyleColor::Select : EStyleColor::Error); }) .Visibility_Lambda([this]() { return bDragActive ? EVisibility::Visible : EVisibility::Hidden; }) ] )
```

<a id="sym-124780"></a>

## UE::ChooserEditor::SChooserTableRow::Construct::__anon8f1c65820102

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.cpp, строка 54 · function

```
UE::ChooserEditor::SChooserTableRow::Construct::__anon8f1c65820102()
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — [this]
54 Возвращает FSlateColor(bDropSupported ? EStyleColor::Select : EStyleColor::Error)
```

<a id="sym-124781"></a>

## UE::ChooserEditor::SChooserTableRow::Construct::__anon8f1c65820202

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.cpp, строка 55 · function

```
UE::ChooserEditor::SChooserTableRow::Construct::__anon8f1c65820202()
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — [this]
55 Возвращает bDragActive && !bDropAbove ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-124782"></a>

## UE::ChooserEditor::SChooserTableRow::Construct::__anon8f1c65820302

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.cpp, строка 61 · function

```
UE::ChooserEditor::SChooserTableRow::Construct::__anon8f1c65820302()
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — [this]
61 Возвращает FSlateColor(bDropSupported ? EStyleColor::Select : EStyleColor::Error)
```

<a id="sym-124783"></a>

## UE::ChooserEditor::SChooserTableRow::Construct::__anon8f1c65820402

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.cpp, строка 62 · function

```
UE::ChooserEditor::SChooserTableRow::Construct::__anon8f1c65820402()
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — [this]
62 Возвращает bDragActive && bDropAbove ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-124784"></a>

## UE::ChooserEditor::SChooserTableRow::Construct::__anon8f1c65820502

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.cpp, строка 78 · function

```
UE::ChooserEditor::SChooserTableRow::Construct::__anon8f1c65820502()
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — [this]
78 Возвращает FSlateColor(bDropSupported ? EStyleColor::Select : EStyleColor::Error)
```

<a id="sym-124785"></a>

## UE::ChooserEditor::SChooserTableRow::Construct::__anon8f1c65820602

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.cpp, строка 79 · function

```
UE::ChooserEditor::SChooserTableRow::Construct::__anon8f1c65820602()
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — [this]
79 Возвращает bDragActive ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-124786"></a>

## UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.cpp, строка 86 · function

```
TSharedRef<SWidget> UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 86–422

```
88 Объявляет — static FName Result = "Result";
89 Объявляет — static FName Handles = "Handles";
90 Объявляет — static FName AddColumn = "Add";
92 Если (Chooser->ResultsStructs.IsValidIndex(RowIndex->RowIndex))
94   Если (ColumnName == AddColumn || ColumnName == Handles)
96     Объявляет — bool bShowHandleImage = ColumnName == Handles;
99     Возвращает SNew(SOverlay) + SOverlay::Slot() [ SNew(SChooserRowHandle, bShowHandleImage).ViewModel(ChooserViewModel).RowIndex(RowIndex->RowIndex) ] + SOverlay::Slot() [ SNew(SColorBlock).Color(DisabledColor) .Visibility_Lambda( [this]() { if (Chooser->IsRowDisabled(RowIndex->RowIndex)) { return EVisibility::HitTestInvisible; } return EVisibility::Hidden; }) ]
119   Иначе
119     Если (ColumnName == Result)
121       Объявляет — FChooserWidgetValueChanged ChooserWidgetValueChanged = FChooserWidgetValueChanged::CreateLambda([this]() { check(ChooserViewModel); ChooserViewModel->AutoPopulateRow(RowIndex->RowIndex); });
127       Объявляет — UChooserTable* ContextOwner = Chooser->GetRootChooser();
128       Объявляет — TSharedPtr<SWidget> ResultWidget = FObjectChooserWidgetFactories::CreateWidget( false, Chooser, FObjectChooserBase::StaticStruct(), Chooser->ResultsStructs[RowIndex->RowIndex].GetMutableMemory(), Chooser->ResultsStructs[RowIndex->RowIndex].GetScriptStruct(), ContextOwner->OutputObjectType, FOnStructPicked::CreateLambda([this, InRowIndex = RowIndex->RowIndex, ChooserWidgetValueChanged](const UScriptStruct* ChosenStruct) { UChooserTable* ContextOwner = Chooser->GetRootChooser(); const FScopedTransaction Transaction(LOCTEXT("Change Row Result Type", "Change Row Result Type")); Chooser->Modify(true); Chooser->ResultsStructs[InRowIndex].InitializeAs(ChosenStruct); FObjectChooserWidgetFactories::CreateWidget( false, Chooser, FObjectChooserBase::StaticStruct(), Chooser->ResultsStructs[InRowIndex].GetMutableMemory(), ChosenStruct, ContextOwner->OutputObjectType, FOnStructPicked(), &CacheBorder, ChooserWidgetValueChanged); }), &CacheBorder, ChooserWidgetValueChanged, ChooserViewModel.Get() );
158       Возвращает SNew(SOverlay) + SOverlay::Slot() [ ResultWidget.ToSharedRef() ] + SOverlay::Slot() [ SNew(SColorBlock).Color(DisabledColor) .Visibility_Lambda( [this]() { if (Chooser->IsRowDisabled(RowIndex->RowIndex)) { return EVisibility::HitTestInvisible; } return EVisibility::Hidden; }) ]
178     Иначе
180       Объявляет — const int ColumnIndex = ColumnName.GetNumber() - 1;
181       Если (ColumnIndex < Chooser->ColumnsStructs.Num() && ColumnIndex >=0)
183         Объявляет — FChooserColumnBase* Column = &Chooser->ColumnsStructs[ColumnIndex].GetMutable<FChooserColumnBase>();
184         Объявляет — const UStruct * ColumnStruct = Chooser->ColumnsStructs[ColumnIndex].GetScriptStruct();
186         Объявляет — TSharedPtr<SWidget> ColumnWidget = FObjectChooserWidgetFactories::CreateColumnWidget(Column, ColumnStruct, Chooser, RowIndex->RowIndex);
188         Если (ColumnWidget.IsValid())
190           Возвращает SNew(SOverlay) + SOverlay::Slot() [ SNew(SBorder) .BorderBackgroundColor(FLinearColor(0,0,0,0)) .Padding(FMargin(4,0)) .Content() [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SColorBlock).Color_Lambda([this, ColumnIndex](){ return TableHasFocus.Get() ? FStyleColors::Select.GetSpecifiedColor() : FStyleColors::SelectInactive.GetSpecifiedColor(); } ) .Visibility_Lambda( [this, ColumnIndex]() { if (ChooserViewModel->IsColumnSelected(ColumnIndex)) { return EVisibility::Visible; } return EVisibility::Hidden; }) ] + SOverlay::Slot() [ ColumnWidget.ToSharedRef() ] ] ] + SOverlay::Slot() [ SNew(SColorBlock).Visibility(EVisibility::HitTestInvisible).Color_Lambda( [this,Column]() { if (Chooser->GetDebugTestValuesValid()) { if (Column->HasCosts()) { if (!Column->HasFilters() || Column->EditorTestFilter(RowIndex->RowIndex)) { const double Cost = Column->EditorTestCost(RowIndex->RowIndex); const FLinearColor Low(0.0f, 1.0f, 0.0f, 0.30f); const FLinearColor Mid(0.8f, 0.8f, 0.0f, 0.30f); const FLinearColor High(1.0f, 0.0f, 0.0f, 0.20f); if (Cost < 0.5) { return FLinearColor::LerpUsingHSV(Low, Mid, FMath::Clamp(Cost * 2.0, 0.0f, 1.0f)); } else { return FLinearColor::LerpUsingHSV(Mid, High, FMath::Clamp((Cost - 0.5) * 2.0, 0.0f, 1.0f)); } } } else if (Column->HasFilters()) { if (Column->EditorTestFilter(RowIndex->RowIndex)) { return TestPassedColor; } else { return TestFailedColor; } } } return FLinearColor::Transparent; }) ] + SOverlay::Slot() [ SNew(SColorBlock).Color(DisabledColor) .Visibility_Lambda( [this,Column]() { if (Chooser->IsRowDisabled(RowIndex->RowIndex) || Column->bDisabled) { return EVisibility::HitTestInvisible; } return EVisibility::Hidden; }) ]
280 Иначе
280   Если (RowIndex->RowIndex == SpecialIndex_Fallback)
282     Если (ColumnName == Handles)
284       Возвращает SNew(SOverlay) + SOverlay::Slot() [ SNew(SBox).Padding(0.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(16.0f) [ SNew(SImage) .Image(FChooserEditorStyle::Get().GetBrush("ChooserEditor.FallbackIcon")) .ToolTipText(LOCTEXT("FallbackTooltip","Fallback result:  Returned if all rows failed.")) ] ] + SOverlay::Slot() [ SNew(SBox).Padding(0.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(16.0f) [ SNew(SImage) .Visibility_Lambda([this]() { return Chooser->GetDebugTestValuesValid() && Chooser->GetDebugSelectedRows().Contains(RowIndex->RowIndex) ? EVisibility::HitTestInvisible : EVisibility::Hidden; }) .Image(FAppStyle::Get().GetBrush("Icons.ArrowRight")) ] ]
307     Иначе
307       Если (ColumnName == Result)
309         Объявляет — FChooserWidgetValueChanged ChooserWidgetValueChanged = FChooserWidgetValueChanged::CreateLambda([this]() { check(ChooserViewModel); ChooserViewModel->AutoPopulateRow(RowIndex->RowIndex); });
315         Объявляет — UChooserTable* ContextOwner = Chooser->GetRootChooser();
316         Объявляет — TSharedPtr<SWidget> ResultWidget = FObjectChooserWidgetFactories::CreateWidget( false, Chooser, FObjectChooserBase::StaticStruct(), Chooser->FallbackResult.GetMutableMemory(), Chooser->FallbackResult.GetScriptStruct(), ContextOwner->OutputObjectType, FOnStructPicked::CreateLambda([this, InRowIndex = RowIndex->RowIndex, ChooserWidgetValueChanged](const UScriptStruct* ChosenStruct) { UChooserTable* ContextOwner = Chooser->GetRootChooser(); const FScopedTransaction Transaction(LOCTEXT("Change Row Result Type", "Change Row Result Type")); Chooser->Modify(true); Chooser->FallbackResult.InitializeAs(ChosenStruct); FObjectChooserWidgetFactories::CreateWidget( false, Chooser, FObjectChooserBase::StaticStruct(), Chooser->FallbackResult.GetMutableMemory(), ChosenStruct, ContextOwner->OutputObjectType, FOnStructPicked(), &CacheBorder, ChooserWidgetValueChanged, ChooserViewModel.Get(), LOCTEXT("Fallback Result", "Fallback Result: (None)") ); }), &CacheBorder, ChooserWidgetValueChanged, ChooserViewModel.Get(), LOCTEXT("Fallback Result", "Fallback Result: (None)") );
348         Возвращает ResultWidget.ToSharedRef()
350       Иначе
352         Объявляет — const int ColumnIndex = ColumnName.GetNumber() - 1;
353         Если (ColumnIndex < Chooser->ColumnsStructs.Num() && ColumnIndex >=0)
355           Объявляет — FChooserColumnBase* Column = &Chooser->ColumnsStructs[ColumnIndex].GetMutable<FChooserColumnBase>();
356           Объявляет — const UStruct * ColumnStruct = Chooser->ColumnsStructs[ColumnIndex].GetScriptStruct();
358           Объявляет — TSharedPtr<SWidget> ColumnWidget = FObjectChooserWidgetFactories::CreateColumnWidget(Column, ColumnStruct, Chooser->GetRootChooser(), -2);
360           Если (ColumnWidget.IsValid())
362             Возвращает SNew(SOverlay) + SOverlay::Slot() [ SNew(SBorder) .BorderBackgroundColor(FLinearColor(0,0,0,0)) .Padding(FMargin(4,0)) .Content() [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SColorBlock).Color_Lambda([this, ColumnIndex](){ return TableHasFocus.Get() ? FStyleColors::Select.GetSpecifiedColor() : FStyleColors::SelectInactive.GetSpecifiedColor(); } ) .Visibility_Lambda( [this, ColumnIndex]() { if (ChooserViewModel->IsColumnSelected(ColumnIndex)) { return EVisibility::Visible; } return EVisibility::Hidden; }) ] + SOverlay::Slot() [ ColumnWidget.ToSharedRef() ] ] ]
394   Иначе
394     Если (RowIndex->RowIndex == SpecialIndex_AddRow)
397       Объявляет — bool bIsLeftmostColumn;
398       Если (Chooser->ResultType != EObjectChooserResultType::NoPrimaryResult)
400         Записывает в bIsLeftmostColumn значение ColumnName == Result
402       Иначе
402         Если (Chooser->ColumnsStructs.IsEmpty())
404           Записывает в bIsLeftmostColumn значение ColumnName == AddColumn
406         Иначе
408           Записывает в bIsLeftmostColumn значение ColumnName.GetNumber() == 1
411       Если (bIsLeftmostColumn)
413         Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot().AutoWidth() [ SNew(SChooserCreateRowButton).ViewModel(ChooserViewModel) ]
421 Возвращает SNullWidget::NullWidget
```

<a id="sym-124787"></a>

## UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn::__anon8f1c65820702

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.cpp, строка 109 · function

```
UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn::__anon8f1c65820702()
```

Лямбда AST · строки 109–115

```
108 Захват лямбды — [this]
110 Если (Chooser->IsRowDisabled(RowIndex->RowIndex))
112   Возвращает EVisibility::HitTestInvisible
114 Возвращает EVisibility::Hidden
```

<a id="sym-124788"></a>

## UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn::__anon8f1c65820802

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.cpp, строка 122 · function

```
UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn::__anon8f1c65820802()
```

Лямбда AST · строки 122–125

```
121 Захват лямбды — [this]
123 Вызывает check(ChooserViewModel)
124 Вызывает ChooserViewModel->AutoPopulateRow(RowIndex->RowIndex)
```

<a id="sym-124789"></a>

## UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn::__anon8f1c65820902

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.cpp, строка 137 · function

```
UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn::__anon8f1c65820902(const UScriptStruct* ChosenStruct)
```

Лямбда AST · строки 137–152

```
136 Захват лямбды — [this, InRowIndex = RowIndex->RowIndex, ChooserWidgetValueChanged]
138 Объявляет — UChooserTable* ContextOwner = Chooser->GetRootChooser();
139 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Change Row Result Type", "Change Row Result Type"));
140 Вызывает Chooser->Modify(true)
141 Вызывает Chooser->ResultsStructs[InRowIndex].InitializeAs(ChosenStruct)
142 Вызывает FObjectChooserWidgetFactories::CreateWidget( false, Chooser, FObjectChooserBase::StaticStruct(), Chooser->ResultsStructs[InRowIndex].GetMutableMemory(), ChosenStruct, ContextOwner->OutputObjectType, FOnStructPicked(), &CacheBorder, ChooserWidgetValueChanged)
```

<a id="sym-124790"></a>

## UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn::__anon8f1c65820a02

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.cpp, строка 168 · function

```
UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn::__anon8f1c65820a02()
```

Лямбда AST · строки 168–174

```
167 Захват лямбды — [this]
169 Если (Chooser->IsRowDisabled(RowIndex->RowIndex))
171   Возвращает EVisibility::HitTestInvisible
173 Возвращает EVisibility::Hidden
```

<a id="sym-124791"></a>

## UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn::__anon8f1c65820b02

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.cpp, строка 201 · function

```
UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn::__anon8f1c65820b02()
```

Лямбда AST · строки 201–201

```
201 Захват лямбды — [this, ColumnIndex]
201 Возвращает TableHasFocus.Get() ? FStyleColors::Select.GetSpecifiedColor() : FStyleColors::SelectInactive.GetSpecifiedColor()
```

<a id="sym-124792"></a>

## UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn::__anon8f1c65820c02

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.cpp, строка 204 · function

```
UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn::__anon8f1c65820c02()
```

Лямбда AST · строки 204–210

```
203 Захват лямбды — [this, ColumnIndex]
205 Если (ChooserViewModel->IsColumnSelected(ColumnIndex))
207   Возвращает EVisibility::Visible
209 Возвращает EVisibility::Hidden
```

<a id="sym-124793"></a>

## UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn::__anon8f1c65820d02

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.cpp, строка 222 · function

```
UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn::__anon8f1c65820d02()
```

Лямбда AST · строки 222–258

```
221 Захват лямбды — [this,Column]
223 Если (Chooser->GetDebugTestValuesValid())
225   Если (Column->HasCosts())
227     Если (!Column->HasFilters() || Column->EditorTestFilter(RowIndex->RowIndex))
229       Объявляет — const double Cost = Column->EditorTestCost(RowIndex->RowIndex);
231       Объявляет — const FLinearColor Low(0.0f, 1.0f, 0.0f, 0.30f);
232       Объявляет — const FLinearColor Mid(0.8f, 0.8f, 0.0f, 0.30f);
233       Объявляет — const FLinearColor High(1.0f, 0.0f, 0.0f, 0.20f);
235       Если (Cost < 0.5)
237         Возвращает FLinearColor::LerpUsingHSV(Low, Mid, FMath::Clamp(Cost * 2.0, 0.0f, 1.0f))
239       Иначе
241         Возвращает FLinearColor::LerpUsingHSV(Mid, High, FMath::Clamp((Cost - 0.5) * 2.0, 0.0f, 1.0f))
245   Иначе
245     Если (Column->HasFilters())
247       Если (Column->EditorTestFilter(RowIndex->RowIndex))
249         Возвращает TestPassedColor
251       Иначе
253         Возвращает TestFailedColor
257 Возвращает FLinearColor::Transparent
```

<a id="sym-124794"></a>

## UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn::__anon8f1c65820e02

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.cpp, строка 266 · function

```
UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn::__anon8f1c65820e02()
```

Лямбда AST · строки 266–272

```
265 Захват лямбды — [this,Column]
267 Если (Chooser->IsRowDisabled(RowIndex->RowIndex) || Column->bDisabled)
269   Возвращает EVisibility::HitTestInvisible
271 Возвращает EVisibility::Hidden
```

<a id="sym-124795"></a>

## UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn::__anon8f1c65820f02

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.cpp, строка 300 · function

```
UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn::__anon8f1c65820f02()
```

Лямбда AST · строки 300–302

```
299 Захват лямбды — [this]
301 Возвращает Chooser->GetDebugTestValuesValid() && Chooser->GetDebugSelectedRows().Contains(RowIndex->RowIndex) ? EVisibility::HitTestInvisible : EVisibility::Hidden
```

<a id="sym-124796"></a>

## UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn::__anon8f1c65821002

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.cpp, строка 310 · function

```
UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn::__anon8f1c65821002()
```

Лямбда AST · строки 310–313

```
309 Захват лямбды — [this]
311 Вызывает check(ChooserViewModel)
312 Вызывает ChooserViewModel->AutoPopulateRow(RowIndex->RowIndex)
```

<a id="sym-124797"></a>

## UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn::__anon8f1c65821102

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.cpp, строка 323 · function

```
UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn::__anon8f1c65821102(const UScriptStruct* ChosenStruct)
```

Лямбда AST · строки 323–341

```
322 Захват лямбды — [this, InRowIndex = RowIndex->RowIndex, ChooserWidgetValueChanged]
324 Объявляет — UChooserTable* ContextOwner = Chooser->GetRootChooser();
325 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Change Row Result Type", "Change Row Result Type"));
326 Вызывает Chooser->Modify(true)
327 Вызывает Chooser->FallbackResult.InitializeAs(ChosenStruct)
328 Вызывает FObjectChooserWidgetFactories::CreateWidget( false, Chooser, FObjectChooserBase::StaticStruct(), Chooser->FallbackResult.GetMutableMemory(), ChosenStruct, ContextOwner->OutputObjectType, FOnStructPicked(), &CacheBorder, ChooserWidgetValueChanged, ChooserViewModel.Get(), LOCTEXT("Fallback Result", "Fallback Result: (None)") )
```

<a id="sym-124798"></a>

## UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn::__anon8f1c65821202

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.cpp, строка 373 · function

```
UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn::__anon8f1c65821202()
```

Лямбда AST · строки 373–373

```
373 Захват лямбды — [this, ColumnIndex]
373 Возвращает TableHasFocus.Get() ? FStyleColors::Select.GetSpecifiedColor() : FStyleColors::SelectInactive.GetSpecifiedColor()
```

<a id="sym-124799"></a>

## UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn::__anon8f1c65821302

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.cpp, строка 376 · function

```
UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn::__anon8f1c65821302()
```

Лямбда AST · строки 376–382

```
375 Захват лямбды — [this, ColumnIndex]
377 Если (ChooserViewModel->IsColumnSelected(ColumnIndex))
379   Возвращает EVisibility::Visible
381 Возвращает EVisibility::Hidden
```

<a id="sym-124800"></a>

## UE::ChooserEditor::SChooserTableRow::OnDragEnter

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.cpp, строка 424 · function

```
void UE::ChooserEditor::SChooserTableRow::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 424–483

```
426 Записывает в bDropSupported значение false
427 Если (TSharedPtr<FChooserRowDragDropOp> Operation = DragDropEvent.GetOperationAs<FChooserRowDragDropOp>())
429   Записывает в bDropSupported значение true
431 Иначе
431   Если (TSharedPtr<FAssetDragDropOp> ContentDragDropOp = DragDropEvent.GetOperationAs<FAssetDragDropOp>())
433     Если (Chooser->ResultType == EObjectChooserResultType::ObjectResult)
435       Записывает в bDropSupported значение true
436       Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
437       Объявляет — UObject* Object = static_cast<UObject*>(Chooser);
438       Вызывает AssetReferenceFilterContext.AddReferencingAssets(TArrayView(&Object, 1))
439       Объявляет — TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = GEditor ? GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext) : nullptr;
441       Объявляет — UChooserTable* ContextOwner = Chooser->GetRootChooser();
442       Перебор — for (const FAssetData& Asset : ContentDragDropOp->GetAssets())
444         Если (AssetReferenceFilter.IsValid())
446           Если (!AssetReferenceFilter->PassesFilter(Asset))
448             Записывает в bDropSupported значение false
449             Выходит из ближайшего цикла или switch — break;
453         Если (ContextOwner->OutputObjectType)
455           Объявляет — const UClass* AssetClass = Asset.GetClass();
457           Если (AssetClass->IsChildOf(UChooserTable::StaticClass()))
459             Объявляет — const UChooserTable* DraggedChooserTable = Cast<UChooserTable>(Asset.GetAsset());
462             Если (DraggedChooserTable->ResultType == EObjectChooserResultType::ClassResult || DraggedChooserTable->OutputObjectType == nullptr || !DraggedChooserTable->OutputObjectType->IsChildOf(ContextOwner->OutputObjectType))
466               Записывает в bDropSupported значение false
467               Выходит из ближайшего цикла или switch — break;
470           Иначе
470             Если (!AssetClass->IsChildOf(ContextOwner->OutputObjectType))
472               Записывает в bDropSupported значение false
473               Выходит из ближайшего цикла или switch — break;
480 Объявляет — float Center = MyGeometry.Position.Y + MyGeometry.Size.Y;
481 Записывает в bDropAbove значение DragDropEvent.GetScreenSpacePosition().Y < Center
482 Записывает в bDragActive значение true
```

<a id="sym-124801"></a>

## UE::ChooserEditor::SChooserTableRow::OnDragLeave

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.cpp, строка 484 · function

```
void UE::ChooserEditor::SChooserTableRow::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

Выполняет присваивание bDragActive из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 484–487

```
486 Записывает в bDragActive значение false
```

<a id="sym-124802"></a>

## UE::ChooserEditor::SChooserTableRow::OnDragOver

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.cpp, строка 489 · function

```
FReply UE::ChooserEditor::SChooserTableRow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 489–496

```
491 Записывает в DragActiveCounter значение 2
492 Записывает в bDragActive значение true
493 Объявляет — float Center = MyGeometry.AbsolutePosition.Y + MyGeometry.Size.Y/2;
494 Записывает в bDropAbove значение DragDropEvent.GetScreenSpacePosition().Y < Center
495 Возвращает FReply::Handled()
```

<a id="sym-124803"></a>

## UE::ChooserEditor::SChooserTableRow::OnDrop

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.cpp, строка 498 · function

```
FReply UE::ChooserEditor::SChooserTableRow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 498–599

```
500 Записывает в bDragActive значение false
502 Если (!bDropSupported)
504   Возвращает FReply::Unhandled()
507 Если (TSharedPtr<FChooserRowDragDropOp> Operation = DragDropEvent.GetOperationAs<FChooserRowDragDropOp>())
509   Объявляет — int NewRowIndex;
510   Если (!Chooser->ResultsStructs.IsValidIndex(RowIndex->RowIndex))
513     Записывает в NewRowIndex значение Chooser->ResultsStructs.Num()
515   Иначе
515     Если (bDropAbove)
517       Записывает в NewRowIndex значение RowIndex->RowIndex
519     Иначе
521       Записывает в NewRowIndex значение RowIndex->RowIndex+1
523   Вызывает ChooserViewModel->PasteInternal(Operation->RowData, NewRowIndex)
524   Вызывает GEditor->EndTransaction()
526 Иначе
526   Если (TSharedPtr<FAssetDragDropOp> ContentDragDropOp = DragDropEvent.GetOperationAs<FAssetDragDropOp>())
528     Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("DragDropAssets","Drag and Drop Assets into Chooser"));
529     Вызывает Chooser->Modify(true)
531     Если (Chooser->ResultType == EObjectChooserResultType::ObjectResult)
533       Объявляет — int InsertRowIndex = RowIndex->RowIndex;
534       Если (!Chooser->ResultsStructs.IsValidIndex(RowIndex->RowIndex))
537         Записывает в InsertRowIndex значение Chooser->ResultsStructs.Num()
539       Иначе
539         Если (!bDropAbove)
541           Записывает в InsertRowIndex значение RowIndex->RowIndex + 1
544       Если (bDropSupported)
546         Объявляет — TArray<FInstancedStruct> NewResults;
547         Объявляет — const TArray<FAssetData>& AssetList = ContentDragDropOp->GetAssets();
548         Вызывает NewResults.Reserve(AssetList.Num())
550         Перебор — for (const FAssetData& Asset : AssetList)
552           Объявляет — const UClass* AssetClass = Asset.GetClass();
554           Вызывает NewResults.SetNum(NewResults.Num()+1)
555           Объявляет — FInstancedStruct& NewResult = NewResults.Last();
557           Если (AssetClass->IsChildOf(UChooserTable::StaticClass()))
559             Вызывает NewResult.InitializeAs(FEvaluateChooser::StaticStruct())
560             Записывает в NewResult.GetMutable<FEvaluateChooser>().Chooser значение Cast<UChooserTable>(Asset.GetAsset())
562           Иначе
564             Объявляет — UChooserTable* ContextOwner = Chooser->GetRootChooser();
565             Если (ContextOwner->OutputObjectType == nullptr || ensure(AssetClass->IsChildOf(ContextOwner->OutputObjectType)))
567               Вызывает NewResult.InitializeAs(FAssetChooser::StaticStruct())
568               Записывает в NewResult.GetMutable<FAssetChooser>().Asset значение Asset.GetAsset()
573         Вызывает Chooser->ResultsStructs.Insert(NewResults, InsertRowIndex)
574         Вызывает Chooser->DisabledRows.InsertZeroed(InsertRowIndex, NewResults.Num())
577         Перебор — for(FInstancedStruct& ColumnData : Chooser->ColumnsStructs)
579           Объявляет — FChooserColumnBase& Column = ColumnData.GetMutable<FChooserColumnBase>();
580           Вызывает Column.InsertRows(InsertRowIndex, NewResults.Num())
583         Вызывает ChooserViewModel->ClearSelectedRows()
584         Вызывает ChooserViewModel->RefreshAll()
586         Объявляет — TArray<int32, TInlineAllocator<256>> RowsToSelect;
587         Вызывает RowsToSelect.Reserve(NewResults.Num())
588         Цикл — for(int Index = InsertRowIndex; Index < InsertRowIndex + NewResults.Num(); Index++)
590           Вызывает ChooserViewModel->AutoPopulateRow(Index)
591           Вызывает RowsToSelect.Add(Index)
593         Вызывает ChooserViewModel->SelectRows(RowsToSelect)
598 Возвращает FReply::Handled()
```

<a id="sym-124804"></a>

## UE::ChooserEditor::SChooserTableRow::Tick

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.cpp, строка 602 · function

```
void UE::ChooserEditor::SChooserTableRow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 602–612

```
604 Операция — DragActiveCounter --
605 Если (DragActiveCounter < 0)
607   Записывает в DragActiveCounter значение 0
608   Записывает в bDragActive значение false
611 Вызывает SMultiColumnTableRow<TSharedPtr<FChooserTableRow, ESPMode::ThreadSafe>>::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-124805"></a>

## UE::ChooserEditor::FChooserTableRow::FChooserTableRow

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.h, строка 16 · function

```
UE::ChooserEditor::FChooserTableRow::FChooserTableRow(int32 i)
```

Выполняет присваивание RowIndex из i. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–16

```
16 Записывает в RowIndex значение i
```

<a id="sym-124806"></a>

## UE::ChooserEditor::SChooserTableRow::SLATE_BEGIN_ARGS

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.h, строка 23 · function

```
UE::ChooserEditor::SChooserTableRow::SLATE_BEGIN_ARGS(SChooserTableRow)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-124807"></a>

## UE::ChooserEditor::SChooserTableRow::SLATE_ARGUMENT

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.h, строка 25 · prototype

```
UE::ChooserEditor::SChooserTableRow::SLATE_ARGUMENT(TSharedPtr<FChooserTableRow>,Entry)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The list item for this row
```

<a id="sym-124808"></a>

## UE::ChooserEditor::SChooserTableRow::Construct

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.h, строка 33 · prototype

```
void UE::ChooserEditor::SChooserTableRow::Construct(const FArguments & Args,const TSharedRef<STableViewBase> & OwnerTableView)
```

[Разбор связанной реализации](symbols-0125.md#sym-124779)

<a id="sym-124809"></a>

## UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.h, строка 36 · prototype

```
TSharedRef<SWidget> UE::ChooserEditor::SChooserTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0125.md#sym-124786)

Комментарий исходника

```
Overridden from SMultiColumnTableRow.  Generates a widget for this column of the list view.
```

<a id="sym-124810"></a>

## UE::ChooserEditor::SChooserTableRow::OnDragEnter

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.h, строка 37 · prototype

```
void UE::ChooserEditor::SChooserTableRow::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0125.md#sym-124800)

<a id="sym-124811"></a>

## UE::ChooserEditor::SChooserTableRow::OnDragLeave

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.h, строка 38 · prototype

```
void UE::ChooserEditor::SChooserTableRow::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0125.md#sym-124801)

<a id="sym-124812"></a>

## UE::ChooserEditor::SChooserTableRow::OnDragOver

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.h, строка 39 · prototype

```
FReply UE::ChooserEditor::SChooserTableRow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0125.md#sym-124802)

<a id="sym-124813"></a>

## UE::ChooserEditor::SChooserTableRow::OnDrop

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.h, строка 40 · prototype

```
FReply UE::ChooserEditor::SChooserTableRow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0125.md#sym-124803)

<a id="sym-124814"></a>

## UE::ChooserEditor::SChooserTableRow::Tick

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableRow.h, строка 41 · prototype

```
void UE::ChooserEditor::SChooserTableRow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0125.md#sym-124804)

<a id="sym-124815"></a>

## UE::ChooserEditor::SChooserTableWidget::TableHasFocus

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 24 · function

```
bool UE::ChooserEditor::SChooserTableWidget::TableHasFocus() const
```

AST · строки 24–31

```
26 Если (TableView)
28   Возвращает TableView->HasKeyboardFocus()
30 Возвращает false
```

<a id="sym-124816"></a>

## UE::ChooserEditor::SChooserTableWidget::ClearSelection

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 33 · function

```
void UE::ChooserEditor::SChooserTableWidget::ClearSelection()
```

AST · строки 33–39

```
35 Если (TableView)
37   Вызывает TableView->ClearSelection()
```

<a id="sym-124817"></a>

## UE::ChooserEditor::SChooserTableWidget::GetSelectedItems

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 41 · function

```
void UE::ChooserEditor::SChooserTableWidget::GetSelectedItems(TArray<TSharedPtr<FChooserTableRow>> & SelectedItems)
```

Передаёт управление TableView->GetSelectedItems с аргументами SelectedItems. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает TableView->GetSelectedItems(SelectedItems)
```

<a id="sym-124818"></a>

## UE::ChooserEditor::SChooserTableWidget::GetSelectedColumn

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 46 · function

```
int UE::ChooserEditor::SChooserTableWidget::GetSelectedColumn() const
```

AST · строки 46–53

```
48 Если (ChooserViewModel)
50   Возвращает ChooserViewModel->GetSelectedColumn()
52 Возвращает INDEX_NONE
```

<a id="sym-124819"></a>

## UE::ChooserEditor::SChooserTableWidget::UpdateTableColumns

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 55 · function

```
void UE::ChooserEditor::SChooserTableWidget::UpdateTableColumns()
```

AST · строки 55–136

```
57 Если (ChooserViewModel)
59   Объявляет — UChooserTable* Chooser = ChooserViewModel->GetChooser();
61   Вызывает HeaderRow->ClearColumns()
63   Вызывает HeaderRow->AddColumn(SHeaderRow::Column("Handles") .DefaultLabel(FText()) .ManualWidth(30))
67   Если (Chooser->ResultType != EObjectChooserResultType::NoPrimaryResult)
69     Вызывает HeaderRow->AddColumn(SHeaderRow::Column("Result") .ManualWidth_Lambda([Chooser]() { return Chooser->EditorResultsColumnWidth; } ) .OnWidthChanged_Lambda([Chooser](float NewWidth) { Chooser->EditorResultsColumnWidth = NewWidth; }) .HeaderContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Top) [ SNew(STextBlock) .Text(LOCTEXT("Result", "Result")) .ToolTipText(LOCTEXT("ResultTooltip", "The Result is the asset which will be returned if a row is selected (or other Chooser to evaluate to get the asset to return")) ] ])
85   Объявляет — FName ColumnId("ChooserColumn", 1);
86   Объявляет — int NumColumns = Chooser->ColumnsStructs.Num();
87   Цикл — for(int ColumnIndex = 0; ColumnIndex < NumColumns; ColumnIndex++)
89     Объявляет — FChooserColumnBase& Column = Chooser->ColumnsStructs[ColumnIndex].GetMutable<FChooserColumnBase>();
91     Объявляет — TSharedPtr<SWidget> HeaderWidget = FObjectChooserWidgetFactories::CreateColumnWidget(&Column, Chooser->ColumnsStructs[ColumnIndex].GetScriptStruct(), Chooser->GetRootChooser(), -1);
92     Если (!HeaderWidget.IsValid())
94       Записывает в HeaderWidget значение SNullWidget::NullWidget
97     Вызывает HeaderRow->AddColumn(SHeaderRow::FColumn::FArguments() .ColumnId(ColumnId) .ManualWidth(Column.EditorColumnWidth) .ManualWidth_Lambda([&Column]() { return Column.EditorColumnWidth; } ) .OnWidthChanged_Lambda([&Column](float NewWidth) { Column.EditorColumnWidth = NewWidth; }) .HeaderComboVisibility(EHeaderComboVisibility::Ghosted) .HeaderContent() [ SNew(SChooserColumnHandle) .ViewModel(ChooserViewModel) .TableHasFocus_Raw(this, &SChooserTableWidget::TableHasFocus) .ColumnIndex(ColumnIndex) .NoDropAfter(Chooser->ColumnsStructs[ColumnIndex].Get<FChooserColumnBase>().IsRandomizeColumn()) [ HeaderWidget.ToSharedRef() ] ])
116     Вызывает ColumnId.SetNumber(ColumnId.GetNumber() + 1)
119   Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId("Add") .FillWidth(1.0) .HeaderContent( ) [ SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot().MaxWidth(150) [ CreateColumnComboButton.ToSharedRef() ] ] ] )
```

<a id="sym-124820"></a>

## UE::ChooserEditor::SChooserTableWidget::UpdateTableColumns::__anonba34ae6e0102

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 70 · function

```
UE::ChooserEditor::SChooserTableWidget::UpdateTableColumns::__anonba34ae6e0102()
```

Лямбда AST · строки 70–70

```
70 Захват лямбды — [Chooser]
70 Возвращает Chooser->EditorResultsColumnWidth
```

<a id="sym-124821"></a>

## UE::ChooserEditor::SChooserTableWidget::UpdateTableColumns::__anonba34ae6e0202

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 71 · function

```
UE::ChooserEditor::SChooserTableWidget::UpdateTableColumns::__anonba34ae6e0202(float NewWidth)
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — [Chooser]
71 Записывает в Chooser->EditorResultsColumnWidth значение NewWidth
```

<a id="sym-124822"></a>

## UE::ChooserEditor::SChooserTableWidget::UpdateTableColumns::__anonba34ae6e0302

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 100 · function

```
UE::ChooserEditor::SChooserTableWidget::UpdateTableColumns::__anonba34ae6e0302()
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — [&Column]
100 Возвращает Column.EditorColumnWidth
```

<a id="sym-124823"></a>

## UE::ChooserEditor::SChooserTableWidget::UpdateTableColumns::__anonba34ae6e0402

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 101 · function

```
UE::ChooserEditor::SChooserTableWidget::UpdateTableColumns::__anonba34ae6e0402(float NewWidth)
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — [&Column]
101 Записывает в Column.EditorColumnWidth значение NewWidth
```

<a id="sym-124824"></a>

## UE::ChooserEditor::SChooserTableWidget::UpdateTableRows

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 138 · function

```
void UE::ChooserEditor::SChooserTableWidget::UpdateTableRows()
```

AST · строки 138–172

```
140 Объявляет — UChooserTable* Chooser = ChooserViewModel->GetChooser();
142 Объявляет — int32 NewNum = Chooser->ResultsStructs.Num();
143 Вызывает Chooser->DisabledRows.SetNum(NewNum)
146 Вызывает TableRows.SetNum(0, EAllowShrinking::No)
147 Цикл — for(int i =0; i < NewNum; i++)
149   Вызывает TableRows.Add(MakeShared<FChooserTableRow>(i))
153 Если (Chooser->FallbackResult.IsValid())
155   Вызывает TableRows.Add(MakeShared<FChooserTableRow>(SChooserTableRow::SpecialIndex_Fallback))
159 Вызывает TableRows.Add(MakeShared<FChooserTableRow>(SChooserTableRow::SpecialIndex_AddRow))
162 Перебор — for(FInstancedStruct& ColumnData : Chooser->ColumnsStructs)
164   Объявляет — FChooserColumnBase& Column = ColumnData.GetMutable<FChooserColumnBase>();
165   Вызывает Column.SetNumRows(NewNum)
168 Если (TableView.IsValid())
170   Вызывает TableView->RebuildList()
```

<a id="sym-124825"></a>

## UE::ChooserEditor::SChooserTableWidget::GenerateRowContextMenu

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 174 · function

```
TSharedPtr<SWidget> UE::ChooserEditor::SChooserTableWidget::GenerateRowContextMenu()
```

AST · строки 174–180

```
176 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
177 Объявляет — FToolMenuContext ToolMenuContext;
178 Вызывает ToolMenuContext.AppendCommandList(CommandList)
179 Возвращает ToolMenus->GenerateWidget(FChooserTableEditor::ContextMenuName, ToolMenuContext)
```

<a id="sym-124826"></a>

## UE::ChooserEditor::SChooserTableWidget::GenerateTableRow

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 182 · function

```
TSharedRef<ITableRow> UE::ChooserEditor::SChooserTableWidget::GenerateTableRow(TSharedPtr<FChooserTableRow> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 182–188

```
184 Объявляет — UChooserTable* Chooser = ChooserViewModel->GetChooser();
186 Возвращает SNew(SChooserTableRow, OwnerTable) .Entry(InItem).Chooser(Chooser).ViewModel(ChooserViewModel).TableHasFocus(this, &SChooserTableWidget::TableHasFocus)
```

<a id="sym-124827"></a>

## UE::ChooserEditor::SChooserTableWidget::SelectRow

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 190 · function

```
void UE::ChooserEditor::SChooserTableWidget::SelectRow(int32 RowIndex,bool bClear)
```

AST · строки 190–206

```
192 Если (TSharedPtr<FChooserTableRow>* Row = TableRows.FindByPredicate([RowIndex](const TSharedPtr<FChooserTableRow>& InRow) { return InRow->RowIndex == RowIndex; }))
197   Если (!TableView->IsItemSelected(*Row))
199     Если (bClear)
201       Вызывает TableView->ClearSelection()
203     Вызывает TableView->SetItemSelection(*Row, true, ESelectInfo::OnMouseClick)
```

<a id="sym-124828"></a>

## UE::ChooserEditor::SChooserTableWidget::SelectRow::__anonba34ae6e0502

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 193 · function

```
UE::ChooserEditor::SChooserTableWidget::SelectRow::__anonba34ae6e0502(const TSharedPtr<FChooserTableRow>& InRow)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [RowIndex]
194 Возвращает InRow->RowIndex == RowIndex
```

<a id="sym-124829"></a>

## UE::ChooserEditor::SChooserTableWidget::SelectRows

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 208 · function

```
void UE::ChooserEditor::SChooserTableWidget::SelectRows(const TConstArrayView<int32> Rows)
```

AST · строки 208–223

```
211 Вызывает TableView->ClearSelection()
212 Объявляет — TArray<TSharedPtr<FChooserTableRow>> RowsToSelect;
214 Перебор — for (TSharedPtr<FChooserTableRow>& Row : TableRows)
216   Если (Rows.Contains(Row->RowIndex))
218     Вызывает RowsToSelect.Add(Row)
222 Вызывает TableView->SetItemSelection(RowsToSelect, true)
```

<a id="sym-124830"></a>

## UE::ChooserEditor::SChooserTableWidget::Construct

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 226 · function

```
void UE::ChooserEditor::SChooserTableWidget::Construct(const FArguments & InArgs)
```

AST · строки 226–310

```
228 Записывает в ChooserViewModel значение StaticCastSharedPtr<FChooserTableViewModel>(InArgs._ViewModel)
229 Вызывает check(ChooserViewModel)
231 Вызывает BindCommands(InArgs._Commands)
233 Записывает в ChooserViewModel->RefreshTableRowsDelegate значение FRefreshTable::CreateLambda([WeakPtr = AsWeak()]() { if (TSharedPtr<SWidget> Ptr = WeakPtr.Pin()) { StaticCastSharedPtr<SChooserTableWidget>(Ptr)->UpdateTableRows(); } })
241 Записывает в ChooserViewModel->RefreshTableColumnsDelegate значение FRefreshTable::CreateLambda([WeakPtr = AsWeak()]() { if (TSharedPtr<SWidget> Ptr = WeakPtr.Pin()) { StaticCastSharedPtr<SChooserTableWidget>(Ptr)->UpdateTableColumns(); } })
249 Записывает в ChooserViewModel->SelectRowsDelegate значение FSelectRows::CreateLambda([WeakPtr = AsWeak()](TConstArrayView<int32> Rows) { if (TSharedPtr<SWidget> Ptr = WeakPtr.Pin()) { StaticCastSharedPtr<SChooserTableWidget>(Ptr)->SelectRows(Rows); } })
257 Записывает в CreateColumnComboButton значение SNew(SChooserCreateColumnButton).ViewModel(ChooserViewModel)
259 Записывает в HeaderRow значение SNew(SHeaderRow)
260 Вызывает UpdateTableColumns()
262 Объявляет — TSharedRef VerticalScrollbar = SNew(SScrollBar);
264 Записывает в TableView значение SNew(SListView<TSharedPtr<FChooserTableRow>>) .OnKeyDownHandler_Lambda([Commands = InArgs._Commands](const FGeometry&, const FKeyEvent& Event) { if (Commands) { if (Commands->ProcessCommandBindings(Event)) { return FReply::Handled(); } } return FReply::Unhandled(); }) .ListItemsSource(&TableRows) .OnContextMenuOpening(this, &SChooserTableWidget::GenerateRowContextMenu) .OnGenerateRow(this, &SChooserTableWidget::GenerateTableRow) .HeaderRow(HeaderRow) .ConsumeMouseWheel(EConsumeMouseWheel::Always) .ExternalScrollbar(VerticalScrollbar) .OnSelectionChanged_Lambda([this](TSharedPtr<FChooserTableRow>, ESelectInfo::Type SelectInfo) { TArray<TSharedPtr<FChooserTableRow>> SelectedItems; GetSelectedItems(SelectedItems); TArray<int32> SelectedRows; for (TSharedPtr<FChooserTableRow> RowItem : SelectedItems) { SelectedRows.Add(RowItem->RowIndex); } ChooserViewModel->SetSelectedRows(SelectedRows); })
294 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SScrollBox).Orientation(Orient_Horizontal) + SScrollBox::Slot().FillContentSize(1.0f) [ TableView.ToSharedRef() ] ] + SHorizontalBox::Slot().AutoWidth() [ VerticalScrollbar ] ]
```

<a id="sym-124831"></a>

## UE::ChooserEditor::SChooserTableWidget::Construct::__anonba34ae6e0602

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 234 · function

```
UE::ChooserEditor::SChooserTableWidget::Construct::__anonba34ae6e0602()
```

Лямбда AST · строки 234–239

```
233 Захват лямбды — [WeakPtr = AsWeak()]
235 Если (TSharedPtr<SWidget> Ptr = WeakPtr.Pin())
237   Вызывает StaticCastSharedPtr<SChooserTableWidget>(Ptr)->UpdateTableRows()
```

<a id="sym-124832"></a>

## UE::ChooserEditor::SChooserTableWidget::Construct::__anonba34ae6e0702

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 242 · function

```
UE::ChooserEditor::SChooserTableWidget::Construct::__anonba34ae6e0702()
```

Лямбда AST · строки 242–247

```
241 Захват лямбды — [WeakPtr = AsWeak()]
243 Если (TSharedPtr<SWidget> Ptr = WeakPtr.Pin())
245   Вызывает StaticCastSharedPtr<SChooserTableWidget>(Ptr)->UpdateTableColumns()
```

<a id="sym-124833"></a>

## UE::ChooserEditor::SChooserTableWidget::Construct::__anonba34ae6e0802

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 250 · function

```
UE::ChooserEditor::SChooserTableWidget::Construct::__anonba34ae6e0802(TConstArrayView<int32> Rows)
```

Лямбда AST · строки 250–255

```
249 Захват лямбды — [WeakPtr = AsWeak()]
251 Если (TSharedPtr<SWidget> Ptr = WeakPtr.Pin())
253   Вызывает StaticCastSharedPtr<SChooserTableWidget>(Ptr)->SelectRows(Rows)
```

<a id="sym-124834"></a>

## UE::ChooserEditor::SChooserTableWidget::Construct::__anonba34ae6e0902

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 266 · function

```
UE::ChooserEditor::SChooserTableWidget::Construct::__anonba34ae6e0902(const FGeometry&, const FKeyEvent& Event)
```

Лямбда AST · строки 266–275

```
265 Захват лямбды — [Commands = InArgs._Commands]
267 Если (Commands)
269   Если (Commands->ProcessCommandBindings(Event))
271     Возвращает FReply::Handled()
274 Возвращает FReply::Unhandled()
```

<a id="sym-124835"></a>

## UE::ChooserEditor::SChooserTableWidget::Construct::__anonba34ae6e0a02

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 283 · function

```
UE::ChooserEditor::SChooserTableWidget::Construct::__anonba34ae6e0a02(TSharedPtr<FChooserTableRow>, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 283–292

```
282 Захват лямбды — [this]
284 Объявляет — TArray<TSharedPtr<FChooserTableRow>> SelectedItems;
285 Вызывает GetSelectedItems(SelectedItems)
286 Объявляет — TArray<int32> SelectedRows;
287 Перебор — for (TSharedPtr<FChooserTableRow> RowItem : SelectedItems)
289   Вызывает SelectedRows.Add(RowItem->RowIndex)
291 Вызывает ChooserViewModel->SetSelectedRows(SelectedRows)
```

<a id="sym-124836"></a>

## UE::ChooserEditor::SChooserTableWidget::~SChooserTableWidget

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 312 · function

```
UE::ChooserEditor::SChooserTableWidget::~SChooserTableWidget()
```

AST · строки 312–314

```
313 Пустое тело функции.
```

<a id="sym-124837"></a>

## UE::ChooserEditor::SChooserTableWidget::HasSelection

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 317 · function

```
bool UE::ChooserEditor::SChooserTableWidget::HasSelection() const
```

Возвращает результат ChooserViewModel->HasSelection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–320

```
319 Возвращает ChooserViewModel->HasSelection()
```

<a id="sym-124838"></a>

## UE::ChooserEditor::SChooserTableWidget::HasRowsSelected

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 322 · function

```
bool UE::ChooserEditor::SChooserTableWidget::HasRowsSelected() const
```

Возвращает результат ChooserViewModel->HasRowsSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–325

```
324 Возвращает ChooserViewModel->HasRowsSelected()
```

<a id="sym-124839"></a>

## UE::ChooserEditor::SChooserTableWidget::HasColumnSelected

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 327 · function

```
bool UE::ChooserEditor::SChooserTableWidget::HasColumnSelected() const
```

Возвращает результат ChooserViewModel->HasColumnSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–330

```
329 Возвращает ChooserViewModel->HasColumnSelected()
```

<a id="sym-124840"></a>

## UE::ChooserEditor::SChooserTableWidget::SelectRootProperties

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 332 · function

```
void UE::ChooserEditor::SChooserTableWidget::SelectRootProperties()
```

Передаёт управление ChooserViewModel->SelectRootProperties без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает ChooserViewModel->SelectRootProperties()
```

<a id="sym-124841"></a>

## UE::ChooserEditor::SChooserTableWidget::CanAutoPopulateSelection

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 337 · function

```
bool UE::ChooserEditor::SChooserTableWidget::CanAutoPopulateSelection() const
```

AST · строки 337–348

```
339 Если (HasColumnSelected())
341   Возвращает ChooserViewModel->CanAutoPopulateColumn(GetSelectedColumn())
343 Иначе
343   Если (HasRowsSelected())
345     Возвращает ChooserViewModel->CanAutoPopulateRows()
347 Возвращает false
```

<a id="sym-124842"></a>

## UE::ChooserEditor::SChooserTableWidget::AutoPopulateSelection

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 350 · function

```
void UE::ChooserEditor::SChooserTableWidget::AutoPopulateSelection()
```

AST · строки 350–360

```
352 Если (HasColumnSelected())
354   Вызывает ChooserViewModel->AutoPopulateColumn(GetSelectedColumn())
356 Иначе
356   Если (HasRowsSelected())
358     Вызывает ChooserViewModel->AutoPopulateRows(ChooserViewModel->GetSelectedRows())
```

<a id="sym-124843"></a>

## UE::ChooserEditor::SChooserTableWidget::AutoPopulateAll

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 362 · function

```
void UE::ChooserEditor::SChooserTableWidget::AutoPopulateAll()
```

Передаёт управление ChooserViewModel->AutoPopulateAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 362–365

```
364 Вызывает ChooserViewModel->AutoPopulateAll()
```

<a id="sym-124844"></a>

## UE::ChooserEditor::SChooserTableWidget::RemoveDisabledData

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 367 · function

```
void UE::ChooserEditor::SChooserTableWidget::RemoveDisabledData()
```

Передаёт управление ChooserViewModel->RemoveDisabledData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 367–370

```
369 Вызывает ChooserViewModel->RemoveDisabledData()
```

<a id="sym-124845"></a>

## UE::ChooserEditor::SChooserTableWidget::DeleteSelection

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 373 · function

```
void UE::ChooserEditor::SChooserTableWidget::DeleteSelection()
```

AST · строки 373–384

```
375 Если (HasColumnSelected())
377   Вызывает ChooserViewModel->DeleteColumn(GetSelectedColumn())
378   Вызывает SelectRootProperties()
380 Иначе
380   Если (HasRowsSelected())
382     Вызывает ChooserViewModel->DeleteRows(ChooserViewModel->GetSelectedRows())
```

<a id="sym-124846"></a>

## UE::ChooserEditor::SChooserTableWidget::DuplicateSelection

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 386 · function

```
void UE::ChooserEditor::SChooserTableWidget::DuplicateSelection()
```

AST · строки 386–396

```
388 Если (HasRowsSelected())
390   Вызывает ChooserViewModel->DuplicateRows(ChooserViewModel->GetSelectedRows())
392 Иначе
392   Если (HasColumnSelected())
394     Вызывает ChooserViewModel->DuplicateColumn(GetSelectedColumn())
```

<a id="sym-124847"></a>

## UE::ChooserEditor::SChooserTableWidget::IsSelectionDisabled

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 398 · function

```
bool UE::ChooserEditor::SChooserTableWidget::IsSelectionDisabled() const
```

AST · строки 398–409

```
400 Если (HasRowsSelected())
402   Возвращает ChooserViewModel->AreRowsDisabled(ChooserViewModel->GetSelectedRows())
404 Иначе
404   Если (HasColumnSelected())
406     Возвращает ChooserViewModel->IsColumnDisabled(GetSelectedColumn())
408 Возвращает false
```

<a id="sym-124848"></a>

## UE::ChooserEditor::SChooserTableWidget::ToggleDisableSelection

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 411 · function

```
void UE::ChooserEditor::SChooserTableWidget::ToggleDisableSelection()
```

AST · строки 411–421

```
413 Если (HasRowsSelected())
415   Вызывает ChooserViewModel->ToggleDisableRows(ChooserViewModel->GetSelectedRows())
417 Иначе
417   Если (HasColumnSelected())
419     Вызывает ChooserViewModel->ToggleDisableColumn(GetSelectedColumn())
```

<a id="sym-124849"></a>

## UE::ChooserEditor::SChooserTableWidget::CopySelection

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 423 · function

```
void UE::ChooserEditor::SChooserTableWidget::CopySelection()
```

AST · строки 423–433

```
425 Если (HasRowsSelected())
427   Вызывает ChooserViewModel->CopyRows(ChooserViewModel->GetSelectedRows())
429 Иначе
429   Если (HasColumnSelected())
431     Вызывает ChooserViewModel->CopyColumn(GetSelectedColumn())
```

<a id="sym-124850"></a>

## UE::ChooserEditor::SChooserTableWidget::CutSelection

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 435 · function

```
void UE::ChooserEditor::SChooserTableWidget::CutSelection()
```

AST · строки 435–449

```
437 Если (HasRowsSelected())
439   Объявляет — TConstArrayView<int32> SelectedRows = ChooserViewModel->GetSelectedRows();
440   Вызывает ChooserViewModel->CopyRows(SelectedRows)
441   Вызывает ChooserViewModel->DeleteRows(SelectedRows)
443 Иначе
443   Если (HasColumnSelected())
445     Объявляет — int ColumnIndex = GetSelectedColumn();
446     Вызывает ChooserViewModel->CopyColumn(ColumnIndex)
447     Вызывает ChooserViewModel->DeleteColumn(ColumnIndex)
```

<a id="sym-124851"></a>

## UE::ChooserEditor::SChooserTableWidget::CanPaste

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 451 · function

```
bool UE::ChooserEditor::SChooserTableWidget::CanPaste() const
```

Возвращает результат ChooserViewModel->CanPaste без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–454

```
453 Возвращает ChooserViewModel->CanPaste()
```

<a id="sym-124852"></a>

## UE::ChooserEditor::SChooserTableWidget::Paste

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 456 · function

```
void UE::ChooserEditor::SChooserTableWidget::Paste()
```

Передаёт управление ChooserViewModel->Paste без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 456–459

```
458 Вызывает ChooserViewModel->Paste()
```

<a id="sym-124853"></a>

## UE::ChooserEditor::SChooserTableWidget::CanMoveRowsUp

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 462 · function

```
bool UE::ChooserEditor::SChooserTableWidget::CanMoveRowsUp()
```

AST · строки 462–465

```
464 Возвращает ChooserViewModel->CanMoveRowsUp(ChooserViewModel->GetSelectedRows())
```

<a id="sym-124854"></a>

## UE::ChooserEditor::SChooserTableWidget::MoveRowsUp

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 467 · function

```
void UE::ChooserEditor::SChooserTableWidget::MoveRowsUp()
```

AST · строки 467–483

```
469 Если (HasRowsSelected())
471   Объявляет — TConstArrayView<int32> SelectedRows = ChooserViewModel->GetSelectedRows();
473   Объявляет — int MinSelectedRow = ChooserViewModel->GetNumRows();
474   Перебор — for(int SelectedRow : SelectedRows)
476     Если (SelectedRow != ColumnWidget_SpecialIndex_Fallback)
478       Записывает в MinSelectedRow значение FMath::Min(SelectedRow, MinSelectedRow)
481   Вызывает ChooserViewModel->MoveRows(SelectedRows, MinSelectedRow - 1)
```

<a id="sym-124855"></a>

## UE::ChooserEditor::SChooserTableWidget::CanMoveRowsDown

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 485 · function

```
bool UE::ChooserEditor::SChooserTableWidget::CanMoveRowsDown()
```

AST · строки 485–488

```
487 Возвращает ChooserViewModel->CanMoveRowsDown(ChooserViewModel->GetSelectedRows())
```

<a id="sym-124856"></a>

## UE::ChooserEditor::SChooserTableWidget::MoveRowsDown

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 490 · function

```
void UE::ChooserEditor::SChooserTableWidget::MoveRowsDown()
```

AST · строки 490–503

```
492 Если (HasRowsSelected())
494   Объявляет — TConstArrayView<int32> SelectedRows = ChooserViewModel->GetSelectedRows();
496   Объявляет — int MaxSelectedRow = -1;
497   Перебор — for(int SelectedRow : SelectedRows)
499     Записывает в MaxSelectedRow значение FMath::Max(SelectedRow, MaxSelectedRow)
501   Вызывает ChooserViewModel->MoveRows(SelectedRows, MaxSelectedRow + 2)
```

<a id="sym-124857"></a>

## UE::ChooserEditor::SChooserTableWidget::CanMoveColumnLeft

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 505 · function

```
bool UE::ChooserEditor::SChooserTableWidget::CanMoveColumnLeft()
```

AST · строки 505–508

```
507 Возвращает ChooserViewModel->CanMoveColumnLeft(GetSelectedColumn())
```

<a id="sym-124858"></a>

## UE::ChooserEditor::SChooserTableWidget::MoveColumnLeft

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 510 · function

```
void UE::ChooserEditor::SChooserTableWidget::MoveColumnLeft()
```

AST · строки 510–513

```
512 Вызывает ChooserViewModel->MoveColumnLeft(GetSelectedColumn())
```

<a id="sym-124859"></a>

## UE::ChooserEditor::SChooserTableWidget::CanMoveColumnRight

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 515 · function

```
bool UE::ChooserEditor::SChooserTableWidget::CanMoveColumnRight()
```

AST · строки 515–518

```
517 Возвращает ChooserViewModel->CanMoveColumnRight(GetSelectedColumn())
```

<a id="sym-124860"></a>

## UE::ChooserEditor::SChooserTableWidget::MoveColumnRight

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 520 · function

```
void UE::ChooserEditor::SChooserTableWidget::MoveColumnRight()
```

AST · строки 520–523

```
522 Вызывает ChooserViewModel->MoveColumnRight(GetSelectedColumn())
```

<a id="sym-124861"></a>

## UE::ChooserEditor::SChooserTableWidget::BindCommands

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.cpp, строка 525 · function

```
void UE::ChooserEditor::SChooserTableWidget::BindCommands(TSharedPtr<FUICommandList> InCommandList)
```

AST · строки 525–616

```
527 Записывает в CommandList значение InCommandList
529 Объявляет — const FChooserTableEditorCommands& Commands = FChooserTableEditorCommands::Get();
531 Вызывает CommandList->MapAction( Commands.EditChooserSettings, FExecuteAction::CreateSP(SharedThis(this), &SChooserTableWidget::SelectRootProperties))
535 Вызывает CommandList->MapAction( Commands.AutoPopulateAll, FExecuteAction::CreateSP(SharedThis(this), &SChooserTableWidget::AutoPopulateAll))
539 Вызывает CommandList->MapAction( Commands.RemoveDisabledData, FExecuteAction::CreateSP(SharedThis(this), &SChooserTableWidget::RemoveDisabledData))
543 Вызывает CommandList->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(SharedThis(this), &SChooserTableWidget::DeleteSelection), FCanExecuteAction::CreateSP(SharedThis(this), &SChooserTableWidget::HasSelection) )
549 Вызывает CommandList->MapAction( FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(SharedThis(this), &SChooserTableWidget::DuplicateSelection), FCanExecuteAction::CreateSP(SharedThis(this), &SChooserTableWidget::HasSelection) )
555 Вызывает CommandList->MapAction( Commands.AutoPopulateSelection, FExecuteAction::CreateSP(SharedThis(this), &SChooserTableWidget::AutoPopulateSelection), FCanExecuteAction::CreateSP(SharedThis(this), &SChooserTableWidget::CanAutoPopulateSelection), FGetActionCheckState(),FIsActionButtonVisible::CreateSP(SharedThis(this), &SChooserTableWidget::HasSelection) )
562 Вызывает CommandList->MapAction( Commands.Disable, FExecuteAction::CreateSP(SharedThis(this), &SChooserTableWidget::ToggleDisableSelection), FCanExecuteAction::CreateSP(SharedThis(this), &SChooserTableWidget::HasSelection), FIsActionChecked::CreateSP(SharedThis(this), &SChooserTableWidget::IsSelectionDisabled), FIsActionButtonVisible::CreateSP(SharedThis(this), &SChooserTableWidget::HasSelection) )
570 Вызывает CommandList->MapAction( FGenericCommands::Get().Copy, FExecuteAction::CreateSP(SharedThis(this), &SChooserTableWidget::CopySelection), FCanExecuteAction::CreateSP(SharedThis(this), &SChooserTableWidget::HasSelection))
575 Вызывает CommandList->MapAction( FGenericCommands::Get().Cut, FExecuteAction::CreateSP(SharedThis(this), &SChooserTableWidget::CutSelection), FCanExecuteAction::CreateSP(SharedThis(this), &SChooserTableWidget::HasSelection))
580 Вызывает CommandList->MapAction( FGenericCommands::Get().Paste, FExecuteAction::CreateSP(SharedThis(this), &SChooserTableWidget::Paste), FCanExecuteAction::CreateSP(SharedThis(this), &SChooserTableWidget::CanPaste))
585 Вызывает CommandList->MapAction( Commands.MoveUp, FExecuteAction::CreateSP(SharedThis(this), &SChooserTableWidget::MoveRowsUp), FCanExecuteAction::CreateSP(SharedThis(this), &SChooserTableWidget::CanMoveRowsUp), FIsActionChecked(), FIsActionButtonVisible::CreateSP(SharedThis(this), &SChooserTableWidget::HasRowsSelected) )
593 Вызывает CommandList->MapAction( Commands.MoveDown, FExecuteAction::CreateSP(SharedThis(this), &SChooserTableWidget::MoveRowsDown), FCanExecuteAction::CreateSP(SharedThis(this), &SChooserTableWidget::CanMoveRowsDown), FIsActionChecked(), FIsActionButtonVisible::CreateSP(SharedThis(this), &SChooserTableWidget::HasRowsSelected) )
601 Вызывает CommandList->MapAction( Commands.MoveLeft, FExecuteAction::CreateSP(SharedThis(this), &SChooserTableWidget::MoveColumnLeft), FCanExecuteAction::CreateSP(SharedThis(this), &SChooserTableWidget::CanMoveColumnLeft), FIsActionChecked(), FIsActionButtonVisible::CreateSP(SharedThis(this), &SChooserTableWidget::HasColumnSelected) )
609 Вызывает CommandList->MapAction( Commands.MoveRight, FExecuteAction::CreateSP(SharedThis(this), &SChooserTableWidget::MoveColumnRight), FCanExecuteAction::CreateSP(SharedThis(this), &SChooserTableWidget::CanMoveColumnRight), FIsActionChecked(), FIsActionButtonVisible::CreateSP(SharedThis(this), &SChooserTableWidget::HasColumnSelected) )
```

<a id="sym-124862"></a>

## UE::ChooserEditor::SChooserTableWidget::SLATE_BEGIN_ARGS

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 18 · function

```
UE::ChooserEditor::SChooserTableWidget::SLATE_BEGIN_ARGS(SChooserTableWidget)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-124863"></a>

## UE::ChooserEditor::SChooserTableWidget::SLATE_ARGUMENT

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 20 · prototype

```
UE::ChooserEditor::SChooserTableWidget::SLATE_ARGUMENT(TSharedPtr<FUICommandList>,Commands)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-124864"></a>

## UE::ChooserEditor::SChooserTableWidget::SelectRows

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 27 · prototype

```
void UE::ChooserEditor::SChooserTableWidget::SelectRows(const TConstArrayView<int32> Rows)
```

[Разбор связанной реализации](symbols-0125.md#sym-124829)

<a id="sym-124865"></a>

## UE::ChooserEditor::SChooserTableWidget::SelectRow

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 28 · prototype

```
void UE::ChooserEditor::SChooserTableWidget::SelectRow(int32 RowIndex,bool bClear=true)
```

[Разбор связанной реализации](symbols-0125.md#sym-124827)

<a id="sym-124866"></a>

## UE::ChooserEditor::SChooserTableWidget::UpdateTableColumns

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 30 · prototype

```
void UE::ChooserEditor::SChooserTableWidget::UpdateTableColumns()
```

[Разбор связанной реализации](symbols-0125.md#sym-124819)

<a id="sym-124867"></a>

## UE::ChooserEditor::SChooserTableWidget::UpdateTableRows

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 31 · prototype

```
void UE::ChooserEditor::SChooserTableWidget::UpdateTableRows()
```

[Разбор связанной реализации](symbols-0125.md#sym-124824)

<a id="sym-124868"></a>

## UE::ChooserEditor::SChooserTableWidget::ClearSelection

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 33 · prototype

```
void UE::ChooserEditor::SChooserTableWidget::ClearSelection()
```

[Разбор связанной реализации](symbols-0125.md#sym-124816)

<a id="sym-124869"></a>

## UE::ChooserEditor::SChooserTableWidget::GetSelectedItems

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 34 · prototype

```
void UE::ChooserEditor::SChooserTableWidget::GetSelectedItems(TArray<TSharedPtr<FChooserTableRow>> & SelectedItems)
```

[Разбор связанной реализации](symbols-0125.md#sym-124817)

<a id="sym-124870"></a>

## UE::ChooserEditor::SChooserTableWidget::GetSelectedColumn

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 36 · prototype

```
int UE::ChooserEditor::SChooserTableWidget::GetSelectedColumn() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124818)

<a id="sym-124871"></a>

## UE::ChooserEditor::SChooserTableWidget::TableHasFocus

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 38 · prototype

```
bool UE::ChooserEditor::SChooserTableWidget::TableHasFocus() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124815)

<a id="sym-124872"></a>

## UE::ChooserEditor::SChooserTableWidget::HasSelection

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 42 · prototype

```
bool UE::ChooserEditor::SChooserTableWidget::HasSelection() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124837)

<a id="sym-124873"></a>

## UE::ChooserEditor::SChooserTableWidget::HasRowsSelected

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 43 · prototype

```
bool UE::ChooserEditor::SChooserTableWidget::HasRowsSelected() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124838)

<a id="sym-124874"></a>

## UE::ChooserEditor::SChooserTableWidget::HasColumnSelected

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 44 · prototype

```
bool UE::ChooserEditor::SChooserTableWidget::HasColumnSelected() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124839)

<a id="sym-124875"></a>

## UE::ChooserEditor::SChooserTableWidget::SelectRootProperties

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 46 · prototype

```
void UE::ChooserEditor::SChooserTableWidget::SelectRootProperties()
```

[Разбор связанной реализации](symbols-0125.md#sym-124840)

<a id="sym-124876"></a>

## UE::ChooserEditor::SChooserTableWidget::CanAutoPopulateSelection

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 48 · prototype

```
bool UE::ChooserEditor::SChooserTableWidget::CanAutoPopulateSelection() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124841)

<a id="sym-124877"></a>

## UE::ChooserEditor::SChooserTableWidget::AutoPopulateSelection

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 49 · prototype

```
void UE::ChooserEditor::SChooserTableWidget::AutoPopulateSelection()
```

[Разбор связанной реализации](symbols-0125.md#sym-124842)

<a id="sym-124878"></a>

## UE::ChooserEditor::SChooserTableWidget::AutoPopulateAll

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 50 · prototype

```
void UE::ChooserEditor::SChooserTableWidget::AutoPopulateAll()
```

[Разбор связанной реализации](symbols-0125.md#sym-124843)

<a id="sym-124879"></a>

## UE::ChooserEditor::SChooserTableWidget::RemoveDisabledData

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 52 · prototype

```
void UE::ChooserEditor::SChooserTableWidget::RemoveDisabledData()
```

[Разбор связанной реализации](symbols-0125.md#sym-124844)

<a id="sym-124880"></a>

## UE::ChooserEditor::SChooserTableWidget::DeleteSelection

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 53 · prototype

```
void UE::ChooserEditor::SChooserTableWidget::DeleteSelection()
```

[Разбор связанной реализации](symbols-0125.md#sym-124845)

<a id="sym-124881"></a>

## UE::ChooserEditor::SChooserTableWidget::DuplicateSelection

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 54 · prototype

```
void UE::ChooserEditor::SChooserTableWidget::DuplicateSelection()
```

[Разбор связанной реализации](symbols-0125.md#sym-124846)

<a id="sym-124882"></a>

## UE::ChooserEditor::SChooserTableWidget::IsSelectionDisabled

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 56 · prototype

```
bool UE::ChooserEditor::SChooserTableWidget::IsSelectionDisabled() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124847)

<a id="sym-124883"></a>

## UE::ChooserEditor::SChooserTableWidget::ToggleDisableSelection

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 57 · prototype

```
void UE::ChooserEditor::SChooserTableWidget::ToggleDisableSelection()
```

[Разбор связанной реализации](symbols-0125.md#sym-124848)

<a id="sym-124884"></a>

## UE::ChooserEditor::SChooserTableWidget::CopySelection

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 59 · prototype

```
void UE::ChooserEditor::SChooserTableWidget::CopySelection()
```

[Разбор связанной реализации](symbols-0125.md#sym-124849)

<a id="sym-124885"></a>

## UE::ChooserEditor::SChooserTableWidget::CutSelection

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 60 · prototype

```
void UE::ChooserEditor::SChooserTableWidget::CutSelection()
```

[Разбор связанной реализации](symbols-0125.md#sym-124850)

<a id="sym-124886"></a>

## UE::ChooserEditor::SChooserTableWidget::CanPaste

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 61 · prototype

```
bool UE::ChooserEditor::SChooserTableWidget::CanPaste() const
```

[Разбор связанной реализации](symbols-0125.md#sym-124851)

<a id="sym-124887"></a>

## UE::ChooserEditor::SChooserTableWidget::Paste

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 62 · prototype

```
void UE::ChooserEditor::SChooserTableWidget::Paste()
```

[Разбор связанной реализации](symbols-0125.md#sym-124852)

<a id="sym-124888"></a>

## UE::ChooserEditor::SChooserTableWidget::CanMoveRowsUp

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 64 · prototype

```
bool UE::ChooserEditor::SChooserTableWidget::CanMoveRowsUp()
```

[Разбор связанной реализации](symbols-0125.md#sym-124853)

<a id="sym-124889"></a>

## UE::ChooserEditor::SChooserTableWidget::MoveRowsUp

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 65 · prototype

```
void UE::ChooserEditor::SChooserTableWidget::MoveRowsUp()
```

[Разбор связанной реализации](symbols-0125.md#sym-124854)

<a id="sym-124890"></a>

## UE::ChooserEditor::SChooserTableWidget::CanMoveRowsDown

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 66 · prototype

```
bool UE::ChooserEditor::SChooserTableWidget::CanMoveRowsDown()
```

[Разбор связанной реализации](symbols-0125.md#sym-124855)

<a id="sym-124891"></a>

## UE::ChooserEditor::SChooserTableWidget::MoveRowsDown

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 67 · prototype

```
void UE::ChooserEditor::SChooserTableWidget::MoveRowsDown()
```

[Разбор связанной реализации](symbols-0125.md#sym-124856)

<a id="sym-124892"></a>

## UE::ChooserEditor::SChooserTableWidget::CanMoveColumnLeft

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 68 · prototype

```
bool UE::ChooserEditor::SChooserTableWidget::CanMoveColumnLeft()
```

[Разбор связанной реализации](symbols-0125.md#sym-124857)

<a id="sym-124893"></a>

## UE::ChooserEditor::SChooserTableWidget::MoveColumnLeft

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 69 · prototype

```
void UE::ChooserEditor::SChooserTableWidget::MoveColumnLeft()
```

[Разбор связанной реализации](symbols-0125.md#sym-124858)

<a id="sym-124894"></a>

## UE::ChooserEditor::SChooserTableWidget::CanMoveColumnRight

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 70 · prototype

```
bool UE::ChooserEditor::SChooserTableWidget::CanMoveColumnRight()
```

[Разбор связанной реализации](symbols-0125.md#sym-124859)

<a id="sym-124895"></a>

## UE::ChooserEditor::SChooserTableWidget::MoveColumnRight

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 71 · prototype

```
void UE::ChooserEditor::SChooserTableWidget::MoveColumnRight()
```

[Разбор связанной реализации](symbols-0125.md#sym-124860)

<a id="sym-124896"></a>

## UE::ChooserEditor::SChooserTableWidget::GetViewModel

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 74 · function

```
TSharedPtr<IChooserTableViewModel> UE::ChooserEditor::SChooserTableWidget::GetViewModel()
```

AST · строки 74–74

```
74 Возвращает StaticCastSharedPtr<IChooserTableViewModel>(ChooserViewModel)
```

<a id="sym-124897"></a>

## UE::ChooserEditor::SChooserTableWidget::BindCommands

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 77 · prototype

```
void UE::ChooserEditor::SChooserTableWidget::BindCommands(TSharedPtr<FUICommandList> CommandList)
```

[Разбор связанной реализации](symbols-0125.md#sym-124861)

<a id="sym-124898"></a>

## UE::ChooserEditor::SChooserTableWidget::GenerateRowContextMenu

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 83 · prototype

```
TSharedPtr<SWidget> UE::ChooserEditor::SChooserTableWidget::GenerateRowContextMenu()
```

[Разбор связанной реализации](symbols-0125.md#sym-124825)

<a id="sym-124899"></a>

## UE::ChooserEditor::SChooserTableWidget::GenerateTableRow

Plugins/Chooser/Source/ChooserEditor/Private/SChooserTableWidget.h, строка 84 · prototype

```
TSharedRef<ITableRow> UE::ChooserEditor::SChooserTableWidget::GenerateTableRow(TSharedPtr<FChooserTableRow> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0125.md#sym-124826)

<a id="sym-124900"></a>

## UE::ChooserEditor::SNestedChooserTree::TreeViewGenerateRow

Plugins/Chooser/Source/ChooserEditor/Private/SNestedChooserTree.cpp, строка 17 · function

```
TSharedRef<ITableRow> UE::ChooserEditor::SNestedChooserTree::TreeViewGenerateRow(TSharedPtr<FNestedChooserTreeEntry> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 17–24

```
19 Возвращает SNew(STableRow<TSharedPtr<FNestedChooserTreeEntry>>, OwnerTable) .Content() [ SNew(STextBlock).Text(FText::FromString(InItem->Object->GetName())) ]
```

<a id="sym-124901"></a>

## UE::ChooserEditor::SNestedChooserTree::TreeViewGetChildren

Plugins/Chooser/Source/ChooserEditor/Private/SNestedChooserTree.cpp, строка 26 · function

```
void UE::ChooserEditor::SNestedChooserTree::TreeViewGetChildren(TSharedPtr<FNestedChooserTreeEntry> InItem,TArray<TSharedPtr<FNestedChooserTreeEntry>> & OutChildren)
```

AST · строки 26–35

```
28 Перебор — for(TSharedPtr<FNestedChooserTreeEntry>& Entry : AllChoosers)
30   Если (Entry->Object->GetOuter() == InItem->Object)
32     Вызывает OutChildren.Add(Entry)
```

<a id="sym-124902"></a>

## UE::ChooserEditor::SNestedChooserTree::TreeViewDoubleClicked

Plugins/Chooser/Source/ChooserEditor/Private/SNestedChooserTree.cpp, строка 37 · function

```
void UE::ChooserEditor::SNestedChooserTree::TreeViewDoubleClicked(TSharedPtr<FNestedChooserTreeEntry> SelectedObject)
```

AST · строки 37–50

```
39 Если (UChooserTable* Chooser = Cast<UChooserTable>(SelectedObject->Object))
41   Вызывает ChooserEditor->SetChooserTableToEdit(Chooser)
43 Иначе
45   Если (UAssetEditorSubsystem* AssetEditorSS = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
47     Вызывает AssetEditorSS->OpenEditorForAsset(SelectedObject->Object)
```

<a id="sym-124903"></a>

## UE::ChooserEditor::SNestedChooserTree::DeleteNestedObject

Plugins/Chooser/Source/ChooserEditor/Private/SNestedChooserTree.cpp, строка 52 · function

```
void UE::ChooserEditor::SNestedChooserTree::DeleteNestedObject()
```

AST · строки 52–71

```
54 Объявляет — TArray<TSharedPtr<FNestedChooserTreeEntry>>SelectedItems = TreeView->GetSelectedItems();
55 Если (SelectedItems.Num() == 1)
57   Если (UChooserTable* ChooserToDelete = Cast<UChooserTable>(SelectedItems[0]->Object))
59     Если (ChooserToDelete != RootChooser)
61       Объявляет — FScopedTransaction Transaction(LOCTEXT("Delete Nested Chooser", "Delete Nested Chooser"));
62       Вызывает RootChooser->DeleteNestedChooser(ChooserToDelete)
65   Иначе
65     Если (UObject* ObjectToDelete = SelectedItems[0]->Object)
67       Объявляет — FScopedTransaction Transaction(LOCTEXT("Delete Nested Object", "Delete Nested Object"));
68       Вызывает RootChooser->DeleteNestedObject(ObjectToDelete)
```

<a id="sym-124904"></a>

## UE::ChooserEditor::SNestedChooserTree::RenameNestedObject

Plugins/Chooser/Source/ChooserEditor/Private/SNestedChooserTree.cpp, строка 73 · function

```
void UE::ChooserEditor::SNestedChooserTree::RenameNestedObject()
```

AST · строки 73–120

```
75 Объявляет — TArray<TSharedPtr<FNestedChooserTreeEntry>>SelectedItems = TreeView->GetSelectedItems();
76 Если (SelectedItems.Num() == 1 && SelectedItems[0])
78   Объявляет — UObject* ObjectToRename = SelectedItems[0]->Object;
80   Если (ObjectToRename != RootChooser)
82     Объявляет — TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .DefaultText(FText::FromString(ObjectToRename->GetName())) .Label(LOCTEXT("RenameNestedObjectLabel", "Rename")) .OnTextCommitted_Lambda([ObjectToRename, this](FText InText, ETextCommit::Type InCommitType) { if (InCommitType == ETextCommit::OnEnter) { FSlateApplication::Get().DismissAllMenus(); FString NewName = InText.ToString(); for(UObject* NestedObject : RootChooser->NestedObjects) { if (NestedObject->GetName() == NewName) { return; } } const FScopedTransaction Transaction(LOCTEXT("Rename Nested Object", "Rename Nested Object")); ObjectToRename->Modify(true); ObjectToRename->Rename(*NewName); RefreshAll(); } });
110     Объявляет — FSlateApplication& SlateApp = FSlateApplication::Get();
111     Вызывает SlateApp.PushMenu( SlateApp.GetInteractiveTopLevelWindows()[0], FWidgetPath(), TextEntry, SlateApp.GetCursorPos(), FPopupTransitionEffect::TypeInPopup )
```

<a id="sym-124905"></a>

## UE::ChooserEditor::SNestedChooserTree::RenameNestedObject::__anonf8a168d50102

Plugins/Chooser/Source/ChooserEditor/Private/SNestedChooserTree.cpp, строка 87 · function

```
UE::ChooserEditor::SNestedChooserTree::RenameNestedObject::__anonf8a168d50102(FText InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 87–108

```
86 Захват лямбды — [ObjectToRename, this]
88 Если (InCommitType == ETextCommit::OnEnter)
90   Вызывает FSlateApplication::Get().DismissAllMenus()
92   Объявляет — FString NewName = InText.ToString();
94   Перебор — for(UObject* NestedObject : RootChooser->NestedObjects)
96     Если (NestedObject->GetName() == NewName)
98       Завершает вызов без значения
102   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Rename Nested Object", "Rename Nested Object"));
104   Вызывает ObjectToRename->Modify(true)
105   Вызывает ObjectToRename->Rename(*NewName)
106   Вызывает RefreshAll()
```

<a id="sym-124906"></a>

## UE::ChooserEditor::SNestedChooserTree::Construct

Plugins/Chooser/Source/ChooserEditor/Private/SNestedChooserTree.cpp, строка 122 · function

```
void UE::ChooserEditor::SNestedChooserTree::Construct(const FArguments & InArgs)
```

AST · строки 122–160

```
124 Записывает в ChooserEditor значение InArgs._ChooserEditor
125 Записывает в RootChooser значение ChooserEditor->GetRootChooser()
126 Вызывает RootChooser->NestedObjectsChanged.AddRaw(this, &SNestedChooserTree::RefreshAll)
127 Вызывает TreeEntries.Add(MakeShared<FNestedChooserTreeEntry>(FNestedChooserTreeEntry({RootChooser})))
129 Записывает в TreeView значение SNew(STreeView<TSharedPtr<FNestedChooserTreeEntry>>) .OnExpansionChanged_Lambda([](TSharedPtr<FNestedChooserTreeEntry> Entry, bool bExpanded){ Entry->bExpanded = bExpanded; }) .OnKeyDownHandler_Lambda([this](const FGeometry&, const FKeyEvent& Event) { if (Event.GetKey() == EKeys::Delete) { DeleteNestedObject(); return FReply::Handled(); } else if (Event.GetKey() == EKeys::F2) { RenameNestedObject(); return FReply::Handled(); } return FReply::Unhandled(); }) .OnContextMenuOpening(this, &SNestedChooserTree::TreeViewContextMenuOpening) .TreeItemsSource(&TreeEntries) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SNestedChooserTree::TreeViewGenerateRow) .OnGetChildren(this, &SNestedChooserTree::TreeViewGetChildren) .OnMouseButtonDoubleClick(this, &SNestedChooserTree::TreeViewDoubleClicked)
153 Вызывает RefreshAll()
155 Операция — ChildSlot [ TreeView.ToSharedRef() ]
```

<a id="sym-124907"></a>

## UE::ChooserEditor::SNestedChooserTree::Construct::__anonf8a168d50202

Plugins/Chooser/Source/ChooserEditor/Private/SNestedChooserTree.cpp, строка 130 · function

```
UE::ChooserEditor::SNestedChooserTree::Construct::__anonf8a168d50202(TSharedPtr<FNestedChooserTreeEntry> Entry, bool bExpanded)
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — []
130 Записывает в Entry->bExpanded значение bExpanded
```

<a id="sym-124908"></a>

## UE::ChooserEditor::SNestedChooserTree::Construct::__anonf8a168d50302

Plugins/Chooser/Source/ChooserEditor/Private/SNestedChooserTree.cpp, строка 132 · function

```
UE::ChooserEditor::SNestedChooserTree::Construct::__anonf8a168d50302(const FGeometry&, const FKeyEvent& Event)
```

Лямбда AST · строки 132–144

```
131 Захват лямбды — [this]
133 Если (Event.GetKey() == EKeys::Delete)
135   Вызывает DeleteNestedObject()
136   Возвращает FReply::Handled()
138 Иначе
138   Если (Event.GetKey() == EKeys::F2)
140     Вызывает RenameNestedObject()
141     Возвращает FReply::Handled()
143 Возвращает FReply::Unhandled()
```

<a id="sym-124909"></a>

## UE::ChooserEditor::SNestedChooserTree::~SNestedChooserTree

Plugins/Chooser/Source/ChooserEditor/Private/SNestedChooserTree.cpp, строка 162 · function

```
UE::ChooserEditor::SNestedChooserTree::~SNestedChooserTree()
```

AST · строки 162–168

```
164 Если (RootChooser)
166   Вызывает RootChooser->NestedObjectsChanged.RemoveAll(this)
```

<a id="sym-124910"></a>

## UE::ChooserEditor::MakeEntry

Plugins/Chooser/Source/ChooserEditor/Private/SNestedChooserTree.cpp, строка 170 · function

```
TSharedPtr<FNestedChooserTreeEntry> UE::ChooserEditor::MakeEntry(TArray<TSharedPtr<FNestedChooserTreeEntry>> & OldValues,UObject * Object)
```

AST · строки 170–181

```
172 Перебор — for(TSharedPtr<FNestedChooserTreeEntry>& Entry : OldValues)
174   Если (Entry->Object == Object)
176     Возвращает Entry
180 Возвращает MakeShared<FNestedChooserTreeEntry>(FNestedChooserTreeEntry({Object, true}))
```

<a id="sym-124911"></a>

## UE::ChooserEditor::SNestedChooserTree::RefreshAll

Plugins/Chooser/Source/ChooserEditor/Private/SNestedChooserTree.cpp, строка 183 · function

```
void UE::ChooserEditor::SNestedChooserTree::RefreshAll()
```

AST · строки 183–203

```
185 Объявляет — TArray<TSharedPtr<FNestedChooserTreeEntry>> OldValues = AllChoosers;
186 Вызывает AllChoosers.SetNum(0)
187 Записывает в RootChooser значение ChooserEditor->GetRootChooser()
188 Вызывает AllChoosers.Add(MakeEntry(OldValues, RootChooser))
189 Перебор — for(UObject* Object : RootChooser->NestedObjects)
191   Вызывает AllChoosers.Add(MakeEntry(OldValues, Object))
194 Если (TreeView.IsValid())
196   Вызывает TreeView->RebuildList()
198   Перебор — for(TSharedPtr<FNestedChooserTreeEntry>& Entry : AllChoosers)
200     Вызывает TreeView->SetItemExpansion(Entry, Entry->bExpanded)
```

<a id="sym-124912"></a>

## UE::ChooserEditor::SNestedChooserTree::TreeViewContextMenuOpening

Plugins/Chooser/Source/ChooserEditor/Private/SNestedChooserTree.cpp, строка 205 · function

```
TSharedPtr<SWidget> UE::ChooserEditor::SNestedChooserTree::TreeViewContextMenuOpening()
```

AST · строки 205–220

```
207 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
208 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("Delete", "Delete"), LOCTEXT("Delete Tooltip", "Delete Nested Object"), FSlateIcon(), FUIAction ( FExecuteAction::CreateRaw(this, &SNestedChooserTree::DeleteNestedObject) ) )
213 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("Rename", "Rename"), LOCTEXT("Rename Tooltip", "Rename Nested Object"), FSlateIcon(), FUIAction ( FExecuteAction::CreateRaw(this, &SNestedChooserTree::RenameNestedObject) ) )
219 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-124913"></a>

## UE::ChooserEditor::SNestedChooserTree::SLATE_BEGIN_ARGS

Plugins/Chooser/Source/ChooserEditor/Private/SNestedChooserTree.h, строка 23 · function

```
UE::ChooserEditor::SNestedChooserTree::SLATE_BEGIN_ARGS(SNestedChooserTree)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-124914"></a>

## UE::ChooserEditor::SNestedChooserTree::SLATE_ARGUMENT

Plugins/Chooser/Source/ChooserEditor/Private/SNestedChooserTree.h, строка 25 · prototype

```
UE::ChooserEditor::SNestedChooserTree::SLATE_ARGUMENT(FChooserTableEditor *,ChooserEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-124915"></a>

## UE::ChooserEditor::SNestedChooserTree::RefreshAll

Plugins/Chooser/Source/ChooserEditor/Private/SNestedChooserTree.h, строка 31 · prototype

```
void UE::ChooserEditor::SNestedChooserTree::RefreshAll()
```

[Разбор связанной реализации](symbols-0125.md#sym-124911)

<a id="sym-124916"></a>

## UE::ChooserEditor::SNestedChooserTree::TreeViewContextMenuOpening

Plugins/Chooser/Source/ChooserEditor/Private/SNestedChooserTree.h, строка 33 · prototype

```
TSharedPtr<SWidget> UE::ChooserEditor::SNestedChooserTree::TreeViewContextMenuOpening()
```

[Разбор связанной реализации](symbols-0125.md#sym-124912)

<a id="sym-124917"></a>

## UE::ChooserEditor::SNestedChooserTree::TreeViewGenerateRow

Plugins/Chooser/Source/ChooserEditor/Private/SNestedChooserTree.h, строка 34 · prototype

```
TSharedRef<ITableRow> UE::ChooserEditor::SNestedChooserTree::TreeViewGenerateRow(TSharedPtr<FNestedChooserTreeEntry> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0125.md#sym-124900)

<a id="sym-124918"></a>

## UE::ChooserEditor::SNestedChooserTree::TreeViewGetChildren

Plugins/Chooser/Source/ChooserEditor/Private/SNestedChooserTree.h, строка 35 · prototype

```
void UE::ChooserEditor::SNestedChooserTree::TreeViewGetChildren(TSharedPtr<FNestedChooserTreeEntry> InItem,TArray<TSharedPtr<FNestedChooserTreeEntry>> & OutChildren)
```

[Разбор связанной реализации](symbols-0125.md#sym-124901)

<a id="sym-124919"></a>

## UE::ChooserEditor::SNestedChooserTree::TreeViewDoubleClicked

Plugins/Chooser/Source/ChooserEditor/Private/SNestedChooserTree.h, строка 36 · prototype

```
void UE::ChooserEditor::SNestedChooserTree::TreeViewDoubleClicked(TSharedPtr<FNestedChooserTreeEntry> SelectedObject)
```

[Разбор связанной реализации](symbols-0125.md#sym-124902)

<a id="sym-124920"></a>

## UE::ChooserEditor::SNestedChooserTree::DeleteNestedObject

Plugins/Chooser/Source/ChooserEditor/Private/SNestedChooserTree.h, строка 37 · prototype

```
void UE::ChooserEditor::SNestedChooserTree::DeleteNestedObject()
```

[Разбор связанной реализации](symbols-0125.md#sym-124903)

<a id="sym-124921"></a>

## UE::ChooserEditor::SNestedChooserTree::RenameNestedObject

Plugins/Chooser/Source/ChooserEditor/Private/SNestedChooserTree.h, строка 38 · prototype

```
void UE::ChooserEditor::SNestedChooserTree::RenameNestedObject()
```

[Разбор связанной реализации](symbols-0125.md#sym-124904)

<a id="sym-124922"></a>

## UE::ChooserEditor::CreatePropertyAccessMenus

Plugins/Chooser/Source/ChooserEditor/Private/SPropertyAccessChainWidget.cpp, строка 20 · function

```
void UE::ChooserEditor::CreatePropertyAccessMenus(const FString & TypeFilter,FOnAddBinding OnAddBinding,const IHasContextClass * ContextClassOwner,FInstancedStruct * Parameter,FMenuBuilder & MenuBuilder)
```

AST · строки 20–207

```
22 Объявляет — FString AlternateTypeFilter;
23 Если (TypeFilter.Len() > 0)
25   Если (TypeFilter[TypeFilter.Len() - 1] == '*')
27     Объявляет — FString Trimmed = TypeFilter.TrimChar('*');
28     Записывает в AlternateTypeFilter значение "TObjectPtr<" + Trimmed + ">"
32 Объявляет — FPropertyBindingWidgetArgs Args;
33 Записывает в Args.bAllowPropertyBindings значение true
34 Записывает в Args.OnAddBinding значение OnAddBinding
36 Объявляет — TConstArrayView<FInstancedStruct> ContextData;
37 Если (ContextClassOwner)
39   Записывает в ContextData значение ContextClassOwner->GetContextData()
42 Записывает в Args.bAllowUObjectFunctions значение true
43 Записывает в Args.bAllowOnlyThreadSafeFunctions значение true
45 Объявляет — auto CanBindProperty = [TypeFilter, AlternateTypeFilter](FProperty* Property, TConstArrayView<FBindingChainElement> InBindingChain) { if (TypeFilter == "" || Property == nullptr) { return true; } if (TypeFilter == "struct") { // special case for struct of any type return CastField<FStructProperty>(Property) != nullptr; } if (TypeFilter == "object") { // special case for objects references of any type return CastField<FObjectPropertyBase>(Property) != nullptr; } if (TypeFilter == "double") { // special case for doubles to bind to either floats or doubles return Property->GetCPPType() == "float" || Property->GetCPPType() == "double" || Property->GetCPPType() == "int32"; } else if (TypeFilter == "enum") { // special case for enums, to find properties of type EnumProperty or ByteProperty which have an Enum if (const FEnumProperty* EnumProperty = CastField<const FEnumProperty>(Property)) { return true; } else if (const FByteProperty* ByteProperty = CastField<const FByteProperty>(Property)) { return ByteProperty->Enum != nullptr; } return false; } else if (TypeFilter == "bool") { // special case for bools, because CPPType == "bool" doesn't catch: uint8 bBool : 1 if (const FBoolProperty* BoolProperty = CastField<const FBoolProperty>(Property)) { return true; } return false; } const FString CPPType = Property->GetCPPType(); return CPPType == TypeFilter || CPPType == AlternateTypeFilter; };
97 Записывает в Args.OnCanBindToContextStructWithIndex значение FOnCanBindToContextStructWithIndex::CreateLambda([TypeFilter](UStruct* StructType, int32 StructIndex) { if (StructType) { if (TypeFilter == "struct" && !StructType->IsChildOf(UObject::StaticClass())) { // struct bindings can bind any type of struct return true; } else { const FString CPPName = StructType->GetPrefixCPP() + StructType->GetName(); return CPPName == TypeFilter; } } return false; })
115 Записывает в Args.OnCanBindPropertyWithBindingChain значение FOnCanBindPropertyWithBindingChain::CreateLambda(CanBindProperty)
117 Записывает в Args.OnCanBindFunction значение FOnCanBindFunction::CreateLambda([CanBindProperty](UFunction* Function) { if (Function->NumParms !=1) { // only allow binding object member functions which have no parameters return false; } if (FProperty* ReturnProperty = Function->GetReturnProperty()) { return CanBindProperty(ReturnProperty, {}); } return false; })
133 Записывает в Args.OnCanBindToClass значение FOnCanBindToClass::CreateLambda([](UClass* InClass) { return true; })
138 Записывает в Args.OnCanBindToSubObjectClass значение FOnCanBindToSubObjectClass::CreateLambda([](UClass* InClass) { // CanBindToSubObjectClass does the opposite of what it's name says.  True means don't allow bindings // don't allow binding to any object propertoes (forcing use of thread safe functions to access objects) return true; })
145 Записывает в Args.OnCanAcceptPropertyOrChildrenWithBindingChain значение FOnCanAcceptPropertyOrChildrenWithBindingChain::CreateLambda([](FProperty* InProperty, TConstArrayView<FBindingChainElement> BindingChain) { // Make only blueprint visible properties visible for binding. return InProperty->HasAnyPropertyFlags(CPF_BlueprintVisible); })
152 Цикл — for(int ContextIndex = 0; ContextIndex < ContextData.Num(); ContextIndex++)
154   Объявляет — const FInstancedStruct &ContextStruct = ContextData[ContextIndex];
156   Объявляет — bool bAllowBindRoot = false;
158   Объявляет — UStruct* Struct = nullptr;
159   Если (const FContextObjectTypeClass* ClassType = ContextStruct.GetPtr<FContextObjectTypeClass>())
161     Записывает в Struct значение ClassType->Class
163   Иначе
163     Если (const FContextObjectTypeStruct* StructType = ContextStruct.GetPtr<FContextObjectTypeStruct>())
165       Записывает в Struct значение StructType->Struct
166       Если (Struct)
168         Записывает в bAllowBindRoot значение TypeFilter == "struct" || (Struct->GetPrefixCPP() + Struct->GetName()) == TypeFilter
171     Иначе
173       Переходит к следующей итерации — continue;
176   Если (Struct)
179     Вызывает MenuBuilder.AddSubMenu( SNew(STextBlock).Text(FText::FromString(Struct->GetName())), FNewMenuDelegate::CreateLambda([Struct, bAllowBindRoot, ContextIndex, Args](FMenuBuilder& MenuBuilder) { // Make first chain element representing the index in the context array. TArray<TSharedPtr<FBindingChainElement>> BindingChain; BindingChain.Emplace(MakeShared<FBindingChainElement>(nullptr, ContextIndex)); if(bAllowBindRoot) { // Add menu entry for binding a struct (eg struct output column) directly to a context entry MenuBuilder.AddMenuEntry(FText::FromString(Struct->GetName()), LOCTEXT("Bind directly to this context struct", "Bind directly to this context struct"), FSlateIcon(), FExecuteAction::CreateLambda([Args, ContextIndex] { TArray<FBindingChainElement> BindingChain; BindingChain.Add({nullptr, ContextIndex}); Args.OnAddBinding.Execute(NAME_None, BindingChain); })); } const IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor"); PropertyAccessEditor.FillPropertyMenu(MenuBuilder, Args, NAME_None, Struct, BindingChain); }))
```

<a id="sym-124923"></a>

## UE::ChooserEditor::CreatePropertyAccessMenus::__anon03cfe4ed0102

Plugins/Chooser/Source/ChooserEditor/Private/SPropertyAccessChainWidget.cpp, строка 46 · function

```
UE::ChooserEditor::CreatePropertyAccessMenus::__anon03cfe4ed0102(FProperty* Property, TConstArrayView<FBindingChainElement> InBindingChain)
```

Лямбда AST · строки 46–94

```
45 Захват лямбды — [TypeFilter, AlternateTypeFilter]
47 Если (TypeFilter == "" || Property == nullptr)
49   Возвращает true
51 Если (TypeFilter == "struct")
54   Возвращает CastField<FStructProperty>(Property) != nullptr
56 Если (TypeFilter == "object")
59   Возвращает CastField<FObjectPropertyBase>(Property) != nullptr
61 Если (TypeFilter == "double")
64   Возвращает Property->GetCPPType() == "float" || Property->GetCPPType() == "double" || Property->GetCPPType() == "int32"
66 Иначе
66   Если (TypeFilter == "enum")
70     Если (const FEnumProperty* EnumProperty = CastField<const FEnumProperty>(Property))
72       Возвращает true
74     Иначе
74       Если (const FByteProperty* ByteProperty = CastField<const FByteProperty>(Property))
76         Возвращает ByteProperty->Enum != nullptr
78     Возвращает false
80   Иначе
80     Если (TypeFilter == "bool")
84       Если (const FBoolProperty* BoolProperty = CastField<const FBoolProperty>(Property))
86         Возвращает true
88       Возвращает false
91 Объявляет — const FString CPPType = Property->GetCPPType();
93 Возвращает CPPType == TypeFilter || CPPType == AlternateTypeFilter
```

<a id="sym-124924"></a>

## UE::ChooserEditor::CreatePropertyAccessMenus::__anon03cfe4ed0202

Plugins/Chooser/Source/ChooserEditor/Private/SPropertyAccessChainWidget.cpp, строка 98 · function

```
UE::ChooserEditor::CreatePropertyAccessMenus::__anon03cfe4ed0202(UStruct* StructType, int32 StructIndex)
```

Лямбда AST · строки 98–113

```
97 Захват лямбды — [TypeFilter]
99 Если (StructType)
101   Если (TypeFilter == "struct" && !StructType->IsChildOf(UObject::StaticClass()))
104     Возвращает true
106   Иначе
108     Объявляет — const FString CPPName = StructType->GetPrefixCPP() + StructType->GetName();
109     Возвращает CPPName == TypeFilter
112 Возвращает false
```

<a id="sym-124925"></a>

## UE::ChooserEditor::CreatePropertyAccessMenus::__anon03cfe4ed0302

Plugins/Chooser/Source/ChooserEditor/Private/SPropertyAccessChainWidget.cpp, строка 118 · function

```
UE::ChooserEditor::CreatePropertyAccessMenus::__anon03cfe4ed0302(UFunction* Function)
```

Лямбда AST · строки 118–131

```
117 Захват лямбды — [CanBindProperty]
119 Если (Function->NumParms !=1)
122   Возвращает false
125 Если (FProperty* ReturnProperty = Function->GetReturnProperty())
127   Возвращает CanBindProperty(ReturnProperty, {})
130 Возвращает false
```

<a id="sym-124926"></a>

## UE::ChooserEditor::CreatePropertyAccessMenus::__anon03cfe4ed0402

Plugins/Chooser/Source/ChooserEditor/Private/SPropertyAccessChainWidget.cpp, строка 134 · function

```
UE::ChooserEditor::CreatePropertyAccessMenus::__anon03cfe4ed0402(UClass* InClass)
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — []
135 Возвращает true
```

<a id="sym-124927"></a>

## UE::ChooserEditor::CreatePropertyAccessMenus::__anon03cfe4ed0502

Plugins/Chooser/Source/ChooserEditor/Private/SPropertyAccessChainWidget.cpp, строка 139 · function

```
UE::ChooserEditor::CreatePropertyAccessMenus::__anon03cfe4ed0502(UClass* InClass)
```

Лямбда AST · строки 139–143

```
138 Захват лямбды — []
142 Возвращает true
```

<a id="sym-124928"></a>

## UE::ChooserEditor::CreatePropertyAccessMenus::__anon03cfe4ed0602

Plugins/Chooser/Source/ChooserEditor/Private/SPropertyAccessChainWidget.cpp, строка 146 · function

```
UE::ChooserEditor::CreatePropertyAccessMenus::__anon03cfe4ed0602(FProperty* InProperty, TConstArrayView<FBindingChainElement> BindingChain)
```

Лямбда AST · строки 146–149

```
145 Захват лямбды — []
148 Возвращает InProperty->HasAnyPropertyFlags(CPF_BlueprintVisible)
```

<a id="sym-124929"></a>

## UE::ChooserEditor::CreatePropertyAccessMenus::__anon03cfe4ed0702

Plugins/Chooser/Source/ChooserEditor/Private/SPropertyAccessChainWidget.cpp, строка 182 · function

```
UE::ChooserEditor::CreatePropertyAccessMenus::__anon03cfe4ed0702(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 182–203

```
181 Захват лямбды — [Struct, bAllowBindRoot, ContextIndex, Args]
184 Объявляет — TArray<TSharedPtr<FBindingChainElement>> BindingChain;
185 Вызывает BindingChain.Emplace(MakeShared<FBindingChainElement>(nullptr, ContextIndex))
187 Если (bAllowBindRoot)
190   Вызывает MenuBuilder.AddMenuEntry(FText::FromString(Struct->GetName()), LOCTEXT("Bind directly to this context struct", "Bind directly to this context struct"), FSlateIcon(), FExecuteAction::CreateLambda([Args, ContextIndex] { TArray<FBindingChainElement> BindingChain; BindingChain.Add({nullptr, ContextIndex}); Args.OnAddBinding.Execute(NAME_None, BindingChain); }))
201 Объявляет — const IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
202 Вызывает PropertyAccessEditor.FillPropertyMenu(MenuBuilder, Args, NAME_None, Struct, BindingChain)
```

<a id="sym-124930"></a>

## UE::ChooserEditor::CreatePropertyAccessMenus::__anon03cfe4ed0702::__anon03cfe4ed0802

Plugins/Chooser/Source/ChooserEditor/Private/SPropertyAccessChainWidget.cpp, строка 193 · function

```
UE::ChooserEditor::CreatePropertyAccessMenus::__anon03cfe4ed0702::__anon03cfe4ed0802
```

Лямбда AST · строки 193–197

```
192 Захват лямбды — [Args, ContextIndex]
194 Объявляет — TArray<FBindingChainElement> BindingChain;
195 Вызывает BindingChain.Add({nullptr, ContextIndex})
196 Вызывает Args.OnAddBinding.Execute(NAME_None, BindingChain)
```

<a id="sym-124931"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::SetPropertyBinding

Plugins/Chooser/Source/ChooserEditor/Private/SPropertyAccessChainWidget.cpp, строка 210 · function

```
void UE::ChooserEditor::SPropertyAccessChainWidget::SetPropertyBinding(IHasContextClass * HasContext,const TArray<FBindingChainElement> & InBindingChain,FChooserPropertyBinding & OutPropertyBinding)
```

AST · строки 210–279

```
212 Если (!HasContext)
214   Завершает вызов без значения
217 Объявляет — TConstArrayView<FInstancedStruct> ContextData = HasContext->GetContextData();
218 Вызывает Chooser::CopyPropertyChain(InBindingChain, OutPropertyBinding)
221 Объявляет — uint32 UIIndex = 0;
222 Цикл — for (int32 ContextIndex=0; ContextIndex<ContextData.Num(); ContextIndex++)
224   Объявляет — const FInstancedStruct& ContextStruct = ContextData[ContextIndex];
226   Если (ContextStruct.GetPtr<FContextObjectTypeClass>() || ContextStruct.GetPtr<FContextObjectTypeStruct>())
228     Если (UIIndex == OutPropertyBinding.ContextIndex)
230       Записывает в OutPropertyBinding.ContextIndex значение ContextIndex
231       Выходит из ближайшего цикла или switch — break;
233     Операция — UIIndex++
237 Объявляет — FField* Property = InBindingChain.Last().Field.ToField();
239 Записывает в OutPropertyBinding.DisplayName значение ""
240 Если (InBindingChain.Num() == 1)
243   Если (ContextData.IsValidIndex(OutPropertyBinding.ContextIndex))
245     Если (const FContextObjectTypeStruct* StructContext = ContextData[OutPropertyBinding.ContextIndex].GetPtr<FContextObjectTypeStruct>())
247       Если (StructContext->Struct)
249         Записывает в OutPropertyBinding.DisplayName значение StructContext->Struct->GetDisplayNameText().ToString()
252     Иначе
252       Если (const FContextObjectTypeClass* ClassContext = ContextData[OutPropertyBinding.ContextIndex].GetPtr<FContextObjectTypeClass>())
254         Если (ClassContext->Class)
256           Записывает в OutPropertyBinding.DisplayName значение ClassContext->Class->GetDisplayNameText().ToString()
261 Иначе
264   Если (Property)
266     Записывает в OutPropertyBinding.DisplayName значение Property->GetDisplayNameText().ToString()
267     Объявляет — static const int ShortNameLength = 5;
268     Если (OutPropertyBinding.DisplayName.Len() < ShortNameLength && InBindingChain.Num() > 2)
270       Объявляет — FField* ParentProperty = InBindingChain[InBindingChain.Num() - 2].Field.ToField();
271       Записывает в OutPropertyBinding.DisplayName значение ParentProperty->GetDisplayNameText().ToString() + "." + OutPropertyBinding.DisplayName
276 Вызывает OutPropertyBinding.SetPropertyData(HasContext,Property)
278 Вызывает OutPropertyBinding.Compile(HasContext)
```

<a id="sym-124932"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::CreatePropertyAccessWidget

Plugins/Chooser/Source/ChooserEditor/Private/SPropertyAccessChainWidget.cpp, строка 281 · function

```
TSharedRef<SWidget> UE::ChooserEditor::SPropertyAccessChainWidget::CreatePropertyAccessWidget()
```

AST · строки 281–562

```
283 Объявляет — FPropertyBindingWidgetArgs Args;
284 Записывает в Args.bAllowPropertyBindings значение true
286 Объявляет — TConstArrayView<FInstancedStruct> ContextData;
287 Если (ContextClassOwner)
289   Записывает в ContextData значение ContextClassOwner->GetContextData()
292 Записывает в Args.bAllowUObjectFunctions значение true
293 Записывает в Args.bAllowOnlyThreadSafeFunctions значение true
295 Объявляет — auto CanBindProperty = [this](FProperty* Property, TConstArrayView<FBindingChainElement> InBindingChain) { if (TypeFilter == "" || Property == nullptr) { return true; } if (TypeFilter == "struct") { // special case for struct of any type return CastField<FStructProperty>(Property) != nullptr; } if (TypeFilter == "object") { // special case for objects references of any type return CastField<FObjectPropertyBase>(Property) != nullptr; } if (TypeFilter == "double") { // special case for doubles to bind to either floats or doubles return Property->GetCPPType() == "float" || Property->GetCPPType() == "double" || Property->GetCPPType() == "int32"; } else if (TypeFilter == "enum") { // special case for enums, to find properties of type EnumProperty or ByteProperty which have an Enum if (const FEnumProperty* EnumProperty = CastField<const FEnumProperty>(Property)) { return true; } else if (const FByteProperty* ByteProperty = CastField<const FByteProperty>(Property)) { return ByteProperty->Enum != nullptr; } return false; } else if (TypeFilter == "bool") { // special case for bools, because CPPType == "bool" doesn't catch: uint8 bBool : 1 if (const FBoolProperty* BoolProperty = CastField<const FBoolProperty>(Property)) { return true; } return false; } const FString CPPType = Property->GetCPPType(); return CPPType == TypeFilter || CPPType == AlternateTypeFilter; };
347 Записывает в Args.OnCanBindToContextStructWithIndex значение FOnCanBindToContextStructWithIndex::CreateLambda([this](UStruct* StructType, int32 StructIndex) { if (StructType) { if (TypeFilter == "struct" && !StructType->IsChildOf(UObject::StaticClass())) { // struct bindings can bind any type of struct return true; } else { const FString CPPName = StructType->GetPrefixCPP() + StructType->GetName(); return CPPName == TypeFilter; } } return false; })
365 Записывает в Args.OnCanBindPropertyWithBindingChain значение FOnCanBindPropertyWithBindingChain::CreateLambda(CanBindProperty)
367 Записывает в Args.OnCanBindFunction значение FOnCanBindFunction::CreateLambda([CanBindProperty](UFunction* Function) { if (Function->NumParms !=1) { // only allow binding object member functions which have no parameters return false; } if (FProperty* ReturnProperty = Function->GetReturnProperty()) { return CanBindProperty(ReturnProperty, {}); } return false; })
383 Записывает в Args.OnCanBindToClass значение FOnCanBindToClass::CreateLambda([](UClass* InClass) { return true; })
388 Объявляет — FLinearColor BindingColorValue = FLinearColor::Gray;
389 Если (BindingColor != "")
391   Объявляет — const UGraphEditorSettings* GraphEditorSettings = GetDefault<UGraphEditorSettings>();
392   Если (const FStructProperty* ColorProperty = FindFProperty<FStructProperty>(GraphEditorSettings->GetClass(), FName(BindingColor)))
394     Записывает в BindingColorValue значение *ColorProperty->ContainerPtrToValuePtr<FLinearColor>(GraphEditorSettings)
398 Записывает в Args.CurrentBindingColor значение MakeAttributeLambda([BindingColorValue]() { return BindingColorValue; })
402 Записывает в Args.OnCanBindToSubObjectClass значение FOnCanBindToSubObjectClass::CreateLambda([](UClass* InClass) { // CanBindToSubObjectClass does the opposite of what it's name says.  True means don't allow bindings // don't allow binding to any object propertoes (forcing use of thread safe functions to access objects) return true; })
409 Записывает в Args.OnCanAcceptPropertyOrChildrenWithBindingChain значение FOnCanAcceptPropertyOrChildrenWithBindingChain::CreateLambda([](FProperty* InProperty, TConstArrayView<FBindingChainElement> BindingChain) { // Make only blueprint visible properties visible for binding. return InProperty->HasAnyPropertyFlags(CPF_BlueprintVisible); })
415 Если (OnAddBinding.IsBound())
417   Записывает в Args.OnAddBinding значение OnAddBinding
419 Иначе
421   Записывает в Args.OnAddBinding значение FOnAddBinding::CreateLambda( [this](FName InPropertyName, const TArray<FBindingChainElement>& InBindingChain) { if (PropertyBindingValue.IsSet()) { FChooserPropertyBinding* ContextProperty = PropertyBindingValue.Get(); UObject* TransactionObject = Cast<UObject>(ContextClassOwner); const FScopedTransaction Transaction(NSLOCTEXT("ContextPropertyWidget", "Change Property Binding", "Change Property Binding")); TransactionObject->Modify(true); SetPropertyBinding(ContextClassOwner, InBindingChain, *PropertyBindingValue.Get()); OnValueChanged.ExecuteIfBound(); } })
439 Записывает в Args.CurrentBindingToolTipText значение MakeAttributeLambda([this]() { const FText Bind = NSLOCTEXT("ContextPropertyWidget", "Bind", "Bind"); FText CurrentValue = Bind; const FChooserPropertyBinding* PropertyValue = PropertyBindingValue.Get(); if (PropertyValue != nullptr) { if (!PropertyValue->CompileMessage.IsEmpty()) { CurrentValue = PropertyValue->CompileMessage; } else { if (PropertyValue->PropertyBindingChain.Num()>0) { TArray<FText> BindingChainText; BindingChainText.Reserve(PropertyValue->PropertyBindingChain.Num()); for (const FName& Name : PropertyValue->PropertyBindingChain) { BindingChainText.Add(FText::FromName(Name)); } CurrentValue = FText::Join(NSLOCTEXT("ContextPropertyWidget", "PropertyPathSeparator","."), BindingChainText); } } } return CurrentValue; })
471 Записывает в Args.CurrentBindingText значение MakeAttributeLambda([this]() { const FText Bind = NSLOCTEXT("ContextPropertyWidget", "Bind", "Bind"); FText CurrentValue = Bind; const FChooserPropertyBinding* PropertyValue = PropertyBindingValue.Get(); if (PropertyValue == nullptr) { return FText(); } int BindingChainLength = PropertyValue->PropertyBindingChain.Num(); if (BindingChainLength == 0) { if (PropertyValue->ContextIndex >= 0) { // direct binding to a context struct if (ContextClassOwner) { TConstArrayView<FInstancedStruct> ContextData = ContextClassOwner->GetContextData(); if (ContextData.IsValidIndex(PropertyValue->ContextIndex)) { if (const FContextObjectTypeStruct* StructType = ContextData[PropertyValue->ContextIndex].GetPtr<FContextObjectTypeStruct>()) { if (StructType->Struct) { CurrentValue = FText::FromString(StructType->Struct->GetAuthoredName()); } } } } } } else { if (!PropertyValue->DisplayName.IsEmpty()) { CurrentValue = FText::FromString(PropertyValue->DisplayName); } else if (BindingChainLength == 1) { // single property, just use the property name CurrentValue = FText::FromName(PropertyValue->PropertyBindingChain.Last()); } else { // for longer chains always show the last struct/object name, and the final property name (full path in tooltip) CurrentValue = FText::Join(NSLOCTEXT("ContextPropertyWidget", "PropertyPathSeparator","."), TArray<FText>({ FText::FromName(PropertyValue->PropertyBindingChain[BindingChainLength-2]), FText::FromName(PropertyValue->PropertyBindingChain[BindingChainLength-1]) })); } } return CurrentValue; })
530 Записывает в Args.CurrentBindingImage значение MakeAttributeLambda([this]() -> const FSlateBrush* { static FName PropertyIcon(TEXT("Kismet.Tabs.Variables")); static FName WarningIcon(TEXT("Icons.WarningWithColor")); bool bHasWarning = false; const FChooserPropertyBinding* PropertyValue = PropertyBindingValue.Get(); if (PropertyValue != nullptr) { bHasWarning = !PropertyValue->CompileMessage.IsEmpty(); } return FAppStyle::GetBrush(bHasWarning ? WarningIcon : PropertyIcon); })
545 Объявляет — TArray<FBindingContextStruct> ContextStructs;
546 Перебор — for (const FInstancedStruct& ContextStruct : ContextData)
548   Если (const FContextObjectTypeClass* ClassType = ContextStruct.GetPtr<FContextObjectTypeClass>())
550     Вызывает ContextStructs.SetNum(ContextStructs.Num()+1)
551     Записывает в ContextStructs.Last().Struct значение ClassType->Class
553   Иначе
553     Если (const FContextObjectTypeStruct* StructType = ContextStruct.GetPtr<FContextObjectTypeStruct>())
555       Вызывает ContextStructs.SetNum(ContextStructs.Num()+1)
556       Записывает в ContextStructs.Last().Struct значение StructType->Struct
560 Объявляет — const IPropertyAccessEditor& PropertyAccessEditor = IModularFeatures::Get().GetModularFeature<IPropertyAccessEditor>("PropertyAccessEditor");
561 Возвращает PropertyAccessEditor.MakePropertyBindingWidget(ContextStructs, Args)
```

<a id="sym-124933"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::CreatePropertyAccessWidget::__anon03cfe4ed0902

Plugins/Chooser/Source/ChooserEditor/Private/SPropertyAccessChainWidget.cpp, строка 296 · function

```
UE::ChooserEditor::SPropertyAccessChainWidget::CreatePropertyAccessWidget::__anon03cfe4ed0902(FProperty* Property, TConstArrayView<FBindingChainElement> InBindingChain)
```

Лямбда AST · строки 296–344

```
295 Захват лямбды — [this]
297 Если (TypeFilter == "" || Property == nullptr)
299   Возвращает true
301 Если (TypeFilter == "struct")
304   Возвращает CastField<FStructProperty>(Property) != nullptr
306 Если (TypeFilter == "object")
309   Возвращает CastField<FObjectPropertyBase>(Property) != nullptr
311 Если (TypeFilter == "double")
314   Возвращает Property->GetCPPType() == "float" || Property->GetCPPType() == "double" || Property->GetCPPType() == "int32"
316 Иначе
316   Если (TypeFilter == "enum")
320     Если (const FEnumProperty* EnumProperty = CastField<const FEnumProperty>(Property))
322       Возвращает true
324     Иначе
324       Если (const FByteProperty* ByteProperty = CastField<const FByteProperty>(Property))
326         Возвращает ByteProperty->Enum != nullptr
328     Возвращает false
330   Иначе
330     Если (TypeFilter == "bool")
334       Если (const FBoolProperty* BoolProperty = CastField<const FBoolProperty>(Property))
336         Возвращает true
338       Возвращает false
341 Объявляет — const FString CPPType = Property->GetCPPType();
343 Возвращает CPPType == TypeFilter || CPPType == AlternateTypeFilter
```

<a id="sym-124934"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::CreatePropertyAccessWidget::__anon03cfe4ed0a02

Plugins/Chooser/Source/ChooserEditor/Private/SPropertyAccessChainWidget.cpp, строка 348 · function

```
UE::ChooserEditor::SPropertyAccessChainWidget::CreatePropertyAccessWidget::__anon03cfe4ed0a02(UStruct* StructType, int32 StructIndex)
```

Лямбда AST · строки 348–363

```
347 Захват лямбды — [this]
349 Если (StructType)
351   Если (TypeFilter == "struct" && !StructType->IsChildOf(UObject::StaticClass()))
354     Возвращает true
356   Иначе
358     Объявляет — const FString CPPName = StructType->GetPrefixCPP() + StructType->GetName();
359     Возвращает CPPName == TypeFilter
362 Возвращает false
```

<a id="sym-124935"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::CreatePropertyAccessWidget::__anon03cfe4ed0b02

Plugins/Chooser/Source/ChooserEditor/Private/SPropertyAccessChainWidget.cpp, строка 368 · function

```
UE::ChooserEditor::SPropertyAccessChainWidget::CreatePropertyAccessWidget::__anon03cfe4ed0b02(UFunction* Function)
```

Лямбда AST · строки 368–381

```
367 Захват лямбды — [CanBindProperty]
369 Если (Function->NumParms !=1)
372   Возвращает false
375 Если (FProperty* ReturnProperty = Function->GetReturnProperty())
377   Возвращает CanBindProperty(ReturnProperty, {})
380 Возвращает false
```

<a id="sym-124936"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::CreatePropertyAccessWidget::__anon03cfe4ed0c02

Plugins/Chooser/Source/ChooserEditor/Private/SPropertyAccessChainWidget.cpp, строка 384 · function

```
UE::ChooserEditor::SPropertyAccessChainWidget::CreatePropertyAccessWidget::__anon03cfe4ed0c02(UClass* InClass)
```

Лямбда AST · строки 384–386

```
383 Захват лямбды — []
385 Возвращает true
```

<a id="sym-124937"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::CreatePropertyAccessWidget::__anon03cfe4ed0d02

Plugins/Chooser/Source/ChooserEditor/Private/SPropertyAccessChainWidget.cpp, строка 398 · function

```
UE::ChooserEditor::SPropertyAccessChainWidget::CreatePropertyAccessWidget::__anon03cfe4ed0d02()
```

Лямбда AST · строки 398–400

```
398 Захват лямбды — [BindingColorValue]
399 Возвращает BindingColorValue
```

<a id="sym-124938"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::CreatePropertyAccessWidget::__anon03cfe4ed0e02

Plugins/Chooser/Source/ChooserEditor/Private/SPropertyAccessChainWidget.cpp, строка 403 · function

```
UE::ChooserEditor::SPropertyAccessChainWidget::CreatePropertyAccessWidget::__anon03cfe4ed0e02(UClass* InClass)
```

Лямбда AST · строки 403–407

```
402 Захват лямбды — []
406 Возвращает true
```

<a id="sym-124939"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::CreatePropertyAccessWidget::__anon03cfe4ed0f02

Plugins/Chooser/Source/ChooserEditor/Private/SPropertyAccessChainWidget.cpp, строка 410 · function

```
UE::ChooserEditor::SPropertyAccessChainWidget::CreatePropertyAccessWidget::__anon03cfe4ed0f02(FProperty* InProperty, TConstArrayView<FBindingChainElement> BindingChain)
```

Лямбда AST · строки 410–413

```
409 Захват лямбды — []
412 Возвращает InProperty->HasAnyPropertyFlags(CPF_BlueprintVisible)
```

<a id="sym-124940"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::CreatePropertyAccessWidget::__anon03cfe4ed1002

Plugins/Chooser/Source/ChooserEditor/Private/SPropertyAccessChainWidget.cpp, строка 423 · function

```
UE::ChooserEditor::SPropertyAccessChainWidget::CreatePropertyAccessWidget::__anon03cfe4ed1002(FName InPropertyName, const TArray<FBindingChainElement>& InBindingChain)
```

Лямбда AST · строки 423–436

```
422 Захват лямбды — [this]
424 Если (PropertyBindingValue.IsSet())
426   Объявляет — FChooserPropertyBinding* ContextProperty = PropertyBindingValue.Get();
428   Объявляет — UObject* TransactionObject = Cast<UObject>(ContextClassOwner);
430   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("ContextPropertyWidget", "Change Property Binding", "Change Property Binding"));
431   Вызывает TransactionObject->Modify(true)
433   Вызывает SetPropertyBinding(ContextClassOwner, InBindingChain, *PropertyBindingValue.Get())
434   Вызывает OnValueChanged.ExecuteIfBound()
```

<a id="sym-124941"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::CreatePropertyAccessWidget::__anon03cfe4ed1102

Plugins/Chooser/Source/ChooserEditor/Private/SPropertyAccessChainWidget.cpp, строка 440 · function

```
UE::ChooserEditor::SPropertyAccessChainWidget::CreatePropertyAccessWidget::__anon03cfe4ed1102()
```

Лямбда AST · строки 440–469

```
439 Захват лямбды — [this]
441 Объявляет — const FText Bind = NSLOCTEXT("ContextPropertyWidget", "Bind", "Bind");
442 Объявляет — FText CurrentValue = Bind;
444 Объявляет — const FChooserPropertyBinding* PropertyValue = PropertyBindingValue.Get();
445 Если (PropertyValue != nullptr)
447   Если (!PropertyValue->CompileMessage.IsEmpty())
449     Записывает в CurrentValue значение PropertyValue->CompileMessage
451   Иначе
453     Если (PropertyValue->PropertyBindingChain.Num()>0)
455       Объявляет — TArray<FText> BindingChainText;
456       Вызывает BindingChainText.Reserve(PropertyValue->PropertyBindingChain.Num())
458       Перебор — for (const FName& Name : PropertyValue->PropertyBindingChain)
460         Вызывает BindingChainText.Add(FText::FromName(Name))
463       Записывает в CurrentValue значение FText::Join(NSLOCTEXT("ContextPropertyWidget", "PropertyPathSeparator","."), BindingChainText)
468 Возвращает CurrentValue
```

<a id="sym-124942"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::CreatePropertyAccessWidget::__anon03cfe4ed1202

Plugins/Chooser/Source/ChooserEditor/Private/SPropertyAccessChainWidget.cpp, строка 472 · function

```
UE::ChooserEditor::SPropertyAccessChainWidget::CreatePropertyAccessWidget::__anon03cfe4ed1202()
```

Лямбда AST · строки 472–528

```
471 Захват лямбды — [this]
473 Объявляет — const FText Bind = NSLOCTEXT("ContextPropertyWidget", "Bind", "Bind");
474 Объявляет — FText CurrentValue = Bind;
476 Объявляет — const FChooserPropertyBinding* PropertyValue = PropertyBindingValue.Get();
478 Если (PropertyValue == nullptr)
480   Возвращает FText()
483 Объявляет — int BindingChainLength = PropertyValue->PropertyBindingChain.Num();
484 Если (BindingChainLength == 0)
486   Если (PropertyValue->ContextIndex >= 0)
489     Если (ContextClassOwner)
491       Объявляет — TConstArrayView<FInstancedStruct> ContextData = ContextClassOwner->GetContextData();
492       Если (ContextData.IsValidIndex(PropertyValue->ContextIndex))
494         Если (const FContextObjectTypeStruct* StructType = ContextData[PropertyValue->ContextIndex].GetPtr<FContextObjectTypeStruct>())
496           Если (StructType->Struct)
498             Записывает в CurrentValue значение FText::FromString(StructType->Struct->GetAuthoredName())
505 Иначе
507   Если (!PropertyValue->DisplayName.IsEmpty())
509     Записывает в CurrentValue значение FText::FromString(PropertyValue->DisplayName)
511   Иначе
511     Если (BindingChainLength == 1)
514       Записывает в CurrentValue значение FText::FromName(PropertyValue->PropertyBindingChain.Last())
516     Иначе
519       Записывает в CurrentValue значение FText::Join(NSLOCTEXT("ContextPropertyWidget", "PropertyPathSeparator","."), TArray<FText>({ FText::FromName(PropertyValue->PropertyBindingChain[BindingChainLength-2]), FText::FromName(PropertyValue->PropertyBindingChain[BindingChainLength-1]) }))
527 Возвращает CurrentValue
```

<a id="sym-124943"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::CreatePropertyAccessWidget::__anon03cfe4ed1302

Plugins/Chooser/Source/ChooserEditor/Private/SPropertyAccessChainWidget.cpp, строка 531 · function

```
const FSlateBrush * UE::ChooserEditor::SPropertyAccessChainWidget::CreatePropertyAccessWidget::__anon03cfe4ed1302()
```

Лямбда AST · строки 531–543

```
530 Захват лямбды — [this]
532 Объявляет — static FName PropertyIcon(TEXT("Kismet.Tabs.Variables"));
533 Объявляет — static FName WarningIcon(TEXT("Icons.WarningWithColor"));
534 Объявляет — bool bHasWarning = false;
536 Объявляет — const FChooserPropertyBinding* PropertyValue = PropertyBindingValue.Get();
537 Если (PropertyValue != nullptr)
539   Записывает в bHasWarning значение !PropertyValue->CompileMessage.IsEmpty()
542 Возвращает FAppStyle::GetBrush(bHasWarning ? WarningIcon : PropertyIcon)
```

<a id="sym-124944"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::UpdateWidget

Plugins/Chooser/Source/ChooserEditor/Private/SPropertyAccessChainWidget.cpp, строка 564 · function

```
void UE::ChooserEditor::SPropertyAccessChainWidget::UpdateWidget()
```

AST · строки 564–567

```
566 Операция — ChildSlot[ CreatePropertyAccessWidget() ]
```

<a id="sym-124945"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::ContextClassChanged

Plugins/Chooser/Source/ChooserEditor/Private/SPropertyAccessChainWidget.cpp, строка 569 · function

```
void UE::ChooserEditor::SPropertyAccessChainWidget::ContextClassChanged()
```

Передаёт управление UpdateWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 569–572

```
571 Вызывает UpdateWidget()
```

<a id="sym-124946"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::Construct

Plugins/Chooser/Source/ChooserEditor/Private/SPropertyAccessChainWidget.cpp, строка 574 · function

```
void UE::ChooserEditor::SPropertyAccessChainWidget::Construct(const FArguments & InArgs)
```

AST · строки 574–598

```
576 Записывает в TypeFilter значение InArgs._TypeFilter
577 Записывает в BindingColor значение InArgs._BindingColor
578 Записывает в ContextClassOwner значение InArgs._ContextClassOwner
579 Записывает в bAllowFunctions значение InArgs._AllowFunctions
580 Записывает в OnValueChanged значение InArgs._OnValueChanged
581 Записывает в PropertyBindingValue значение InArgs._PropertyBindingValue
582 Записывает в OnAddBinding значение InArgs._OnAddBinding
583 Вызывает UpdateWidget()
585 Если (TypeFilter.Len() > 0)
587   Если (TypeFilter[TypeFilter.Len() - 1] == '*')
589     Объявляет — FString Trimmed = TypeFilter.TrimChar('*');
590     Записывает в AlternateTypeFilter значение "TObjectPtr<" + Trimmed + ">"
594 Если (ContextClassOwner)
596   Вызывает ContextClassOwner->OnContextClassChanged.AddSP(this, &SPropertyAccessChainWidget::ContextClassChanged)
```

<a id="sym-124947"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::~SPropertyAccessChainWidget

Plugins/Chooser/Source/ChooserEditor/Private/SPropertyAccessChainWidget.cpp, строка 600 · function

```
UE::ChooserEditor::SPropertyAccessChainWidget::~SPropertyAccessChainWidget()
```

AST · строки 600–602

```
601 Пустое тело функции.
```

<a id="sym-124948"></a>

## UE::ChooserEditor::MakeColumnHeaderWidget

Plugins/Chooser/Source/ChooserEditor/Public/ChooserColumnHeader.h, строка 13 · prototype

```
TSharedRef<SWidget> UE::ChooserEditor::MakeColumnHeaderWidget(UChooserTable * Chooser,FChooserColumnBase * Column,const FText & ColumnName,const FText & ColumnTooltip,const FSlateBrush * ColumnIcon,TSharedPtr<SWidget> DebugWidget,FChooserWidgetValueChanged ValueChanged=FChooserWidgetValueChanged ())
```

[Разбор связанной реализации](symbols-0124.md#sym-123981)

<a id="sym-124949"></a>

## UE::ChooserEditor::FChooserEditorStyle::FChooserEditorStyle

Plugins/Chooser/Source/ChooserEditor/Public/ChooserEditorStyle.h, строка 13 · prototype

```
UE::ChooserEditor::FChooserEditorStyle::FChooserEditorStyle()
```

[Разбор связанной реализации](symbols-0125.md#sym-124041)

<a id="sym-124950"></a>

## UE::ChooserEditor::FChooserEditorStyle::Initialize

Plugins/Chooser/Source/ChooserEditor/Public/ChooserEditorStyle.h, строка 14 · prototype

```
void UE::ChooserEditor::FChooserEditorStyle::Initialize()
```

[Разбор связанной реализации](symbols-0125.md#sym-124042)

<a id="sym-124951"></a>

## UE::ChooserEditor::FChooserEditorStyle::Shutdown

Plugins/Chooser/Source/ChooserEditor/Public/ChooserEditorStyle.h, строка 15 · prototype

```
void UE::ChooserEditor::FChooserEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0125.md#sym-124043)

<a id="sym-124952"></a>

## UE::ChooserEditor::FChooserEditorStyle::Get

Plugins/Chooser/Source/ChooserEditor/Public/ChooserEditorStyle.h, строка 17 · prototype

```
const ISlateStyle & UE::ChooserEditor::FChooserEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0125.md#sym-124044)

<a id="sym-124953"></a>

## FChooserInitializer::~FChooserInitializer

Plugins/Chooser/Source/ChooserEditor/Public/ChooserInitializer.h, строка 13 · prototype

```
FChooserInitializer::~FChooserInitializer()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-124954"></a>

## FChooserInitializer::OverrideClass

Plugins/Chooser/Source/ChooserEditor/Public/ChooserInitializer.h, строка 15 · function

```
UClass * FChooserInitializer::OverrideClass(UClass * Class) const
```

AST · строки 15–18

```
17 Возвращает Class
```

<a id="sym-124955"></a>

## FChooserInitializer::InitializeSignature

Plugins/Chooser/Source/ChooserEditor/Public/ChooserInitializer.h, строка 20 · function

```
void FChooserInitializer::InitializeSignature(UChooserSignature * ChooserSignature) const
```

AST · строки 20–27

```
23 Если (UChooserTable* Chooser = Cast<UChooserTable>(ChooserSignature))
25   Вызывает Initialize(Chooser)
```

<a id="sym-124956"></a>

## FChooserInitializer::Initialize

Plugins/Chooser/Source/ChooserEditor/Public/ChooserInitializer.h, строка 30 · function

```
void FChooserInitializer::Initialize(UChooserTable * Chooser) const
```

Границы Ctags · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-124957"></a>

## FGenericChooserInitializer::InitializeSignature

Plugins/Chooser/Source/ChooserEditor/Public/ChooserInitializer.h, строка 39 · prototype

```
void FGenericChooserInitializer::InitializeSignature(UChooserSignature * ChooserSignature) const
```

[Разбор связанной реализации](symbols-0125.md#sym-124099)

<a id="sym-124958"></a>

## FChooserPlayerInitializer::InitializeSignature

Plugins/Chooser/Source/ChooserEditor/Public/ChooserInitializer.h, строка 59 · prototype

```
void FChooserPlayerInitializer::InitializeSignature(UChooserSignature * Chooser) const
```

[Разбор связанной реализации](symbols-0125.md#sym-124100)

<a id="sym-124959"></a>

## FNoPrimaryResultChooserInitializer::InitializeSignature

Plugins/Chooser/Source/ChooserEditor/Public/ChooserInitializer.h, строка 70 · prototype

```
void FNoPrimaryResultChooserInitializer::InitializeSignature(UChooserSignature * Chooser) const
```

[Разбор связанной реализации](symbols-0125.md#sym-124101)

<a id="sym-124960"></a>

## FChooserTableEditorCommands::FChooserTableEditorCommands

Plugins/Chooser/Source/ChooserEditor/Public/ChooserTableEditorCommands.h, строка 15 · function

```
FChooserTableEditorCommands::FChooserTableEditorCommands()
```

AST · строки 15–18

```
16 Инициализирует — : TCommands<FChooserTableEditorCommands>("ChooserTableEditor", NSLOCTEXT("Contexts", "ChooserTableEditor", "Chooser Table Editor"), NAME_None, FAppStyle::GetAppStyleSetName())
17 Пустое тело функции.
```

<a id="sym-124961"></a>

## FChooserTableEditorCommands::RegisterCommands

Plugins/Chooser/Source/ChooserEditor/Public/ChooserTableEditorCommands.h, строка 31 · function

```
void FChooserTableEditorCommands::RegisterCommands()
```

AST с фрагментами · строки 31–42

```
33 Вызывает UI_COMMAND(EditChooserSettings, "Table Settings", "Edit the root properties of the ChooserTable asset.", EUserInterfaceActionType::Button, FInputChord())
34 Вызывает UI_COMMAND(AutoPopulateAll, "AutoPopulate All", "Auto Populate cell data for all supported columns", EUserInterfaceActionType::Button, FInputChord())
35 Вызывает UI_COMMAND(AutoPopulateSelection, "AutoPopulate", "Auto Populate cell data for selection (requires Columns that support Auto Populate)", EUserInterfaceActionType::Button, FInputChord())
36 Вызывает UI_COMMAND(RemoveDisabledData, "Remove Disabled Data", "Delete all data that's marked as disabled.", EUserInterfaceActionType::Button, FInputChord())
37 Вызывает UI_COMMAND(Disable, "Disable", "Disable the selected Rows or Column.", EUserInterfaceActionType::Check, FInputChord())
38 Вызывает UI_COMMAND(MoveLeft, "Move Left", "Move the selected column to the left", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt, EKeys::Left))
39 Вызывает UI_COMMAND(MoveRight, "Move Right", "Move the selected column to the right", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt, EKeys::Right))
40 Вызывает UI_COMMAND(MoveUp, "Move Up", "Move the selected row(s) up", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt, EKeys::Up))
41 Вызывает UI_COMMAND(MoveDown, "Move Down", "Move the selecte row(s) down", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt, EKeys::Down))
```

<a id="sym-124962"></a>

## UE::ChooserEditor::IChooserEditorModule::CreateChooserTableViewModel

Plugins/Chooser/Source/ChooserEditor/Public/IChooserEditorModule.h, строка 18 · prototype

```
TSharedPtr<IChooserTableViewModel> UE::ChooserEditor::IChooserEditorModule::CreateChooserTableViewModel(UChooserTable * ChooserTable)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-124963"></a>

## UE::ChooserEditor::IChooserEditorModule::CreateChooserTableView

Plugins/Chooser/Source/ChooserEditor/Public/IChooserEditorModule.h, строка 19 · prototype

```
TSharedPtr<SWidget> UE::ChooserEditor::IChooserEditorModule::CreateChooserTableView(TSharedPtr<IChooserTableViewModel> ViewModel,TSharedPtr<FUICommandList> CommandList)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-124964"></a>

## UE::ChooserEditor::IChooserTableView::GetViewModel

Plugins/Chooser/Source/ChooserEditor/Public/IChooserTableView.h, строка 18 · prototype

```
TSharedPtr<IChooserTableViewModel> UE::ChooserEditor::IChooserTableView::GetViewModel()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-124965"></a>

## UE::ChooserEditor::DECLARE_DELEGATE_OneParam

Plugins/Chooser/Source/ChooserEditor/Public/IChooserTableViewModel.h, строка 19 · prototype

```
UE::ChooserEditor::DECLARE_DELEGATE_OneParam(FShowDetails,const TArray<UObject * > &)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FShowDetails,const TArray<UObject * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-124966"></a>

## UE::ChooserEditor::DECLARE_DELEGATE_OneParam

Plugins/Chooser/Source/ChooserEditor/Public/IChooserTableViewModel.h, строка 20 · prototype

```
UE::ChooserEditor::DECLARE_DELEGATE_OneParam(FOpenObject,UObject *)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOpenObject,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-124967"></a>

## UE::ChooserEditor::IChooserTableViewModel::~IChooserTableViewModel

Plugins/Chooser/Source/ChooserEditor/Public/IChooserTableViewModel.h, строка 25 · function

```
UE::ChooserEditor::IChooserTableViewModel::~IChooserTableViewModel()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-124968"></a>

## UE::ChooserEditor::IChooserTableViewModel::SetShowDetailsDelegate

Plugins/Chooser/Source/ChooserEditor/Public/IChooserTableViewModel.h, строка 27 · prototype

```
void UE::ChooserEditor::IChooserTableViewModel::SetShowDetailsDelegate(FShowDetails InShowDetailsDelegate)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-124969"></a>

## UE::ChooserEditor::IChooserTableViewModel::SetOpenObjectDelegate

Plugins/Chooser/Source/ChooserEditor/Public/IChooserTableViewModel.h, строка 28 · prototype

```
void UE::ChooserEditor::IChooserTableViewModel::SetOpenObjectDelegate(FOpenObject InOpenObjectDelegate)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-124970"></a>

## UE::ChooserEditor::IChooserTableViewModel::RegisterMenus

Plugins/Chooser/Source/ChooserEditor/Public/IChooserTableViewModel.h, строка 29 · prototype

```
void UE::ChooserEditor::IChooserTableViewModel::RegisterMenus(TSharedPtr<FUICommandList> CommandList)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-124971"></a>

## UE::ChooserEditor::IChooserTableViewModel::GetRootChooser

Plugins/Chooser/Source/ChooserEditor/Public/IChooserTableViewModel.h, строка 31 · prototype

```
const UChooserTable * UE::ChooserEditor::IChooserTableViewModel::GetRootChooser() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-124972"></a>

## UE::ChooserEditor::IChooserTableViewModel::GetRootChooser

Plugins/Chooser/Source/ChooserEditor/Public/IChooserTableViewModel.h, строка 32 · prototype

```
UChooserTable * UE::ChooserEditor::IChooserTableViewModel::GetRootChooser()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-124973"></a>

## UE::ChooserEditor::IChooserTableViewModel::GetChooser

Plugins/Chooser/Source/ChooserEditor/Public/IChooserTableViewModel.h, строка 33 · prototype

```
UChooserTable * UE::ChooserEditor::IChooserTableViewModel::GetChooser()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-124974"></a>

## UE::ChooserEditor::IChooserTableViewModel::GetChooser

Plugins/Chooser/Source/ChooserEditor/Public/IChooserTableViewModel.h, строка 34 · prototype

```
const UChooserTable * UE::ChooserEditor::IChooserTableViewModel::GetChooser() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-124975"></a>

## UE::ChooserEditor::IChooserTableViewModel::SetChooser

Plugins/Chooser/Source/ChooserEditor/Public/IChooserTableViewModel.h, строка 35 · prototype

```
void UE::ChooserEditor::IChooserTableViewModel::SetChooser(UChooserTable * Chooser)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-124976"></a>

## UE::ChooserEditor::IChooserTableViewModel::RefreshAll

Plugins/Chooser/Source/ChooserEditor/Public/IChooserTableViewModel.h, строка 37 · prototype

```
void UE::ChooserEditor::IChooserTableViewModel::RefreshAll()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-124977"></a>

## UE::ChooserEditor::IChooserTableViewModel::AutoPopulateAll

Plugins/Chooser/Source/ChooserEditor/Public/IChooserTableViewModel.h, строка 38 · prototype

```
void UE::ChooserEditor::IChooserTableViewModel::AutoPopulateAll()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-124978"></a>

## UE::ChooserEditor::IChooserTableViewModel::SelectRootProperties

Plugins/Chooser/Source/ChooserEditor/Public/IChooserTableViewModel.h, строка 39 · prototype

```
void UE::ChooserEditor::IChooserTableViewModel::SelectRootProperties()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-124979"></a>

## UE::ChooserEditor::FInterfaceClassFilter::FInterfaceClassFilter

Plugins/Chooser/Source/ChooserEditor/Public/ObjectChooserClassFilter.h, строка 13 · function

```
UE::ChooserEditor::FInterfaceClassFilter::FInterfaceClassFilter(UClass * InInterfaceType)
```

AST · строки 13–13

```
13 Инициализирует — : InterfaceType(InInterfaceType)
13 Пустое тело функции.
```

<a id="sym-124980"></a>

## UE::ChooserEditor::FInterfaceClassFilter::~FInterfaceClassFilter

Plugins/Chooser/Source/ChooserEditor/Public/ObjectChooserClassFilter.h, строка 14 · prototype

```
UE::ChooserEditor::FInterfaceClassFilter::~FInterfaceClassFilter()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-124981"></a>

## UE::ChooserEditor::FInterfaceClassFilter::IsClassAllowed

Plugins/Chooser/Source/ChooserEditor/Public/ObjectChooserClassFilter.h, строка 16 · function

```
bool UE::ChooserEditor::FInterfaceClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<class FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 16–19

```
18 Возвращает (InClass->ImplementsInterface(InterfaceType) && InClass->HasAnyClassFlags(CLASS_Abstract) == false)
```

<a id="sym-124982"></a>

## UE::ChooserEditor::FInterfaceClassFilter::IsUnloadedClassAllowed

Plugins/Chooser/Source/ChooserEditor/Public/ObjectChooserClassFilter.h, строка 21 · function

```
bool UE::ChooserEditor::FInterfaceClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const class IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<class FClassViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–24

```
23 Возвращает false
```

<a id="sym-124983"></a>

## UE::ChooserEditor::FStructFilter::FStructFilter

Plugins/Chooser/Source/ChooserEditor/Public/ObjectChooserClassFilter.h, строка 32 · function

```
UE::ChooserEditor::FStructFilter::FStructFilter(const UScriptStruct * InBaseType)
```

AST · строки 32–32

```
32 Инициализирует — : BaseType(InBaseType)
32 Пустое тело функции.
```

<a id="sym-124984"></a>

## UE::ChooserEditor::FStructFilter::IsStructAllowed

Plugins/Chooser/Source/ChooserEditor/Public/ObjectChooserClassFilter.h, строка 34 · function

```
bool UE::ChooserEditor::FStructFilter::IsStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const UScriptStruct * InStruct,TSharedRef<FStructViewerFilterFuncs> InFilterFuncs)
```

AST · строки 34–42

```
36 Если (InStruct->HasMetaData(TEXT("Hidden")))
38   Возвращает false
41 Возвращает InStruct->IsChildOf(BaseType) && InStruct !=BaseType
```

<a id="sym-124985"></a>

## UE::ChooserEditor::FStructFilter::IsUnloadedStructAllowed

Plugins/Chooser/Source/ChooserEditor/Public/ObjectChooserClassFilter.h, строка 43 · function

```
bool UE::ChooserEditor::FStructFilter::IsUnloadedStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const FSoftObjectPath & InStructPath,TSharedRef<class FStructViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–46

```
45 Возвращает false
```

<a id="sym-124986"></a>

## UE::ChooserEditor::IChooserTableWidgetInterface::~IChooserTableWidgetInterface

Plugins/Chooser/Source/ChooserEditor/Public/ObjectChooserWidgetFactories.h, строка 25 · function

```
UE::ChooserEditor::IChooserTableWidgetInterface::~IChooserTableWidgetInterface()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-124987"></a>

## UE::ChooserEditor::IChooserTableWidgetInterface::OpenObject

Plugins/Chooser/Source/ChooserEditor/Public/ObjectChooserWidgetFactories.h, строка 26 · prototype

```
void UE::ChooserEditor::IChooserTableWidgetInterface::OpenObject(UObject * Object)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-124988"></a>

## UE::ChooserEditor::FObjectChooserWidgetFactories::CreateWidget

Plugins/Chooser/Source/ChooserEditor/Public/ObjectChooserWidgetFactories.h, строка 40 · prototype

```
UE_API TSharedPtr<SWidget> UE::ChooserEditor::FObjectChooserWidgetFactories::CreateWidget(bool bReadOnly,UObject * TransactionObject,UScriptStruct * DataBaseType,FInstancedStruct * Data,UClass * ResultBaseClass,FChooserWidgetValueChanged ValueChanged=FChooserWidgetValueChanged (),IChooserTableWidgetInterface * ChooserWidgetInterface=nullptr,FText NullValueDisplayText=FText ())
```

[Разбор связанной реализации](symbols-0125.md#sym-124594)

<a id="sym-124989"></a>

## UE::ChooserEditor::FObjectChooserWidgetFactories::CreateWidget

Plugins/Chooser/Source/ChooserEditor/Public/ObjectChooserWidgetFactories.h, строка 43 · prototype

```
UE_API TSharedPtr<SWidget> UE::ChooserEditor::FObjectChooserWidgetFactories::CreateWidget(bool ReadOnly,UObject * TransactionObject,void * Value,const UStruct * ValueType,UClass * ResultBaseClass,FChooserWidgetValueChanged ValueChanged=FChooserWidgetValueChanged (),IChooserTableWidgetInterface * ChooserWidgetInterface=nullptr)
```

[Разбор связанной реализации](symbols-0125.md#sym-124585)

<a id="sym-124990"></a>

## UE::ChooserEditor::FObjectChooserWidgetFactories::CreateWidget

Plugins/Chooser/Source/ChooserEditor/Public/ObjectChooserWidgetFactories.h, строка 46 · prototype

```
UE_API TSharedPtr<SWidget> UE::ChooserEditor::FObjectChooserWidgetFactories::CreateWidget(bool ReadOnly,UObject * TransactionObject,const UScriptStruct * BaseType,void * Value,const UStruct * ValueType,UClass * ResultBaseClass,const FOnStructPicked & CreateClassCallback,TSharedPtr<SBorder> * InnerWidget=nullptr,FChooserWidgetValueChanged ValueChanged=FChooserWidgetValueChanged (),IChooserTableWidgetInterface * ChooserWidgetInterface=nullptr,FText NullValueDisplayText=FText ())
```

[Разбор связанной реализации](symbols-0125.md#sym-124595)

<a id="sym-124991"></a>

## UE::ChooserEditor::FObjectChooserWidgetFactories::CreateColumnWidget

Plugins/Chooser/Source/ChooserEditor/Public/ObjectChooserWidgetFactories.h, строка 51 · prototype

```
UE_API TSharedPtr<SWidget> UE::ChooserEditor::FObjectChooserWidgetFactories::CreateColumnWidget(FChooserColumnBase * Column,const UStruct * ColumnType,UChooserTable * Chooser,int Row)
```

[Разбор связанной реализации](symbols-0125.md#sym-124584)

<a id="sym-124992"></a>

## UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterWidgets

Plugins/Chooser/Source/ChooserEditor/Public/ObjectChooserWidgetFactories.h, строка 53 · prototype

```
UE_API void UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterWidgets()
```

[Разбор связанной реализации](symbols-0125.md#sym-124598)

<a id="sym-124993"></a>

## UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterWidgetCreator

Plugins/Chooser/Source/ChooserEditor/Public/ObjectChooserWidgetFactories.h, строка 55 · prototype

```
UE_API void UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterWidgetCreator(const UStruct * Type,FNewChooserWidgetCreator Creator)
```

[Разбор связанной реализации](symbols-0125.md#sym-124579)

<a id="sym-124994"></a>

## UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterWidgetCreator

Plugins/Chooser/Source/ChooserEditor/Public/ObjectChooserWidgetFactories.h, строка 56 · prototype

```
UE_API void UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterWidgetCreator(const UStruct * Type,FChooserWidgetCreator Creator)
```

[Разбор связанной реализации](symbols-0125.md#sym-124580)

<a id="sym-124995"></a>

## UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterColumnWidgetCreator

Plugins/Chooser/Source/ChooserEditor/Public/ObjectChooserWidgetFactories.h, строка 57 · prototype

```
UE_API void UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterColumnWidgetCreator(const UStruct * ColumnType,FColumnWidgetCreator Creator)
```

[Разбор связанной реализации](symbols-0125.md#sym-124581)

<a id="sym-124996"></a>

## UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterParameterMenuCreator

Plugins/Chooser/Source/ChooserEditor/Public/ObjectChooserWidgetFactories.h, строка 59 · prototype

```
UE_API void UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterParameterMenuCreator(const UStruct * ParameterBaseType,FParameterMenuCreator)
```

[Разбор связанной реализации](symbols-0125.md#sym-124582)

<a id="sym-124997"></a>

## UE::ChooserEditor::FObjectChooserWidgetFactories::CreateParametersMenu

Plugins/Chooser/Source/ChooserEditor/Public/ObjectChooserWidgetFactories.h, строка 60 · prototype

```
UE_API void UE::ChooserEditor::FObjectChooserWidgetFactories::CreateParametersMenu(const UStruct * ParameterBaseType,UObject * TransactionObject,const IHasContextClass * ContextOwner,FInstancedStruct * Parameter,FMenuBuilder & MenuBuilder,TFunction<void ()> BindingChanged)
```

[Разбор связанной реализации](symbols-0125.md#sym-124583)

<a id="sym-124998"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::SLATE_BEGIN_ARGS

Plugins/Chooser/Source/ChooserEditor/Public/SPropertyAccessChainWidget.h, строка 23 · function

```
UE::ChooserEditor::SPropertyAccessChainWidget::SLATE_BEGIN_ARGS(SPropertyAccessChainWidget)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-124999"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::SLATE_ARGUMENT

Plugins/Chooser/Source/ChooserEditor/Public/SPropertyAccessChainWidget.h, строка 26 · prototype

```
UE::ChooserEditor::SPropertyAccessChainWidget::SLATE_ARGUMENT(IHasContextClass *,ContextClassOwner)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-125000"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::SLATE_ARGUMENT

Plugins/Chooser/Source/ChooserEditor/Public/SPropertyAccessChainWidget.h, строка 28 · prototype

```
UE::ChooserEditor::SPropertyAccessChainWidget::SLATE_ARGUMENT(FString,BindingColor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

