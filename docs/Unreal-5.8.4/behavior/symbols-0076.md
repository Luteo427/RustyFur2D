# Записи 75001–76000

[По модулям](README.md) · [Предыдущий том](symbols-0075.md) · [Следующий том](symbols-0077.md)

<a id="sym-75001"></a>

## FSequencerTrackFilter_LiveLink::GetIcon

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/Sequencer/LiveLinkSequencerFilters.cpp, строка 63 · function

```
FSlateIcon FSequencerTrackFilter_LiveLink::GetIcon() const
```

AST · строки 63–63

```
63 Возвращает FSlateIconFinder::FindIconForClass(ULiveLinkComponent::StaticClass())
```

<a id="sym-75002"></a>

## FSequencerTrackFilter_LiveLink::GetDefaultToolTipText

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/Sequencer/LiveLinkSequencerFilters.cpp, строка 68 · function

```
FText FSequencerTrackFilter_LiveLink::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_LiveLinkToolTip", "Show only Live Link tracks". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает LOCTEXT("SequencerTrackFilter_LiveLinkToolTip", "Show only Live Link tracks")
```

<a id="sym-75003"></a>

## FSequencerTrackFilter_LiveLink::GetToggleCommand

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/Sequencer/LiveLinkSequencerFilters.cpp, строка 73 · function

```
TSharedPtr<FUICommandInfo> FSequencerTrackFilter_LiveLink::GetToggleCommand() const
```

AST · строки 73–76

```
75 Возвращает FSequencerTrackFilter_LiveLinkFilterCommands::Get().ToggleFilter_LiveLink
```

<a id="sym-75004"></a>

## FSequencerTrackFilter_LiveLink::SupportsSequence

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/Sequencer/LiveLinkSequencerFilters.cpp, строка 78 · function

```
bool FSequencerTrackFilter_LiveLink::SupportsSequence(UMovieSceneSequence * const InSequence) const
```

AST · строки 78–81

```
80 Возвращает IsSequenceTrackSupported<UMovieSceneLiveLinkTrack>(InSequence)
```

<a id="sym-75005"></a>

## ULiveLinkSequencerTrackFilter::AddTrackFilterExtensions

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/Sequencer/LiveLinkSequencerFilters.cpp, строка 92 · function

```
void ULiveLinkSequencerTrackFilter::AddTrackFilterExtensions(ISequencerTrackFilters & InFilterInterface,const TSharedRef<FFilterCategory> & InPreferredCategory,TArray<TSharedRef<FSequencerTrackFilter>> & InOutFilterList) const
```

AST · строки 92–95

```
94 Вызывает InOutFilterList.Add(MakeShared<FSequencerTrackFilter_LiveLink>(InFilterInterface, InPreferredCategory))
```

<a id="sym-75006"></a>

## ULiveLinkSequencerTrackFilter::AddTrackFilterExtensions

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/Sequencer/LiveLinkSequencerFilters.h, строка 15 · prototype

```
void ULiveLinkSequencerTrackFilter::AddTrackFilterExtensions(ISequencerTrackFilters & InFilterInterface,const TSharedRef<FFilterCategory> & InPreferredCategory,TArray<TSharedRef<FSequencerTrackFilter>> & InOutFilterList) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75005)

Комментарий исходника

```
~ Begin USequencerTrackFilterExtension
```

<a id="sym-75007"></a>

## ULiveLinkBlueprintVirtualSubjectFactory::ULiveLinkBlueprintVirtualSubjectFactory

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubjectFactory.cpp, строка 24 · function

```
ULiveLinkBlueprintVirtualSubjectFactory::ULiveLinkBlueprintVirtualSubjectFactory()
```

AST · строки 24–31

```
26 Записывает в SupportedClass значение UBlueprint::StaticClass()
27 Записывает в ParentClass значение ULiveLinkBlueprintVirtualSubject::StaticClass()
29 Записывает в bCreateNew значение true
30 Записывает в bEditAfterNew значение true
```

<a id="sym-75008"></a>

## ULiveLinkBlueprintVirtualSubjectFactory::GetDisplayName

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubjectFactory.cpp, строка 33 · function

```
FText ULiveLinkBlueprintVirtualSubjectFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Blueprint Virtual Subject". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает LOCTEXT("DisplayName", "Blueprint Virtual Subject")
```

<a id="sym-75009"></a>

## ULiveLinkBlueprintVirtualSubjectFactory::ConfigureProperties

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubjectFactory.cpp, строка 38 · function

```
bool ULiveLinkBlueprintVirtualSubjectFactory::ConfigureProperties()
```

AST · строки 38–220

```
40 Операция — class FLiveLinkRoleClassFilter : public IClassViewerFilter { public: FLiveLinkRoleClassFilter() { AllowedChildrenOfClasses.Add(ULiveLinkRole::StaticClass()); DisallowedClassFlags = CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists; }; virtual bool IsClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const UClass* InClass, TSharedRef< class FClassViewerFilterFuncs > InFilterFuncs) override { bool bIsCorrectClass = InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass) != EFilterReturn::Failed; bool bValidClassFlags = !InClass->HasAnyClassFlags(DisallowedClassFlags); if (bIsCorrectClass && bValidClassFlags) { ULiveLinkRole* ClassRole = InClass->GetDefaultObject<ULiveLinkRole>(); UScriptStruct* StaticStruct = ClassRole->GetStaticDataStruct(); UScriptStruct* FrameStruct = ClassRole->GetFrameDataStruct(); return UEdGraphSchema_K2::IsAllowableBlueprintVariableType(StaticStruct) && UEdGraphSchema_K2::IsAllowableBlueprintVariableType(FrameStruct); } return false; }; virtual bool IsUnloadedClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const TSharedRef< const class IUnloadedBlueprintData > InUnloadedClassData, TSharedRef< class FClassViewerFilterFuncs > InFilterFuncs) override { return false; }; private: /** All children of these classes will be included unless filtered out by another setting. */ TSet< const UClass* > AllowedChildrenOfClasses; /** Disallowed class flags. */ EClassFlags DisallowedClassFlags; }
77 Операция — class FVirtualSubjectFactoryUI : public TSharedFromThis<FVirtualSubjectFactoryUI> { public: FReply OnCreate() { check(ResultRole); if (PickerWindow.IsValid()) { PickerWindow->RequestDestroyWindow(); } return FReply::Handled(); } FReply OnCancel() { ResultRole = nullptr; if (PickerWindow.IsValid()) { PickerWindow->RequestDestroyWindow(); } return FReply::Handled(); } bool IsRoleSelected() const { return ResultRole != nullptr; } void OnPickedRole(UClass* ChosenRole) { ResultRole = ChosenRole; StructPickerAnchor->SetIsOpen(false); } FText OnGetComboTextValue() const { return ResultRole ? FText::AsCultureInvariant(ResultRole->GetName()) : LOCTEXT("None", "None"); } TSharedRef<SWidget> GenerateClassPicker() { FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer"); // Fill in options FClassViewerInitializationOptions Options; Options.Mode = EClassViewerMode::ClassPicker; Options.ClassFilters.Add(MakeShared<FLiveLinkRoleClassFilter>()); return SNew(SBox) .WidthOverride(330) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .MaxHeight(500) [ SNew(SBorder) .Padding(4) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ ClassViewerModule.CreateClassViewer(Options, FOnClassPicked::CreateSP(this, &FVirtualSubjectFactoryUI::OnPickedRole)) ] ] ]; } TSubclassOf<ULiveLinkRole> OpenRoleSelector() { FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("StructViewer"); ResultRole = nullptr; // Fill in options FClassViewerInitializationOptions Options; Options.Mode = EClassViewerMode::ClassPicker; Options.ClassFilters.Add(MakeShared<FLiveLinkRoleClassFilter>()); PickerWindow = SNew(SWindow) .Title(LOCTEXT("PickerTitle", "Select Role")) .ClientSize(FVector2D(350, 100)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(10) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(StructPickerAnchor, SComboButton) .ContentPadding(FMargin(2, 2, 2, 1)) .MenuPlacement(MenuPlacement_BelowAnchor) .ButtonContent() [ SNew(STextBlock) .Text(this, &FVirtualSubjectFactoryUI::OnGetComboTextValue) ] .OnGetMenuContent(this, &FVirtualSubjectFactoryUI::GenerateClassPicker) ] + SVerticalBox::Slot() .HAlign(HAlign_Right) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("OK", "OK")) .IsEnabled(this, &FVirtualSubjectFactoryUI::IsRoleSelected) .OnClicked(this, &FVirtualSubjectFactoryUI::OnCreate) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &FVirtualSubjectFactoryUI::OnCancel) ] ] ] ]; GEditor->EditorAddModalWindow(PickerWindow.ToSharedRef()); PickerWindow.Reset(); return ResultRole; } private: TSharedPtr<SWindow> PickerWindow; TSharedPtr<SComboButton> StructPickerAnchor; TSubclassOf<ULiveLinkRole> ResultRole = nullptr; }
216 Объявляет — TSharedRef<FVirtualSubjectFactoryUI> RoleSelector = MakeShared<FVirtualSubjectFactoryUI>();
217 Записывает в Role значение RoleSelector->OpenRoleSelector()
219 Возвращает Role != nullptr
```

<a id="sym-75010"></a>

## ULiveLinkBlueprintVirtualSubjectFactory::ConfigureProperties::FLiveLinkRoleClassFilter::FLiveLinkRoleClassFilter

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubjectFactory.cpp, строка 43 · function

```
ULiveLinkBlueprintVirtualSubjectFactory::ConfigureProperties::FLiveLinkRoleClassFilter::FLiveLinkRoleClassFilter()
```

AST · строки 43–47

```
45 Вызывает AllowedChildrenOfClasses.Add(ULiveLinkRole::StaticClass())
46 Записывает в DisallowedClassFlags значение CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists
```

<a id="sym-75011"></a>

## ULiveLinkBlueprintVirtualSubjectFactory::ConfigureProperties::FLiveLinkRoleClassFilter::IsClassAllowed

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubjectFactory.cpp, строка 49 · function

```
bool ULiveLinkBlueprintVirtualSubjectFactory::ConfigureProperties::FLiveLinkRoleClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<class FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 49–62

```
51 Объявляет — bool bIsCorrectClass = InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass) != EFilterReturn::Failed;
52 Объявляет — bool bValidClassFlags = !InClass->HasAnyClassFlags(DisallowedClassFlags);
54 Если (bIsCorrectClass && bValidClassFlags)
56   Объявляет — ULiveLinkRole* ClassRole = InClass->GetDefaultObject<ULiveLinkRole>();
57   Объявляет — UScriptStruct* StaticStruct = ClassRole->GetStaticDataStruct();
58   Объявляет — UScriptStruct* FrameStruct = ClassRole->GetFrameDataStruct();
59   Возвращает UEdGraphSchema_K2::IsAllowableBlueprintVariableType(StaticStruct) && UEdGraphSchema_K2::IsAllowableBlueprintVariableType(FrameStruct)
61 Возвращает false
```

<a id="sym-75012"></a>

## ULiveLinkBlueprintVirtualSubjectFactory::ConfigureProperties::FLiveLinkRoleClassFilter::IsUnloadedClassAllowed

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubjectFactory.cpp, строка 64 · function

```
bool ULiveLinkBlueprintVirtualSubjectFactory::ConfigureProperties::FLiveLinkRoleClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const class IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<class FClassViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 64–67

```
66 Возвращает false
```

<a id="sym-75013"></a>

## ULiveLinkBlueprintVirtualSubjectFactory::ConfigureProperties::FVirtualSubjectFactoryUI::OnCreate

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubjectFactory.cpp, строка 80 · function

```
FReply ULiveLinkBlueprintVirtualSubjectFactory::ConfigureProperties::FVirtualSubjectFactoryUI::OnCreate()
```

AST · строки 80–88

```
82 Вызывает check(ResultRole)
83 Если (PickerWindow.IsValid())
85   Вызывает PickerWindow->RequestDestroyWindow()
87 Возвращает FReply::Handled()
```

<a id="sym-75014"></a>

## ULiveLinkBlueprintVirtualSubjectFactory::ConfigureProperties::FVirtualSubjectFactoryUI::OnCancel

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubjectFactory.cpp, строка 90 · function

```
FReply ULiveLinkBlueprintVirtualSubjectFactory::ConfigureProperties::FVirtualSubjectFactoryUI::OnCancel()
```

AST · строки 90–98

```
92 Записывает в ResultRole значение nullptr
93 Если (PickerWindow.IsValid())
95   Вызывает PickerWindow->RequestDestroyWindow()
97 Возвращает FReply::Handled()
```

<a id="sym-75015"></a>

## ULiveLinkBlueprintVirtualSubjectFactory::ConfigureProperties::FVirtualSubjectFactoryUI::IsRoleSelected

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubjectFactory.cpp, строка 100 · function

```
bool ULiveLinkBlueprintVirtualSubjectFactory::ConfigureProperties::FVirtualSubjectFactoryUI::IsRoleSelected() const
```

Результат определяет оператор != для левого операнда ResultRole и правого операнда nullptr.

AST · строки 100–103

```
102 Возвращает ResultRole != nullptr
```

<a id="sym-75016"></a>

## ULiveLinkBlueprintVirtualSubjectFactory::ConfigureProperties::FVirtualSubjectFactoryUI::OnPickedRole

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubjectFactory.cpp, строка 105 · function

```
void ULiveLinkBlueprintVirtualSubjectFactory::ConfigureProperties::FVirtualSubjectFactoryUI::OnPickedRole(UClass * ChosenRole)
```

AST · строки 105–109

```
107 Записывает в ResultRole значение ChosenRole
108 Вызывает StructPickerAnchor->SetIsOpen(false)
```

<a id="sym-75017"></a>

## ULiveLinkBlueprintVirtualSubjectFactory::ConfigureProperties::FVirtualSubjectFactoryUI::OnGetComboTextValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubjectFactory.cpp, строка 111 · function

```
FText ULiveLinkBlueprintVirtualSubjectFactory::ConfigureProperties::FVirtualSubjectFactoryUI::OnGetComboTextValue() const
```

AST · строки 111–116

```
113 Возвращает ResultRole ? FText::AsCultureInvariant(ResultRole->GetName()) : LOCTEXT("None", "None")
```

<a id="sym-75018"></a>

## ULiveLinkBlueprintVirtualSubjectFactory::ConfigureProperties::FVirtualSubjectFactoryUI::GenerateClassPicker

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubjectFactory.cpp, строка 118 · function

```
TSharedRef<SWidget> ULiveLinkBlueprintVirtualSubjectFactory::ConfigureProperties::FVirtualSubjectFactoryUI::GenerateClassPicker()
```

AST · строки 118–144

```
120 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
123 Объявляет — FClassViewerInitializationOptions Options;
124 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
125 Вызывает Options.ClassFilters.Add(MakeShared<FLiveLinkRoleClassFilter>())
127 Возвращает SNew(SBox) .WidthOverride(330) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .MaxHeight(500) [ SNew(SBorder) .Padding(4) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ ClassViewerModule.CreateClassViewer(Options, FOnClassPicked::CreateSP(this, &FVirtualSubjectFactoryUI::OnPickedRole)) ] ] ]
```

<a id="sym-75019"></a>

## ULiveLinkBlueprintVirtualSubjectFactory::ConfigureProperties::FVirtualSubjectFactoryUI::OpenRoleSelector

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubjectFactory.cpp, строка 146 · function

```
TSubclassOf<ULiveLinkRole> ULiveLinkBlueprintVirtualSubjectFactory::ConfigureProperties::FVirtualSubjectFactoryUI::OpenRoleSelector()
```

AST · строки 146–208

```
148 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("StructViewer");
149 Записывает в ResultRole значение nullptr
152 Объявляет — FClassViewerInitializationOptions Options;
153 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
154 Вызывает Options.ClassFilters.Add(MakeShared<FLiveLinkRoleClassFilter>())
156 Записывает в PickerWindow значение SNew(SWindow) .Title(LOCTEXT("PickerTitle", "Select Role")) .ClientSize(FVector2D(350, 100)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(10) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(StructPickerAnchor, SComboButton) .ContentPadding(FMargin(2, 2, 2, 1)) .MenuPlacement(MenuPlacement_BelowAnchor) .ButtonContent() [ SNew(STextBlock) .Text(this, &FVirtualSubjectFactoryUI::OnGetComboTextValue) ] .OnGetMenuContent(this, &FVirtualSubjectFactoryUI::GenerateClassPicker) ] + SVerticalBox::Slot() .HAlign(HAlign_Right) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("OK", "OK")) .IsEnabled(this, &FVirtualSubjectFactoryUI::IsRoleSelected) .OnClicked(this, &FVirtualSubjectFactoryUI::OnCreate) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &FVirtualSubjectFactoryUI::OnCancel) ] ] ] ]
204 Вызывает GEditor->EditorAddModalWindow(PickerWindow.ToSharedRef())
205 Вызывает PickerWindow.Reset()
207 Возвращает ResultRole
```

<a id="sym-75020"></a>

## ULiveLinkBlueprintVirtualSubjectFactory::FactoryCreateNew

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubjectFactory.cpp, строка 222 · function

```
UObject * ULiveLinkBlueprintVirtualSubjectFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

AST · строки 222–239

```
224 Объявляет — UBlueprint* VirtualSubject = nullptr;
225 Если (Role && ensure(SupportedClass == Class))
227   Вызывает ensure(0 != (RF_Public & Flags))
228   Записывает в VirtualSubject значение FKismetEditorUtilities::CreateBlueprint(ParentClass, InParent, Name, BlueprintType, UBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass(), CallingContext)
229   Если (TSubclassOf<UObject> GeneratedClass = VirtualSubject->GeneratedClass)
231     Если (ULiveLinkBlueprintVirtualSubject* DefaultSubject = GeneratedClass->GetDefaultObject<ULiveLinkBlueprintVirtualSubject>())
233       Записывает в DefaultSubject->Role значение Role
236   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(VirtualSubject)
238 Возвращает VirtualSubject
```

<a id="sym-75021"></a>

## ULiveLinkBlueprintVirtualSubjectFactory::ShouldShowInNewMenu

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubjectFactory.cpp, строка 241 · function

```
bool ULiveLinkBlueprintVirtualSubjectFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 241–244

```
243 Возвращает true
```

<a id="sym-75022"></a>

## ULiveLinkBlueprintVirtualSubjectFactory::GetMenuCategories

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubjectFactory.cpp, строка 246 · function

```
uint32 ULiveLinkBlueprintVirtualSubjectFactory::GetMenuCategories() const
```

AST · строки 246–250

```
248 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
249 Возвращает AssetTools.FindAdvancedAssetCategory("VirtualProduction")
```

<a id="sym-75023"></a>

## ULiveLinkBlueprintVirtualSubjectFactory::GetAssetMenuPathsForCategory

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubjectFactory.cpp, строка 252 · function

```
TArray<FAssetCategoryPath> ULiveLinkBlueprintVirtualSubjectFactory::GetAssetMenuPathsForCategory(FName InCategory) const
```

AST · строки 252–259

```
254 Если (ParentClass)
256   Возвращает GetAssetMenuPaths(ParentClass, InCategory)
258 Возвращает Super::GetAssetMenuPathsForCategory(InCategory)
```

<a id="sym-75024"></a>

## SLiveLinkClientPanelToolbar::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelToolbar.h, строка 26 · function

```
SLiveLinkClientPanelToolbar::SLATE_BEGIN_ARGS(SLiveLinkClientPanelToolbar)
```

AST · строки 26–30

```
27 Инициализирует — : _SourceButtonAlignment(HAlign_Fill) , _ShowPresetPicker(true) , _ShowSettings(true)
30 Пустое тело функции.
```

<a id="sym-75025"></a>

## SLiveLinkClientPanelToolbar::SLATE_ARGUMENT

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelToolbar.h, строка 33 · prototype

```
SLiveLinkClientPanelToolbar::SLATE_ARGUMENT(EHorizontalAlignment,SourceButtonAlignment)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Horizontal alignment of the add source button.
```

<a id="sym-75026"></a>

## SLiveLinkClientPanelToolbar::OnPresetGeneratePresetsMenu

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelToolbar.h, строка 54 · prototype

```
TSharedRef<SWidget> SLiveLinkClientPanelToolbar::OnPresetGeneratePresetsMenu()
```

[Разбор связанной реализации](symbols-0075.md#sym-74601)

Комментарий исходника

```
Generates the preset combo button content.
```

<a id="sym-75027"></a>

## SLiveLinkClientPanelToolbar::OnSaveAsPreset

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelToolbar.h, строка 57 · prototype

```
void SLiveLinkClientPanelToolbar::OnSaveAsPreset()
```

[Разбор связанной реализации](symbols-0075.md#sym-74604)

Комментарий исходника

```
Handles saving a preset to disk.
```

<a id="sym-75028"></a>

## SLiveLinkClientPanelToolbar::OnSavePreset

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelToolbar.h, строка 60 · prototype

```
FReply SLiveLinkClientPanelToolbar::OnSavePreset()
```

[Разбор связанной реализации](symbols-0075.md#sym-74607)

Комментарий исходника

```
Saves the current preset, or falls back to Save As if none has been loaded.
```

<a id="sym-75029"></a>

## SLiveLinkClientPanelToolbar::OnImportPreset

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelToolbar.h, строка 63 · prototype

```
void SLiveLinkClientPanelToolbar::OnImportPreset(const FAssetData & InPreset)
```

[Разбор связанной реализации](symbols-0075.md#sym-74605)

Комментарий исходника

```
Handles importing a preset from disk.
```

<a id="sym-75030"></a>

## SLiveLinkClientPanelToolbar::OnRevertChanges

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelToolbar.h, строка 66 · prototype

```
FReply SLiveLinkClientPanelToolbar::OnRevertChanges()
```

[Разбор связанной реализации](symbols-0075.md#sym-74608)

Комментарий исходника

```
Handles reverting changes to a preset.
```

<a id="sym-75031"></a>

## SLiveLinkClientPanelToolbar::HasLoadedLiveLinkPreset

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelToolbar.h, строка 69 · prototype

```
bool SLiveLinkClientPanelToolbar::HasLoadedLiveLinkPreset() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74609)

Комментарий исходника

```
Indicates if a preset has been loaded, used to check if we can revert a preset to its original state.
```

<a id="sym-75032"></a>

## UE::LiveLink::CreateSourcesDetailsView

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 48 · prototype

```
TSharedPtr<IDetailsView> UE_API UE::LiveLink::CreateSourcesDetailsView(const TSharedPtr<FLiveLinkSourcesView> & InSourcesView,const TAttribute<bool> & bInReadOnly)
```

[Разбор связанной реализации](symbols-0075.md#sym-74631)

<a id="sym-75033"></a>

## UE::LiveLink::CreateSourcesDetailsView

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 49 · prototype

```
TSharedPtr<IDetailsView> UE_API UE::LiveLink::CreateSourcesDetailsView(FOnFinishedChangingProperties InChangedPropertiesDelegate,const TAttribute<bool> & bInReadOnly)
```

[Разбор связанной реализации](symbols-0075.md#sym-74633)

<a id="sym-75034"></a>

## UE::LiveLink::CreateSubjectsDetailsView

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 50 · prototype

```
TSharedPtr<SLiveLinkDataView> UE_API UE::LiveLink::CreateSubjectsDetailsView(FLiveLinkClient * InLiveLinkClient,const TAttribute<bool> & bInReadOnly)
```

[Разбор связанной реализации](symbols-0075.md#sym-74635)

<a id="sym-75035"></a>

## UE::LiveLink::CreateDevicesDetailsView

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 51 · prototype

```
TSharedPtr<IDetailsView> UE_API UE::LiveLink::CreateDevicesDetailsView(FOnFinishedChangingProperties OnFinishedChangingProperties,const TAttribute<bool> & bInReadOnly)
```

[Разбор связанной реализации](symbols-0075.md#sym-74636)

<a id="sym-75036"></a>

## FLiveLinkSubjectUIEntry::FLiveLinkSubjectUIEntry

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 67 · prototype

```
FLiveLinkSubjectUIEntry::FLiveLinkSubjectUIEntry(const FLiveLinkSubjectKey & InSubjectKey,FLiveLinkClient * InClient,bool bIsSource=false)
```

[Разбор связанной реализации](symbols-0075.md#sym-74654)

<a id="sym-75037"></a>

## FLiveLinkSubjectUIEntry::FLiveLinkSubjectUIEntry

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 68 · prototype

```
FLiveLinkSubjectUIEntry::FLiveLinkSubjectUIEntry(FLiveLinkClient * InClient,ELiveLinkEntryType InType)
```

[Разбор связанной реализации](symbols-0075.md#sym-74655)

<a id="sym-75038"></a>

## FLiveLinkSubjectUIEntry::IsSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 86 · prototype

```
bool FLiveLinkSubjectUIEntry::IsSubject() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74656)

Комментарий исходника

```
Whether the subject entry is a subject
```

<a id="sym-75039"></a>

## FLiveLinkSubjectUIEntry::IsSource

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 88 · prototype

```
bool FLiveLinkSubjectUIEntry::IsSource() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74657)

Комментарий исходника

```
Whether the subject entry is a source
```

<a id="sym-75040"></a>

## FLiveLinkSubjectUIEntry::IsDevice

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 90 · prototype

```
bool FLiveLinkSubjectUIEntry::IsDevice() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74658)

Комментарий исходника

```
Whether this entry is a device.
```

<a id="sym-75041"></a>

## FLiveLinkSubjectUIEntry::IsVirtualSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 92 · prototype

```
bool FLiveLinkSubjectUIEntry::IsVirtualSubject() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74659)

Комментарий исходника

```
Whether the subject is virtual
```

<a id="sym-75042"></a>

## FLiveLinkSubjectUIEntry::GetSettings

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 94 · prototype

```
UObject * FLiveLinkSubjectUIEntry::GetSettings() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74660)

Комментарий исходника

```
Get the subject or source settings
```

<a id="sym-75043"></a>

## FLiveLinkSubjectUIEntry::IsSubjectEnabled

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 96 · prototype

```
bool FLiveLinkSubjectUIEntry::IsSubjectEnabled() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74661)

Комментарий исходника

```
Whether the subject is enabled
```

<a id="sym-75044"></a>

## FLiveLinkSubjectUIEntry::IsSubjectValid

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 98 · prototype

```
bool FLiveLinkSubjectUIEntry::IsSubjectValid() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74662)

Комментарий исходника

```
Whether the subject is valid
```

<a id="sym-75045"></a>

## FLiveLinkSubjectUIEntry::IsPlaybackSource

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 100 · prototype

```
bool FLiveLinkSubjectUIEntry::IsPlaybackSource() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74663)

Комментарий исходника

```
Whether the entry is a playback source.
```

<a id="sym-75046"></a>

## FLiveLinkSubjectUIEntry::SetSubjectEnabled

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 102 · prototype

```
void FLiveLinkSubjectUIEntry::SetSubjectEnabled(bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0075.md#sym-74664)

Комментарий исходника

```
Enable or disable a subject
```

<a id="sym-75047"></a>

## FLiveLinkSubjectUIEntry::GetItemText

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 104 · prototype

```
FText FLiveLinkSubjectUIEntry::GetItemText() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74665)

Комментарий исходника

```
Get a textual representation of the ui entry
```

<a id="sym-75048"></a>

## FLiveLinkSubjectUIEntry::GetMachineName

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 106 · prototype

```
FText FLiveLinkSubjectUIEntry::GetMachineName() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74666)

Комментарий исходника

```
Get the name of the machine that hosts this source or device.
```

<a id="sym-75049"></a>

## FLiveLinkSubjectUIEntry::GetItemRole

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 108 · prototype

```
TSubclassOf<ULiveLinkRole> FLiveLinkSubjectUIEntry::GetItemRole() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74667)

Комментарий исходника

```
Get the livelink role of this entry
```

<a id="sym-75050"></a>

## FLiveLinkSubjectUIEntry::GetItemTranslatedRole

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 110 · prototype

```
TSubclassOf<ULiveLinkRole> FLiveLinkSubjectUIEntry::GetItemTranslatedRole() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74668)

Комментарий исходника

```
Get the translated role for this subject (if translating rebroadcast subjects).
```

<a id="sym-75051"></a>

## FLiveLinkSubjectUIEntry::RemoveFromClient

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 112 · prototype

```
void FLiveLinkSubjectUIEntry::RemoveFromClient() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74669)

Комментарий исходника

```
Remove the subject or source from the livelink client
```

<a id="sym-75052"></a>

## FLiveLinkSubjectUIEntry::PauseSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 114 · prototype

```
void FLiveLinkSubjectUIEntry::PauseSubject()
```

[Разбор связанной реализации](symbols-0075.md#sym-74670)

Комментарий исходника

```
Pause or unpause a subject if it's already paused
```

<a id="sym-75053"></a>

## FLiveLinkSubjectUIEntry::IsPaused

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 116 · prototype

```
bool FLiveLinkSubjectUIEntry::IsPaused() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74671)

Комментарий исходника

```
Returns whether a subject is currently paused.
```

<a id="sym-75054"></a>

## FLiveLinkSubjectUIEntry::GetFilterText

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 118 · prototype

```
void FLiveLinkSubjectUIEntry::GetFilterText(TArray<FString> & OutStrings) const
```

[Разбор связанной реализации](symbols-0075.md#sym-74672)

Комментарий исходника

```
Get item string representation for filtering.
```

<a id="sym-75055"></a>

## FLiveLinkSourceUIEntry::FLiveLinkSourceUIEntry

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 131 · function

```
FLiveLinkSourceUIEntry::FLiveLinkSourceUIEntry(FGuid InEntryGuid,FLiveLinkClient * InClient)
```

AST · строки 131–134

```
132 Инициализирует — : EntryGuid(InEntryGuid) , Client(InClient)
134 Пустое тело функции.
```

<a id="sym-75056"></a>

## FLiveLinkSourceUIEntry::GetGuid

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 137 · prototype

```
FGuid FLiveLinkSourceUIEntry::GetGuid() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74646)

Комментарий исходника

```
Get the guid of the source
```

<a id="sym-75057"></a>

## FLiveLinkSourceUIEntry::GetSourceType

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 139 · prototype

```
FText FLiveLinkSourceUIEntry::GetSourceType() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74647)

Комментарий исходника

```
Get the type of the source
```

<a id="sym-75058"></a>

## FLiveLinkSourceUIEntry::GetMachineName

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 141 · prototype

```
FText FLiveLinkSourceUIEntry::GetMachineName() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74648)

Комментарий исходника

```
Get the machine name of the source
```

<a id="sym-75059"></a>

## FLiveLinkSourceUIEntry::GetStatus

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 143 · prototype

```
FText FLiveLinkSourceUIEntry::GetStatus() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74649)

Комментарий исходника

```
Get the source's status
```

<a id="sym-75060"></a>

## FLiveLinkSourceUIEntry::GetSourceSettings

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 145 · prototype

```
ULiveLinkSourceSettings * FLiveLinkSourceUIEntry::GetSourceSettings() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74650)

Комментарий исходника

```
Get the source's settings
```

<a id="sym-75061"></a>

## FLiveLinkSourceUIEntry::RemoveFromClient

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 147 · prototype

```
void FLiveLinkSourceUIEntry::RemoveFromClient() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74651)

Комментарий исходника

```
Remove the source from the client
```

<a id="sym-75062"></a>

## FLiveLinkSourceUIEntry::GetDisplayName

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 149 · prototype

```
FText FLiveLinkSourceUIEntry::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74652)

Комментарий исходника

```
Get the display name of the source
```

<a id="sym-75063"></a>

## FLiveLinkSourceUIEntry::GetToolTip

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 151 · prototype

```
FText FLiveLinkSourceUIEntry::GetToolTip() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74653)

Комментарий исходника

```
Get the tooltip of the source
```

<a id="sym-75064"></a>

## FLiveLinkSourceUIEntry::GetFilterText

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 153 · function

```
void FLiveLinkSourceUIEntry::GetFilterText(TArray<FString> & OutStrings) const
```

AST · строки 153–157

```
155 Вызывает OutStrings.Add(GetDisplayName().ToString())
156 Вызывает OutStrings.Add(GetSourceType().ToString())
```

<a id="sym-75065"></a>

## UE::LiveLink::SLiveLinkListView::OnKeyDown

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 177 · function

```
FReply UE::LiveLink::SLiveLinkListView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 177–209

```
179 Если (InKeyEvent.GetKey() == EKeys::Delete || InKeyEvent.GetKey() == EKeys::BackSpace)
181   Если (!bReadOnly.Get())
183     Объявляет — TArray<ListElementType> SelectedItem = ListType::GetSelectedItems();
184     Перебор — for (ListElementType Item : SelectedItem)
186       Вызывает Item->RemoveFromClient()
190   Возвращает FReply::Handled()
192 Иначе
192   Если (InKeyEvent.GetModifierKeys().IsControlDown() && InKeyEvent.GetKey() == EKeys::A)
195     Перебор — for (const ListElementType& Element: SListView<ListElementType>::GetItems())
197       Вызывает ListType::SetItemSelection(Element, true)
200     Возвращает FReply::Handled()
202   Иначе
202     Если (InKeyEvent.GetKey() == EKeys::Escape)
204       Вызывает ListType::ClearSelection()
205       Возвращает FReply::Handled()
208 Возвращает FReply::Unhandled()
```

<a id="sym-75066"></a>

## SLiveLinkSourceListView::Construct

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 219 · function

```
void SLiveLinkSourceListView::Construct(const FArguments & InArgs,TAttribute<bool> bInReadOnly)
```

AST · строки 219–224

```
221 Записывает в bReadOnly значение bInReadOnly
223 Вызывает UE::LiveLink::SLiveLinkListView<SListView<FLiveLinkSourceUIEntryPtr>, FLiveLinkSourceUIEntryPtr>::Construct(InArgs)
```

<a id="sym-75067"></a>

## SLiveLinkSubjectsTreeView::Construct

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 230 · function

```
void SLiveLinkSubjectsTreeView::Construct(const FArguments & InArgs,TAttribute<bool> bInReadOnly)
```

AST · строки 230–234

```
232 Записывает в bReadOnly значение bInReadOnly
233 Вызывает UE::LiveLink::SLiveLinkListView<STreeView<FLiveLinkSubjectUIEntryPtr>, FLiveLinkSubjectUIEntryPtr>::Construct(InArgs)
```

<a id="sym-75068"></a>

## FLiveLinkSubjectsView::DECLARE_DELEGATE_TwoParams

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 240 · prototype

```
FLiveLinkSubjectsView::DECLARE_DELEGATE_TwoParams(FOnSubjectSelectionChanged,FLiveLinkSubjectUIEntryPtr,ESelectInfo::Type)
```

Явное объявление · строки 240–240

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSubjectSelectionChanged,FLiveLinkSubjectUIEntryPtr,ESelectInfo::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-75069"></a>

## FLiveLinkSubjectsView::FLiveLinkSubjectsView

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 251 · prototype

```
UE_API FLiveLinkSubjectsView::FLiveLinkSubjectsView(FOnSubjectSelectionChanged InOnSubjectSelectionChanged,const TSharedPtr<FUICommandList> & InCommandList,TAttribute<bool> bInReadOnly)
```

[Разбор связанной реализации](symbols-0075.md#sym-74709)

<a id="sym-75070"></a>

## FLiveLinkSubjectsView::FLiveLinkSubjectsView

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 253 · prototype

```
UE_API FLiveLinkSubjectsView::FLiveLinkSubjectsView(FOnSubjectSelectionChanged InOnSubjectSelectionChanged,const TSharedPtr<FUICommandList> & InCommandList,const FSubjectsViewArgs & InArgs)
```

[Разбор связанной реализации](symbols-0075.md#sym-74710)

<a id="sym-75071"></a>

## FLiveLinkSubjectsView::MakeTreeRowWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 256 · prototype

```
UE_API TSharedRef<ITableRow> FLiveLinkSubjectsView::MakeTreeRowWidget(FLiveLinkSubjectUIEntryPtr InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0075.md#sym-74713)

Комментарий исходника

```
Helper functions for building the subject tree UI
```

<a id="sym-75072"></a>

## FLiveLinkSubjectsView::GetChildrenForInfo

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 258 · prototype

```
UE_API void FLiveLinkSubjectsView::GetChildrenForInfo(FLiveLinkSubjectUIEntryPtr InInfo,TArray<FLiveLinkSubjectUIEntryPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-0075.md#sym-74714)

Комментарий исходника

```
Get a subjectsview's children
```

<a id="sym-75073"></a>

## FLiveLinkSubjectsView::OnSubjectSelectionChanged

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 260 · prototype

```
UE_API void FLiveLinkSubjectsView::OnSubjectSelectionChanged(FLiveLinkSubjectUIEntryPtr SubjectEntry,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0075.md#sym-74711)

Комментарий исходника

```
Handle subject selection changed
```

<a id="sym-75074"></a>

## FLiveLinkSubjectsView::OnOpenVirtualSubjectContextMenu

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 262 · prototype

```
UE_API TSharedPtr<SWidget> FLiveLinkSubjectsView::OnOpenVirtualSubjectContextMenu(TSharedPtr<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0075.md#sym-74715)

Комментарий исходника

```
Handler for the subject tree context menu opening
```

<a id="sym-75075"></a>

## FLiveLinkSubjectsView::CanRemoveSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 264 · prototype

```
UE_API bool FLiveLinkSubjectsView::CanRemoveSubject() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74716)

Комментарий исходника

```
Return whether a subject can be removed
```

<a id="sym-75076"></a>

## FLiveLinkSubjectsView::RefreshSubjects

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 266 · prototype

```
UE_API void FLiveLinkSubjectsView::RefreshSubjects()
```

[Разбор связанной реализации](symbols-0075.md#sym-74720)

Комментарий исходника

```
Refresh the list of subjects using the livelink client.
```

<a id="sym-75077"></a>

## FLiveLinkSubjectsView::CanPauseSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 268 · prototype

```
UE_API bool FLiveLinkSubjectsView::CanPauseSubject() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74727)

Комментарий исходника

```
Return whether a subject can be paused
```

<a id="sym-75078"></a>

## FLiveLinkSubjectsView::HandlePauseSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 270 · prototype

```
UE_API void FLiveLinkSubjectsView::HandlePauseSubject()
```

[Разбор связанной реализации](symbols-0075.md#sym-74728)

Комментарий исходника

```
Pauses/Unpauses a subject
```

<a id="sym-75079"></a>

## FLiveLinkSubjectsView::GetWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 272 · prototype

```
UE_API TSharedRef<SWidget> FLiveLinkSubjectsView::GetWidget()
```

[Разбор связанной реализации](symbols-0075.md#sym-74729)

Комментарий исходника

```
Get the subjects list widget
```

<a id="sym-75080"></a>

## FLiveLinkSubjectsView::SaveSelection

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 287 · prototype

```
void FLiveLinkSubjectsView::SaveSelection(TArray<FSavedSelection> & OutSavedSelection) const
```

[Разбор связанной реализации](symbols-0075.md#sym-74724)

Комментарий исходника

```
Saves the current tree view selection into OutSavedSelection.
```

<a id="sym-75081"></a>

## FLiveLinkSubjectsView::RestoreSelection

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 289 · prototype

```
void FLiveLinkSubjectsView::RestoreSelection(const TArray<FSavedSelection> & InSavedSelection)
```

[Разбор связанной реализации](symbols-0075.md#sym-74725)

Комментарий исходника

```
Restores a previously saved selection by matching entries in the rebuilt tree.
```

<a id="sym-75082"></a>

## FLiveLinkSubjectsView::RestoreSelectionForItem

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 291 · prototype

```
void FLiveLinkSubjectsView::RestoreSelectionForItem(const FLiveLinkSubjectUIEntryPtr & Item,const TArray<FSavedSelection> & InSavedSelection)
```

[Разбор связанной реализации](symbols-0075.md#sym-74726)

Комментарий исходника

```
Selects Item if it matches any entry in InSavedSelection.
```

<a id="sym-75083"></a>

## FLiveLinkSubjectsView::CreateCombinedTreeView

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 293 · prototype

```
void FLiveLinkSubjectsView::CreateCombinedTreeView(const TSharedPtr<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0075.md#sym-74731)

<a id="sym-75084"></a>

## FLiveLinkSubjectsView::GetPauseSubjectLabel

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 295 · prototype

```
FText FLiveLinkSubjectsView::GetPauseSubjectLabel() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74732)

Комментарий исходника

```
Get the label for the pause subject context menu entry.
```

<a id="sym-75085"></a>

## FLiveLinkSubjectsView::GetPauseSubjectToolTip

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 297 · prototype

```
FText FLiveLinkSubjectsView::GetPauseSubjectToolTip() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74733)

Комментарий исходника

```
Get the tooltip for the pause subject context menu entry.
```

<a id="sym-75086"></a>

## FLiveLinkSubjectsView::IsSelectedSubjectPaused

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 299 · prototype

```
bool FLiveLinkSubjectsView::IsSelectedSubjectPaused() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74734)

Комментарий исходника

```
Returns whether the selected subject is paused.
```

<a id="sym-75087"></a>

## FLiveLinkSubjectsView::CanRemoveDevice

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 301 · prototype

```
bool FLiveLinkSubjectsView::CanRemoveDevice() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74717)

Комментарий исходника

```
Returns whether a device can be removed.
```

<a id="sym-75088"></a>

## FLiveLinkSubjectsView::CanRemoveSource

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 303 · prototype

```
bool FLiveLinkSubjectsView::CanRemoveSource() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74718)

Комментарий исходника

```
Returns whether a source can be removed.
```

<a id="sym-75089"></a>

## FLiveLinkSubjectsView::HasAnySources

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 305 · prototype

```
bool FLiveLinkSubjectsView::HasAnySources() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74719)

Комментарий исходника

```
Returns whether there are any sources in the list.
```

<a id="sym-75090"></a>

## FLiveLinkSubjectsView::OnCombinedListOpenContextMenu

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 307 · prototype

```
TSharedPtr<SWidget> FLiveLinkSubjectsView::OnCombinedListOpenContextMenu(TSharedPtr<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0075.md#sym-74712)

Комментарий исходника

```
Opens a context menu with options relevant to the selected items.
```

<a id="sym-75091"></a>

## FLiveLinkSubjectsView::OnGenerateAddMenuEntries

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 309 · prototype

```
TSharedRef<SWidget> FLiveLinkSubjectsView::OnGenerateAddMenuEntries()
```

[Разбор связанной реализации](symbols-0075.md#sym-74735)

Комментарий исходника

```
Populates entries for the Add combo button.
```

<a id="sym-75092"></a>

## FLiveLinkSubjectsView::InitializeFilters

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 311 · prototype

```
void FLiveLinkSubjectsView::InitializeFilters()
```

[Разбор связанной реализации](symbols-0075.md#sym-74737)

Комментарий исходника

```
Initialize default filters for the list view.
```

<a id="sym-75093"></a>

## FLiveLinkSubjectsView::OnFilterChanged

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 313 · prototype

```
void FLiveLinkSubjectsView::OnFilterChanged()
```

[Разбор связанной реализации](symbols-0075.md#sym-74741)

Комментарий исходника

```
Triggers a refresh of the filtered elements when the filter changes.
```

<a id="sym-75094"></a>

## FLiveLinkSourcesView::DECLARE_DELEGATE_TwoParams

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 341 · prototype

```
FLiveLinkSourcesView::DECLARE_DELEGATE_TwoParams(FOnSourceSelectionChanged,FLiveLinkSourceUIEntryPtr,ESelectInfo::Type)
```

Явное объявление · строки 341–341

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSourceSelectionChanged,FLiveLinkSourceUIEntryPtr,ESelectInfo::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-75095"></a>

## FLiveLinkSourcesView::FLiveLinkSourcesView

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 343 · prototype

```
FLiveLinkSourcesView::FLiveLinkSourcesView(FLiveLinkClient * InLiveLinkClient,TSharedPtr<FUICommandList> InCommandList,TAttribute<bool> bInReadOnly,FOnSourceSelectionChanged InOnSourceSelectionChanged)
```

[Разбор связанной реализации](symbols-0075.md#sym-74695)

<a id="sym-75096"></a>

## FLiveLinkSourcesView::~FLiveLinkSourcesView

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 344 · prototype

```
FLiveLinkSourcesView::~FLiveLinkSourcesView()
```

[Разбор связанной реализации](symbols-0075.md#sym-74696)

<a id="sym-75097"></a>

## FLiveLinkSourcesView::GetReferencerName

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 347 · function

```
FString FLiveLinkSourcesView::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SLiveLinkClientPanelToolbar". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–350

```
349 Возвращает TEXT("SLiveLinkClientPanelToolbar")
```

<a id="sym-75098"></a>

## FLiveLinkSourcesView::AddReferencedObjects

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 352 · function

```
void FLiveLinkSourcesView::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами Factories. Сам вызов записан как отдельная инструкция.

AST · строки 352–355

```
354 Вызывает Collector.AddReferencedObjects(Factories)
```

<a id="sym-75099"></a>

## FLiveLinkSourcesView::GetWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 359 · prototype

```
UE_API TSharedRef<SWidget> FLiveLinkSourcesView::GetWidget()
```

[Разбор связанной реализации](symbols-0075.md#sym-74703)

Комментарий исходника

```
Get list view widget
```

<a id="sym-75100"></a>

## FLiveLinkSourcesView::RefreshSourceData

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 361 · prototype

```
void FLiveLinkSourcesView::RefreshSourceData(bool bRefreshUI)
```

[Разбор связанной реализации](symbols-0075.md#sym-74704)

Комментарий исходника

```
Gather information about all sources and update the list view
```

<a id="sym-75101"></a>

## FLiveLinkSourcesView::MakeSourceListViewWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 363 · prototype

```
TSharedRef<ITableRow> FLiveLinkSourcesView::MakeSourceListViewWidget(FLiveLinkSourceUIEntryPtr Entry,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0075.md#sym-74697)

Комментарий исходника

```
Handler that creates a widget row for a given ui entry
```

<a id="sym-75102"></a>

## FLiveLinkSourcesView::OnSourceConstructContextMenu

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 365 · prototype

```
TSharedPtr<SWidget> FLiveLinkSourcesView::OnSourceConstructContextMenu(TSharedPtr<FUICommandList> InCommandList)
```

[Разбор связанной реализации](symbols-0075.md#sym-74702)

Комментарий исходника

```
Handles constructing a context menu for the sources
```

<a id="sym-75103"></a>

## FLiveLinkSourcesView::CanRemoveSource

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 367 · prototype

```
bool FLiveLinkSourcesView::CanRemoveSource()
```

[Разбор связанной реализации](symbols-0075.md#sym-74707)

Комментарий исходника

```
Return whether a source can be removed
```

<a id="sym-75104"></a>

## FLiveLinkSourcesView::HandleRemoveSource

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 369 · prototype

```
void FLiveLinkSourcesView::HandleRemoveSource()
```

[Разбор связанной реализации](symbols-0075.md#sym-74706)

Комментарий исходника

```
Removes a livelink source from the livelink client
```

<a id="sym-75105"></a>

## FLiveLinkSourcesView::OnPropertyChanged

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 371 · prototype

```
void FLiveLinkSourcesView::OnPropertyChanged(const FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0075.md#sym-74708)

Комментарий исходника

```
Callback when property changes on source settings
```

<a id="sym-75106"></a>

## FLiveLinkSourcesView::OnSourceListSelectionChanged

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 373 · prototype

```
void FLiveLinkSourcesView::OnSourceListSelectionChanged(FLiveLinkSourceUIEntryPtr Entry,ESelectInfo::Type SelectionType) const
```

[Разбор связанной реализации](symbols-0075.md#sym-74699)

Комментарий исходника

```
Handle selection change, triggering the OnSourceSelectionChangedDelegate delegate.
```

<a id="sym-75107"></a>

## FLiveLinkSourcesView::CreateSourcesListView

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 376 · prototype

```
void FLiveLinkSourcesView::CreateSourcesListView(const TSharedPtr<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0075.md#sym-74700)

Комментарий исходника

```
Create the sources list view
```

<a id="sym-75108"></a>

## FLiveLinkSourcesView::OnGenerateSourceMenu

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkClientPanelViews.h, строка 378 · prototype

```
TSharedRef<SWidget> FLiveLinkSourcesView::OnGenerateSourceMenu()
```

[Разбор связанной реализации](symbols-0075.md#sym-74736)

Комментарий исходника

```
Populates the source combo menu widget content.
```

<a id="sym-75109"></a>

## FLiveLinkPanelController::FLiveLinkPanelController

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkPanelController.h, строка 34 · prototype

```
UE_API FLiveLinkPanelController::FLiveLinkPanelController(TAttribute<bool> bInReadOnly=false)
```

[Разбор связанной реализации](symbols-0075.md#sym-74805)

<a id="sym-75110"></a>

## FLiveLinkPanelController::~FLiveLinkPanelController

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkPanelController.h, строка 35 · prototype

```
UE_API FLiveLinkPanelController::~FLiveLinkPanelController()
```

[Разбор связанной реализации](symbols-0075.md#sym-74807)

<a id="sym-75111"></a>

## FLiveLinkPanelController::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkPanelController.h, строка 37 · prototype

```
FLiveLinkPanelController::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSubjectSelectionChanged,const FLiveLinkSubjectKey &)
```

Явное объявление · строки 37–37

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSubjectSelectionChanged,const FLiveLinkSubjectKey &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-75112"></a>

## FLiveLinkPanelController::OnSubjectSelectionChanged

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkPanelController.h, строка 39 · function

```
FOnSubjectSelectionChanged & FLiveLinkPanelController::OnSubjectSelectionChanged()
```

Границы Ctags · строки 39–42

```
41 Возвращает SubjectSelectionChangedDelegate
```

<a id="sym-75113"></a>

## FLiveLinkPanelController::GetCombinedDetailsWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkPanelController.h, строка 45 · prototype

```
UE_API TSharedRef<SWidget> FLiveLinkPanelController::GetCombinedDetailsWidget()
```

[Разбор связанной реализации](symbols-0075.md#sym-74812)

Комментарий исходника

```
Get the widget displaying details for the selected item, whether it's a Source, Subject or Device.
```

<a id="sym-75114"></a>

## FLiveLinkPanelController::BindCommands

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkPanelController.h, строка 49 · prototype

```
void FLiveLinkPanelController::BindCommands()
```

[Разбор связанной реализации](symbols-0075.md#sym-74813)

Комментарий исходника

```
Bind live link commands
```

<a id="sym-75115"></a>

## FLiveLinkPanelController::OnSourcesChangedHandler

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkPanelController.h, строка 51 · prototype

```
void FLiveLinkPanelController::OnSourcesChangedHandler()
```

[Разбор связанной реализации](symbols-0075.md#sym-74814)

Комментарий исходника

```
Handles the source collection changing.
```

<a id="sym-75116"></a>

## FLiveLinkPanelController::OnSubjectsChangedHandler

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkPanelController.h, строка 53 · prototype

```
void FLiveLinkPanelController::OnSubjectsChangedHandler()
```

[Разбор связанной реализации](symbols-0075.md#sym-74816)

Комментарий исходника

```
Handles the subject collection changing.
```

<a id="sym-75117"></a>

## FLiveLinkPanelController::HasSource

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkPanelController.h, строка 55 · prototype

```
bool FLiveLinkPanelController::HasSource() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74819)

Комментарий исходника

```
Returns whether there is a source in the list.
```

<a id="sym-75118"></a>

## FLiveLinkPanelController::HandleRemoveSource

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkPanelController.h, строка 57 · prototype

```
void FLiveLinkPanelController::HandleRemoveSource()
```

[Разбор связанной реализации](symbols-0075.md#sym-74821)

Комментарий исходника

```
Handles the remove source command.
```

<a id="sym-75119"></a>

## FLiveLinkPanelController::HandleRemoveAllSources

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkPanelController.h, строка 59 · prototype

```
void FLiveLinkPanelController::HandleRemoveAllSources()
```

[Разбор связанной реализации](symbols-0075.md#sym-74822)

Комментарий исходника

```
Handles the remove all sources command.
```

<a id="sym-75120"></a>

## FLiveLinkPanelController::CanRemoveSource

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkPanelController.h, строка 61 · prototype

```
bool FLiveLinkPanelController::CanRemoveSource() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74820)

Комментарий исходника

```
Returns whether a source could be removed.
```

<a id="sym-75121"></a>

## FLiveLinkPanelController::CanRemoveSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkPanelController.h, строка 63 · prototype

```
bool FLiveLinkPanelController::CanRemoveSubject() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74823)

Комментарий исходника

```
Returns whether a subject can be removed.
```

<a id="sym-75122"></a>

## FLiveLinkPanelController::CanRemoveDevice

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkPanelController.h, строка 65 · prototype

```
bool FLiveLinkPanelController::CanRemoveDevice() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74824)

Комментарий исходника

```
Returns whether a device can be removed.
```

<a id="sym-75123"></a>

## FLiveLinkPanelController::CanPauseSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkPanelController.h, строка 67 · prototype

```
bool FLiveLinkPanelController::CanPauseSubject() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74827)

Комментарий исходника

```
Returns whethera subject can be paused
```

<a id="sym-75124"></a>

## FLiveLinkPanelController::HandlePauseSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkPanelController.h, строка 69 · prototype

```
void FLiveLinkPanelController::HandlePauseSubject()
```

[Разбор связанной реализации](symbols-0075.md#sym-74828)

Комментарий исходника

```
Pauses/Unpauses a subject.
```

<a id="sym-75125"></a>

## FLiveLinkPanelController::HandleRemoveSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkPanelController.h, строка 71 · prototype

```
void FLiveLinkPanelController::HandleRemoveSubject()
```

[Разбор связанной реализации](symbols-0075.md#sym-74825)

Комментарий исходника

```
Handles the remove subject command.
```

<a id="sym-75126"></a>

## FLiveLinkPanelController::HandleRemoveDevice

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkPanelController.h, строка 73 · prototype

```
void FLiveLinkPanelController::HandleRemoveDevice()
```

[Разбор связанной реализации](symbols-0075.md#sym-74826)

Комментарий исходника

```
Handles the remove device command.
```

<a id="sym-75127"></a>

## FLiveLinkPanelController::RebuildSubjectList

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkPanelController.h, строка 75 · prototype

```
void FLiveLinkPanelController::RebuildSubjectList()
```

[Разбор связанной реализации](symbols-0075.md#sym-74818)

Комментарий исходника

```
Recreates the subject list data behind the tree view.
```

<a id="sym-75128"></a>

## FLiveLinkPanelController::OnSubjectSelectionChangedHandler

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkPanelController.h, строка 77 · prototype

```
void FLiveLinkPanelController::OnSubjectSelectionChangedHandler(FLiveLinkSubjectUIEntryPtr SubjectEntry,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0075.md#sym-74808)

Комментарий исходника

```
Hadnles subject selection changing.
```

<a id="sym-75129"></a>

## FLiveLinkPanelController::OnFinishedChangingDeviceProperties

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkPanelController.h, строка 79 · prototype

```
void FLiveLinkPanelController::OnFinishedChangingDeviceProperties(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0075.md#sym-74809)

Комментарий исходника

```
Handles triggering the modified device's OnSettingChanged method.
```

<a id="sym-75130"></a>

## FLiveLinkPanelController::OnFinishedChangingSourceProperties

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkPanelController.h, строка 81 · prototype

```
void FLiveLinkPanelController::OnFinishedChangingSourceProperties(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0075.md#sym-74810)

Комментарий исходника

```
Handles triggering LiveLinkClient's OnPropertyChanged method for the modified source.
```

<a id="sym-75131"></a>

## FLiveLinkPanelController::GetCombinedDetailWidgetIndex

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/LiveLinkPanelController.h, строка 83 · prototype

```
int32 FLiveLinkPanelController::GetCombinedDetailWidgetIndex() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74811)

Комментарий исходника

```
Returns the index of the details widget that should be shown, according to the current selection.
```

<a id="sym-75132"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkBoneSelectionWidget.h, строка 21 · prototype

```
DECLARE_DELEGATE_OneParam(FOnBoneSelectionChanged,FName)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBoneSelectionChanged,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-75133"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkBoneSelectionWidget.h, строка 22 · prototype

```
DECLARE_DELEGATE_RetVal(FName,FGetSelectedBone)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FName,FGetSelectedBone). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-75134"></a>

## SLiveLinkBoneTreeMenu::FBoneNameInfo::FBoneNameInfo

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkBoneSelectionWidget.h, строка 30 · function

```
SLiveLinkBoneTreeMenu::FBoneNameInfo::FBoneNameInfo(FName Name)
```

AST · строки 30–30

```
30 Инициализирует — : BoneName(Name)
30 Пустое тело функции.
```

<a id="sym-75135"></a>

## SLiveLinkBoneTreeMenu::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkBoneSelectionWidget.h, строка 36 · function

```
SLiveLinkBoneTreeMenu::SLATE_BEGIN_ARGS(SLiveLinkBoneTreeMenu)
```

AST · строки 36–38

```
37 Инициализирует — : _OnBoneSelectionChanged()
38 Пустое тело функции.
```

<a id="sym-75136"></a>

## SLiveLinkBoneTreeMenu::SLATE_ARGUMENT

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkBoneSelectionWidget.h, строка 40 · prototype

```
SLiveLinkBoneTreeMenu::SLATE_ARGUMENT(FText,Title)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-75137"></a>

## SLiveLinkBoneTreeMenu::Construct

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkBoneSelectionWidget.h, строка 50 · prototype

```
UE_API void SLiveLinkBoneTreeMenu::Construct(const FArguments & InArgs,TOptional<FLiveLinkSkeletonStaticData> SkeletonStaticData)
```

[Разбор связанной реализации](symbols-0075.md#sym-74925)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-75138"></a>

## SLiveLinkBoneTreeMenu::GetFilterTextWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkBoneSelectionWidget.h, строка 53 · prototype

```
UE_API TSharedPtr<SWidget> SLiveLinkBoneTreeMenu::GetFilterTextWidget()
```

[Разбор связанной реализации](symbols-0075.md#sym-74926)

Комментарий исходника

```
Get the filter text widget, e.g. for focus
```

<a id="sym-75139"></a>

## SLiveLinkBoneTreeMenu::OnKeyDown

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkBoneSelectionWidget.h, строка 57 · prototype

```
UE_API FReply SLiveLinkBoneTreeMenu::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0075.md#sym-74932)

Комментарий исходника

```
SWidget interface
```

<a id="sym-75140"></a>

## SLiveLinkBoneTreeMenu::RebuildBoneList

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkBoneSelectionWidget.h, строка 60 · prototype

```
UE_API void SLiveLinkBoneTreeMenu::RebuildBoneList(const FName & SelectedBone)
```

[Разбор связанной реализации](symbols-0075.md#sym-74933)

Комментарий исходника

```
Using the current filter, repopulate the tree view
```

<a id="sym-75141"></a>

## SLiveLinkBoneTreeMenu::MakeTreeRowWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkBoneSelectionWidget.h, строка 63 · prototype

```
UE_API TSharedRef<ITableRow> SLiveLinkBoneTreeMenu::MakeTreeRowWidget(TSharedPtr<FBoneNameInfo> InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0075.md#sym-74927)

Комментарий исходника

```
Make a single tree row widget
```

<a id="sym-75142"></a>

## SLiveLinkBoneTreeMenu::GetChildrenForInfo

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkBoneSelectionWidget.h, строка 66 · prototype

```
UE_API void SLiveLinkBoneTreeMenu::GetChildrenForInfo(TSharedPtr<FBoneNameInfo> InInfo,TArray<TSharedPtr<FBoneNameInfo>> & OutChildren)
```

[Разбор связанной реализации](symbols-0075.md#sym-74928)

Комментарий исходника

```
Get the children for the provided bone info
```

<a id="sym-75143"></a>

## SLiveLinkBoneTreeMenu::OnFilterTextChanged

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkBoneSelectionWidget.h, строка 69 · prototype

```
UE_API void SLiveLinkBoneTreeMenu::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0075.md#sym-74929)

Комментарий исходника

```
Called when the user changes the search filter
```

<a id="sym-75144"></a>

## SLiveLinkBoneTreeMenu::OnSelectionChanged

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkBoneSelectionWidget.h, строка 72 · prototype

```
UE_API void SLiveLinkBoneTreeMenu::OnSelectionChanged(TSharedPtr<SLiveLinkBoneTreeMenu::FBoneNameInfo> BoneInfo,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0075.md#sym-74930)

Комментарий исходника

```
Handle the tree view selection changing
```

<a id="sym-75145"></a>

## SLiveLinkBoneTreeMenu::SelectBone

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkBoneSelectionWidget.h, строка 75 · prototype

```
UE_API void SLiveLinkBoneTreeMenu::SelectBone(TSharedPtr<SLiveLinkBoneTreeMenu::FBoneNameInfo> BoneInfo)
```

[Разбор связанной реализации](symbols-0075.md#sym-74931)

Комментарий исходника

```
Select a specific bone, helper for UI handler functions
```

<a id="sym-75146"></a>

## SLiveLinkBoneSelectionWidget::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkBoneSelectionWidget.h, строка 102 · function

```
SLiveLinkBoneSelectionWidget::SLATE_BEGIN_ARGS(SLiveLinkBoneSelectionWidget)
```

AST · строки 102–105

```
103 Инициализирует — : _OnBoneSelectionChanged() , _OnGetSelectedBone()
105 Пустое тело функции.
```

<a id="sym-75147"></a>

## SLiveLinkBoneSelectionWidget::SLATE_EVENT

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkBoneSelectionWidget.h, строка 108 · prototype

```
SLiveLinkBoneSelectionWidget::SLATE_EVENT(FOnBoneSelectionChanged,OnBoneSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
set selected bone name
```

<a id="sym-75148"></a>

## SLiveLinkBoneSelectionWidget::SLATE_EVENT

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkBoneSelectionWidget.h, строка 111 · prototype

```
SLiveLinkBoneSelectionWidget::SLATE_EVENT(FGetSelectedBone,OnGetSelectedBone)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
get selected bone name *
```

<a id="sym-75149"></a>

## SLiveLinkBoneSelectionWidget::SLATE_END_ARGS

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkBoneSelectionWidget.h, строка 112 · prototype

```
SLiveLinkBoneSelectionWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-75150"></a>

## SLiveLinkBoneSelectionWidget::Construct

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkBoneSelectionWidget.h, строка 119 · prototype

```
UE_API void SLiveLinkBoneSelectionWidget::Construct(const FArguments & InArgs,const FLiveLinkSubjectKey & InSubjectKey)
```

[Разбор связанной реализации](symbols-0075.md#sym-74934)

Комментарий исходника

```
Construct this widget

@param	InArgs	The declaration data for this widget
```

<a id="sym-75151"></a>

## SLiveLinkBoneSelectionWidget::SetSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkBoneSelectionWidget.h, строка 122 · prototype

```
UE_API void SLiveLinkBoneSelectionWidget::SetSubject(const FLiveLinkSubjectKey & InSubjectKey)
```

[Разбор связанной реализации](symbols-0075.md#sym-74939)

Комментарий исходника

```
Set the subject for which we will list the bones.
```

<a id="sym-75152"></a>

## SLiveLinkBoneSelectionWidget::MakeStaticDataFromTranslator

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkBoneSelectionWidget.h, строка 125 · prototype

```
UE_API FLiveLinkSkeletonStaticData SLiveLinkBoneSelectionWidget::MakeStaticDataFromTranslator(const FLiveLinkSubjectKey & SubjectKey) const
```

[Разбор связанной реализации](symbols-0075.md#sym-74940)

Комментарий исходника

```
Utility method to create fake static data from a frame translator.
```

<a id="sym-75153"></a>

## SLiveLinkBoneSelectionWidget::CreateSkeletonWidgetMenu

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkBoneSelectionWidget.h, строка 130 · prototype

```
UE_API TSharedRef<SWidget> SLiveLinkBoneSelectionWidget::CreateSkeletonWidgetMenu()
```

[Разбор связанной реализации](symbols-0075.md#sym-74935)

Комментарий исходника

```
Creates the combo button menu when clicked
```

<a id="sym-75154"></a>

## SLiveLinkBoneSelectionWidget::OnSelectionChanged

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkBoneSelectionWidget.h, строка 132 · prototype

```
UE_API void SLiveLinkBoneSelectionWidget::OnSelectionChanged(FName BoneName)
```

[Разбор связанной реализации](symbols-0075.md#sym-74937)

Комментарий исходника

```
Called when the user selects a bone name
```

<a id="sym-75155"></a>

## SLiveLinkBoneSelectionWidget::GetCurrentBoneName

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkBoneSelectionWidget.h, строка 135 · prototype

```
UE_API FText SLiveLinkBoneSelectionWidget::GetCurrentBoneName() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74938)

Комментарий исходника

```
Gets the current bone name, used to get the right name for the combo button
```

<a id="sym-75156"></a>

## SLiveLinkDataView::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkDataView.h, строка 24 · function

```
SLiveLinkDataView::SLATE_BEGIN_ARGS(SLiveLinkDataView)
```

AST · строки 24–26

```
25 Инициализирует — : _ReadOnly(false)
26 Пустое тело функции.
```

<a id="sym-75157"></a>

## SLiveLinkDataView::SLATE_ATTRIBUTE

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkDataView.h, строка 27 · prototype

```
SLiveLinkDataView::SLATE_ATTRIBUTE(bool,ReadOnly)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-75158"></a>

## SLiveLinkDataView::Tick

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkDataView.h, строка 32 · prototype

```
UE_API void SLiveLinkDataView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0075.md#sym-74945)

<a id="sym-75159"></a>

## SLiveLinkDataView::SetSubjectKey

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkDataView.h, строка 34 · prototype

```
UE_API void SLiveLinkDataView::SetSubjectKey(FLiveLinkSubjectKey InSubjectKey)
```

[Разбор связанной реализации](symbols-0075.md#sym-74946)

<a id="sym-75160"></a>

## SLiveLinkDataView::GetSubjectKey

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkDataView.h, строка 35 · function

```
FLiveLinkSubjectKey SLiveLinkDataView::GetSubjectKey() const
```

AST · строки 35–35

```
35 Возвращает SubjectKey
```

<a id="sym-75161"></a>

## SLiveLinkDataView::SetRefreshDelay

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkDataView.h, строка 37 · function

```
void SLiveLinkDataView::SetRefreshDelay(double DelaySeconds)
```

Выполняет присваивание UpdateDelay из DelaySeconds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в UpdateDelay значение DelaySeconds
```

<a id="sym-75162"></a>

## SLiveLinkDataView::GetRefreshDelay

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkDataView.h, строка 38 · function

```
double SLiveLinkDataView::GetRefreshDelay() const
```

AST · строки 38–38

```
38 Возвращает UpdateDelay
```

<a id="sym-75163"></a>

## SLiveLinkDataView::OnPropertyChanged

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkDataView.h, строка 48 · prototype

```
UE_API void SLiveLinkDataView::OnPropertyChanged(const FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0075.md#sym-74949)

<a id="sym-75164"></a>

## SLiveLinkDataView::GetDetailWidgetIndex

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkDataView.h, строка 49 · prototype

```
UE_API int32 SLiveLinkDataView::GetDetailWidgetIndex() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74947)

<a id="sym-75165"></a>

## SLiveLinkDataView::OnSelectDetailWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkDataView.h, строка 50 · prototype

```
UE_API void SLiveLinkDataView::OnSelectDetailWidget(EDetailType InDetailType)
```

[Разбор связанной реализации](symbols-0075.md#sym-74948)

<a id="sym-75166"></a>

## SLiveLinkDataView::IsSelectedDetailWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkDataView.h, строка 51 · function

```
bool SLiveLinkDataView::IsSelectedDetailWidget(EDetailType InDetailType) const
```

Результат определяет оператор == для левого операнда InDetailType и правого операнда DetailType.

AST · строки 51–51

```
51 Возвращает InDetailType == DetailType
```

<a id="sym-75167"></a>

## SLiveLinkDataView::CanEditRefreshDelay

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkDataView.h, строка 52 · function

```
bool SLiveLinkDataView::CanEditRefreshDelay() const
```

Результат определяет оператор != для левого операнда DetailType и правого операнда EDetailType::Property.

AST · строки 52–52

```
52 Возвращает DetailType != EDetailType::Property
```

<a id="sym-75168"></a>

## SLiveLinkDataView::SetRefreshDelayInternal

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkDataView.h, строка 53 · function

```
void SLiveLinkDataView::SetRefreshDelayInternal(double InDelaySeconds,ETextCommit::Type)
```

Передаёт управление SetRefreshDelay с аргументами InDelaySeconds. Сам вызов записан как отдельная инструкция.

AST · строки 53–53

```
53 Вызывает SetRefreshDelay(InDelaySeconds)
```

<a id="sym-75169"></a>

## SLiveLinkFilterSearchBox::DECLARE_DELEGATE_OneParam

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkFilterSearchBox.h, строка 31 · prototype

```
SLiveLinkFilterSearchBox::DECLARE_DELEGATE_OneParam(FOnGatherItems,TArray<ItemType> &)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGatherItems,TArray<ItemType> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-75170"></a>

## SLiveLinkFilterSearchBox::DECLARE_DELEGATE_OneParam

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkFilterSearchBox.h, строка 32 · prototype

```
SLiveLinkFilterSearchBox::DECLARE_DELEGATE_OneParam(FOnUpdateFilteredList,const TArray<ItemType> &)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUpdateFilteredList,const TArray<ItemType> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-75171"></a>

## SLiveLinkFilterSearchBox::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkFilterSearchBox.h, строка 34 · function

```
SLiveLinkFilterSearchBox::SLATE_BEGIN_ARGS(SLiveLinkFilterSearchBox)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-75172"></a>

## SLiveLinkFilterSearchBox::SLATE_ARGUMENT

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkFilterSearchBox.h, строка 36 · prototype

```
SLiveLinkFilterSearchBox::SLATE_ARGUMENT(TArray<ItemType> *,ItemSource)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The list item for this row
```

<a id="sym-75173"></a>

## SLiveLinkFilterSearchBox::SLATE_EVENT

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkFilterSearchBox.h, строка 37 · prototype

```
SLiveLinkFilterSearchBox::SLATE_EVENT(FOnGatherItems,OnGatherItems)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-75174"></a>

## SLiveLinkFilterSearchBox::SLATE_EVENT

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkFilterSearchBox.h, строка 38 · prototype

```
SLiveLinkFilterSearchBox::SLATE_EVENT(FOnUpdateFilteredList,OnUpdateFilteredList)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-75175"></a>

## SLiveLinkFilterSearchBox::SLATE_END_ARGS

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkFilterSearchBox.h, строка 39 · function

```
SLiveLinkFilterSearchBox::SLATE_END_ARGS()
```

Границы Ctags · строки 39–60

```
43 Операция — static_assert(CHasFilteredOutField<ItemType>);
45 Записывает в SearchTextFilter значение MakeShared<FEntryTextFilter>( FEntryTextFilter::FItemToStringArray::CreateSP(this, &SLiveLinkFilterSearchBox::GetItemString))
48 Записывает в ItemSource значение InArgs._ItemSource
49 Записывает в OnUpdateFilteredList значение InArgs._OnUpdateFilteredList
50 Записывает в FilterBar значение InFilterBar
52 Вызывает check(ItemSource)
54 Операция — ChildSlot [ SAssignNew(SearchBox, SSearchBox) .HintText(NSLOCTEXT("FilterSearchBox", "SearchHint", "Search")) .OnTextChanged(this, &SLiveLinkFilterSearchBox::OnSearchTextChanged) ]
```

<a id="sym-75176"></a>

## SLiveLinkFilterSearchBox::Tick

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkFilterSearchBox.h, строка 62 · function

```
void SLiveLinkFilterSearchBox::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 62–69

```
64 Если (bUpdateFilteredItems)
66   Вызывает UpdateFilteredItemSource()
67   Записывает в bUpdateFilteredItems значение false
```

<a id="sym-75177"></a>

## SLiveLinkFilterSearchBox::Update

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkFilterSearchBox.h, строка 72 · function

```
void SLiveLinkFilterSearchBox::Update()
```

Выполняет присваивание bUpdateFilteredItems из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–75

```
74 Записывает в bUpdateFilteredItems значение true
```

<a id="sym-75178"></a>

## SLiveLinkFilterSearchBox::OnSearchTextChanged

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkFilterSearchBox.h, строка 79 · function

```
void SLiveLinkFilterSearchBox::OnSearchTextChanged(const FText & InFilterText)
```

AST · строки 79–85

```
81 Вызывает SearchTextFilter->SetRawFilterText(InFilterText)
82 Вызывает SearchBox->SetError(SearchTextFilter->GetFilterErrorText())
84 Записывает в bUpdateFilteredItems значение true
```

<a id="sym-75179"></a>

## SLiveLinkFilterSearchBox::PassesAnyFilterBarFilter

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkFilterSearchBox.h, строка 88 · function

```
bool SLiveLinkFilterSearchBox::PassesAnyFilterBarFilter(const ItemType & InItem)
```

AST · строки 88–106

```
90 Объявляет — TSharedPtr<TFilterCollection<ItemType>> FilterCollection = FilterBar->GetAllActiveFilters();
91 Объявляет — const int32 NumFilters = FilterCollection->Num();
92 Если (NumFilters == 0)
94   Возвращает true
97 Цикл — for (int32 Index = 0; Index < NumFilters; ++Index)
99   Если (FilterCollection->GetFilterAtIndex(Index)->PassesFilter(InItem))
101     Возвращает true
105 Возвращает false
```

<a id="sym-75180"></a>

## SLiveLinkFilterSearchBox::UpdateVisibleChildren

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkFilterSearchBox.h, строка 109 · function

```
bool SLiveLinkFilterSearchBox::UpdateVisibleChildren(ItemType & Item)
```

AST · строки 109–124

```
111 Объявляет — const bool bPassesTextSearchbar = SearchTextFilter->GetRawFilterText().IsEmpty() || SearchTextFilter->PassesFilter(Item);
112 Объявляет — bool bFilteredOut = !PassesAnyFilterBarFilter(Item) || !bPassesTextSearchbar;
114 Перебор — for (ItemType& Child : Item->Children)
116   Если (UpdateVisibleChildren(Child))
118     Записывает в bFilteredOut значение false
122 Записывает в Item->bFilteredOut значение bFilteredOut
123 Возвращает !bFilteredOut
```

<a id="sym-75181"></a>

## SLiveLinkFilterSearchBox::UpdateFilteredItemSource

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkFilterSearchBox.h, строка 127 · function

```
void SLiveLinkFilterSearchBox::UpdateFilteredItemSource()
```

AST · строки 127–160

```
129 Вызывает FilteredItemSource.Reset()
131 Если (FilterBar)
133   Если (CHasChildren<ItemType>)
135     Перебор — for (ItemType& Item : *ItemSource)
137       Объявляет — const bool bAnyVisibleChildren = UpdateVisibleChildren(Item);
138       Если (bAnyVisibleChildren)
140         Вызывает FilteredItemSource.Add(Item)
144   Иначе
146     Вызывает Algo::TransformIf(*ItemSource, FilteredItemSource, [this](const ItemType& Item) { return PassesAnyFilterBarFilter(Item) && SearchTextFilter->PassesFilter(Item); }, [](const ItemType& Item) { return Item; })
154 Иначе
156   Записывает в FilteredItemSource значение *ItemSource
159 Вызывает OnUpdateFilteredList.ExecuteIfBound(FilteredItemSource)
```

<a id="sym-75182"></a>

## SLiveLinkFilterSearchBox::UpdateFilteredItemSource::__anon93c4ac400102

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkFilterSearchBox.h, строка 148 · function

```
SLiveLinkFilterSearchBox::UpdateFilteredItemSource::__anon93c4ac400102(const ItemType& Item)
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [this]
149 Возвращает PassesAnyFilterBarFilter(Item) && SearchTextFilter->PassesFilter(Item)
```

<a id="sym-75183"></a>

## SLiveLinkFilterSearchBox::UpdateFilteredItemSource::__anon93c4ac400202

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkFilterSearchBox.h, строка 151 · function

```
SLiveLinkFilterSearchBox::UpdateFilteredItemSource::__anon93c4ac400202(const ItemType& Item)
```

Лямбда AST · строки 151–151

```
151 Захват лямбды — []
151 Возвращает Item
```

<a id="sym-75184"></a>

## SLiveLinkFilterSearchBox::GetItemString

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkFilterSearchBox.h, строка 163 · function

```
void SLiveLinkFilterSearchBox::GetItemString(const ItemType InItem,TArray<FString> & OutStrings)
```

Передаёт управление InItem->GetFilterText с аргументами OutStrings. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает InItem->GetFilterText(OutStrings)
```

<a id="sym-75185"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 30 · prototype

```
DECLARE_DELEGATE_OneParam(FOnGetSubjects,TArray<FLiveLinkSubjectKey> &)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetSubjects,TArray<FLiveLinkSubjectKey> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-75186"></a>

## SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole::FLiveLinkSourceSubjectRole

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 41 · prototype

```
SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole::FLiveLinkSourceSubjectRole()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-75187"></a>

## SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole::FLiveLinkSourceSubjectRole

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 42 · function

```
SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole::FLiveLinkSourceSubjectRole(FLiveLinkSubjectRepresentation InSubjectRepresentation)
```

AST · строки 42–44

```
43 Инициализирует — : Subject(InSubjectRepresentation.Subject), Role(InSubjectRepresentation.Role)
44 Пустое тело функции.
```

<a id="sym-75188"></a>

## SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole::FLiveLinkSourceSubjectRole

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 45 · function

```
SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole::FLiveLinkSourceSubjectRole(FLiveLinkSubjectKey InSubjectKey)
```

AST · строки 45–47

```
46 Инициализирует — : Source(InSubjectKey.Source), Subject(InSubjectKey.SubjectName)
47 Пустое тело функции.
```

<a id="sym-75189"></a>

## SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole::FLiveLinkSourceSubjectRole

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 48 · function

```
SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole::FLiveLinkSourceSubjectRole(FGuid InSource,FLiveLinkSubjectName InSubject,TSubclassOf<ULiveLinkRole> InRole)
```

AST · строки 48–50

```
49 Инициализирует — : Source(InSource), Subject(InSubject), Role(InRole)
50 Пустое тело функции.
```

<a id="sym-75190"></a>

## SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole::ToSubjectRepresentation

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 52 · function

```
FLiveLinkSubjectRepresentation SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole::ToSubjectRepresentation() const
```

Возвращает результат FLiveLinkSubjectRepresentation с аргументами Subject, Role. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает FLiveLinkSubjectRepresentation(Subject, Role)
```

<a id="sym-75191"></a>

## SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole::ToSubjectKey

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 53 · function

```
FLiveLinkSubjectKey SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole::ToSubjectKey() const
```

Возвращает результат FLiveLinkSubjectKey с аргументами Source, Subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает FLiveLinkSubjectKey(Source, Subject)
```

<a id="sym-75192"></a>

## SLiveLinkSubjectRepresentationPicker::DECLARE_DELEGATE_OneParam

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 60 · prototype

```
SLiveLinkSubjectRepresentationPicker::DECLARE_DELEGATE_OneParam(FOnValueChanged,FLiveLinkSourceSubjectRole)
```

Явное объявление · строки 60–60

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueChanged,FLiveLinkSourceSubjectRole). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-75193"></a>

## SLiveLinkSubjectRepresentationPicker::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 62 · function

```
SLiveLinkSubjectRepresentationPicker::SLATE_BEGIN_ARGS(SLiveLinkSubjectRepresentationPicker)
```

AST · строки 62–71

```
63 Инициализирует — : _ComboButtonStyle(&FCoreStyle::Get().GetWidgetStyle< FComboButtonStyle >("ComboButton")) , _ButtonStyle(nullptr) , _ForegroundColor(FCoreStyle::Get().GetSlateColor("InvertedForeground")) , _ContentPadding(FMargin(2.f, 0.f)) , _HasMultipleValues(false) , _ShowSource(false) , _ShowRole(false) , _Font()
71 Пустое тело функции.
```

<a id="sym-75194"></a>

## SLiveLinkSubjectRepresentationPicker::SLATE_STYLE_ARGUMENT

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 74 · prototype

```
SLiveLinkSubjectRepresentationPicker::SLATE_STYLE_ARGUMENT(FComboButtonStyle,ComboButtonStyle)
```

[Одноимённые определения макроса](macros.md#macro-1818)

Комментарий исходника

```
The visual style of the combo button
```

<a id="sym-75195"></a>

## SLiveLinkSubjectRepresentationPicker::SLATE_END_ARGS

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 106 · prototype

```
SLiveLinkSubjectRepresentationPicker::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-75196"></a>

## SLiveLinkSubjectRepresentationPicker::GetCurrentValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 116 · prototype

```
UE_API FLiveLinkSourceSubjectRole SLiveLinkSubjectRepresentationPicker::GetCurrentValue() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74974)

Комментарий исходника

```
Access the current value of this picker
```

<a id="sym-75197"></a>

## SLiveLinkSubjectRepresentationPicker::GetSourceNameValueText

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 119 · prototype

```
UE_API FText SLiveLinkSubjectRepresentationPicker::GetSourceNameValueText() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74975)

<a id="sym-75198"></a>

## SLiveLinkSubjectRepresentationPicker::GetSubjectNameValueText

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 120 · prototype

```
UE_API FText SLiveLinkSubjectRepresentationPicker::GetSubjectNameValueText() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74976)

<a id="sym-75199"></a>

## SLiveLinkSubjectRepresentationPicker::GetRoleIcon

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 121 · prototype

```
UE_API const FSlateBrush * SLiveLinkSubjectRepresentationPicker::GetRoleIcon() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74977)

<a id="sym-75200"></a>

## SLiveLinkSubjectRepresentationPicker::GetRoleText

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 122 · prototype

```
UE_API FText SLiveLinkSubjectRepresentationPicker::GetRoleText() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74978)

<a id="sym-75201"></a>

## SLiveLinkSubjectRepresentationPicker::BuildMenu

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 124 · prototype

```
UE_API TSharedRef<SWidget> SLiveLinkSubjectRepresentationPicker::BuildMenu()
```

[Разбор связанной реализации](symbols-0075.md#sym-74979)

<a id="sym-75202"></a>

## SLiveLinkSubjectRepresentationPicker::GetPresetSelectedText

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 125 · prototype

```
UE_API FText SLiveLinkSubjectRepresentationPicker::GetPresetSelectedText() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74980)

<a id="sym-75203"></a>

## SLiveLinkSubjectRepresentationPicker::GetSelectPresetForegroundColor

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 126 · prototype

```
UE_API FSlateColor SLiveLinkSubjectRepresentationPicker::GetSelectPresetForegroundColor() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74981)

<a id="sym-75204"></a>

## SLiveLinkSubjectRepresentationPicker::ClearCurrentPreset

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 127 · prototype

```
UE_API FReply SLiveLinkSubjectRepresentationPicker::ClearCurrentPreset()
```

[Разбор связанной реализации](symbols-0075.md#sym-74982)

<a id="sym-75205"></a>

## SLiveLinkSubjectRepresentationPicker::HasCurrentPreset

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 128 · prototype

```
UE_API bool SLiveLinkSubjectRepresentationPicker::HasCurrentPreset() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74983)

<a id="sym-75206"></a>

## SLiveLinkSubjectRepresentationPicker::MakeSubjectRepListViewWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 130 · prototype

```
UE_API TSharedRef<ITableRow> SLiveLinkSubjectRepresentationPicker::MakeSubjectRepListViewWidget(FLiveLinkSubjectRepresentationPickerEntryPtr Entry,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0075.md#sym-74984)

<a id="sym-75207"></a>

## SLiveLinkSubjectRepresentationPicker::OnSubjectRepListSelectionChanged

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 131 · prototype

```
UE_API void SLiveLinkSubjectRepresentationPicker::OnSubjectRepListSelectionChanged(FLiveLinkSubjectRepresentationPickerEntryPtr Entry,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-0075.md#sym-74985)

<a id="sym-75208"></a>

## SLiveLinkSubjectRepresentationPicker::BuildPresetSubMenu

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 133 · prototype

```
UE_API TSharedRef<SWidget> SLiveLinkSubjectRepresentationPicker::BuildPresetSubMenu()
```

[Разбор связанной реализации](symbols-0075.md#sym-74986)

<a id="sym-75209"></a>

## SLiveLinkSubjectRepresentationPicker::NewPresetSelected

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 134 · prototype

```
UE_API void SLiveLinkSubjectRepresentationPicker::NewPresetSelected(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0075.md#sym-74988)

<a id="sym-75210"></a>

## SLiveLinkSubjectRepresentationPicker::OnComboTextCommitted

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 135 · prototype

```
UE_API void SLiveLinkSubjectRepresentationPicker::OnComboTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0075.md#sym-74989)

<a id="sym-75211"></a>

## SLiveLinkSubjectRepresentationPicker::SetValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 136 · prototype

```
UE_API void SLiveLinkSubjectRepresentationPicker::SetValue(const FLiveLinkSourceSubjectRole & InValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 396](symbols-0075.md#sym-74985) · [строка 454](symbols-0075.md#sym-74989)

<a id="sym-75212"></a>

## SLiveLinkSubjectRepresentationPicker::BuildSubjectRepDataList

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/SLiveLinkSubjectRepresentationPicker.h, строка 138 · prototype

```
UE_API void SLiveLinkSubjectRepresentationPicker::BuildSubjectRepDataList()
```

[Разбор связанной реализации](symbols-0075.md#sym-74991)

<a id="sym-75213"></a>

## ULiveLinkBlueprintVirtualSubjectFactory::ULiveLinkBlueprintVirtualSubjectFactory

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/VirtualSubjects/LiveLinkBlueprintVirtualSubjectFactory.h, строка 19 · prototype

```
UE_API ULiveLinkBlueprintVirtualSubjectFactory::ULiveLinkBlueprintVirtualSubjectFactory()
```

[Разбор связанной реализации](symbols-0076.md#sym-75007)

<a id="sym-75214"></a>

## ULiveLinkBlueprintVirtualSubjectFactory::GetDisplayName

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/VirtualSubjects/LiveLinkBlueprintVirtualSubjectFactory.h, строка 25 · prototype

```
UE_API FText ULiveLinkBlueprintVirtualSubjectFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75008)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-75215"></a>

## ULiveLinkBlueprintVirtualSubjectFactory::ConfigureProperties

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/VirtualSubjects/LiveLinkBlueprintVirtualSubjectFactory.h, строка 26 · prototype

```
UE_API bool ULiveLinkBlueprintVirtualSubjectFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0076.md#sym-75009)

<a id="sym-75216"></a>

## ULiveLinkBlueprintVirtualSubjectFactory::FactoryCreateNew

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/VirtualSubjects/LiveLinkBlueprintVirtualSubjectFactory.h, строка 27 · prototype

```
UE_API UObject * ULiveLinkBlueprintVirtualSubjectFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

[Разбор связанной реализации](symbols-0076.md#sym-75020)

<a id="sym-75217"></a>

## ULiveLinkBlueprintVirtualSubjectFactory::ShouldShowInNewMenu

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/VirtualSubjects/LiveLinkBlueprintVirtualSubjectFactory.h, строка 28 · prototype

```
UE_API bool ULiveLinkBlueprintVirtualSubjectFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75021)

<a id="sym-75218"></a>

## ULiveLinkBlueprintVirtualSubjectFactory::GetMenuCategories

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/VirtualSubjects/LiveLinkBlueprintVirtualSubjectFactory.h, строка 29 · prototype

```
UE_API uint32 ULiveLinkBlueprintVirtualSubjectFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75022)

<a id="sym-75219"></a>

## ULiveLinkBlueprintVirtualSubjectFactory::GetAssetMenuPathsForCategory

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Public/VirtualSubjects/LiveLinkBlueprintVirtualSubjectFactory.h, строка 30 · prototype

```
UE_API TArray<FAssetCategoryPath> ULiveLinkBlueprintVirtualSubjectFactory::GetAssetMenuPathsForCategory(FName InCategory) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75023)

<a id="sym-75220"></a>

## UAnimGraphNode_LiveLinkPose::GetNodeTitle

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/AnimGraphNode_LiveLinkPose.cpp, строка 11 · function

```
FText UAnimGraphNode_LiveLinkPose::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Live Link Pose". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LOCTEXT("NodeTitle", "Live Link Pose")
```

<a id="sym-75221"></a>

## UAnimGraphNode_LiveLinkPose::GetTooltipText

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/AnimGraphNode_LiveLinkPose.cpp, строка 16 · function

```
FText UAnimGraphNode_LiveLinkPose::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Retrieves the current pose associated with the supplied subject". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает LOCTEXT("NodeTooltip", "Retrieves the current pose associated with the supplied subject")
```

<a id="sym-75222"></a>

## UAnimGraphNode_LiveLinkPose::GetMenuCategory

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/AnimGraphNode_LiveLinkPose.cpp, строка 21 · function

```
FText UAnimGraphNode_LiveLinkPose::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "NodeCategory", "Live Link". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("NodeCategory", "Live Link")
```

<a id="sym-75223"></a>

## UAnimGraphNode_LiveLinkPose::ConvertDeprecatedNode

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/AnimGraphNode_LiveLinkPose.cpp, строка 26 · function

```
void UAnimGraphNode_LiveLinkPose::ConvertDeprecatedNode(UEdGraph * Graph,bool bOnlySafeChanges)
```

AST · строки 26–54

```
29 Объявляет — const FName OldPinName = TEXT("SubjectName");
30 Объявляет — const FName NewPinName = GET_MEMBER_NAME_CHECKED(FAnimNode_LiveLinkPose, LiveLinkSubjectName);
31 Объявляет — UEdGraphPin** FoundPinPtr = Pins.FindByPredicate([OldPinName](const UEdGraphPin* Other) { return Other->PinName == OldPinName; });
32 Если (FoundPinPtr != nullptr)
34   Объявляет — UEdGraphPin** FoundNewPinPtr = Pins.FindByPredicate([NewPinName](const UEdGraphPin* Other) { return Other->PinName == NewPinName; });
35   Если (FoundNewPinPtr != nullptr)
37     Объявляет — UScriptStruct* StructType = FLiveLinkSubjectName::StaticStruct();
38     Объявляет — UEdGraphPin* OldPin = *FoundPinPtr;
39     Объявляет — UEdGraphPin* NewPin = *FoundNewPinPtr;
42     Объявляет — FLiveLinkSubjectName NewName;
43     Записывает в NewName.Name значение *OldPin->DefaultValue
46     Объявляет — FString StringValue;
47     Вызывает StructType->ExportText(StringValue, &NewName, nullptr, nullptr, EPropertyPortFlags::PPF_None, nullptr)
48     Вызывает NewPin->GetSchema()->TrySetDefaultValue(*NewPin, StringValue)
51     Записывает в Node.LiveLinkSubjectName значение NewName
```

<a id="sym-75224"></a>

## UAnimGraphNode_LiveLinkPose::ConvertDeprecatedNode::__anon7bea71e30102

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/AnimGraphNode_LiveLinkPose.cpp, строка 31 · function

```
UAnimGraphNode_LiveLinkPose::ConvertDeprecatedNode::__anon7bea71e30102(const UEdGraphPin* Other)
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — [OldPinName]
31 Возвращает Other->PinName == OldPinName
```

<a id="sym-75225"></a>

## UAnimGraphNode_LiveLinkPose::ConvertDeprecatedNode::__anon7bea71e30202

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/AnimGraphNode_LiveLinkPose.cpp, строка 34 · function

```
UAnimGraphNode_LiveLinkPose::ConvertDeprecatedNode::__anon7bea71e30202(const UEdGraphPin* Other)
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — [NewPinName]
34 Возвращает Other->PinName == NewPinName
```

<a id="sym-75226"></a>

## UAnimGraphNode_LiveLinkPose::GetOutputLinkAttributes

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/AnimGraphNode_LiveLinkPose.cpp, строка 56 · function

```
void UAnimGraphNode_LiveLinkPose::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

AST · строки 56–60

```
58 Вызывает OutAttributes.Add(UE::Anim::FAttributes::Curves)
59 Вызывает OutAttributes.Add(UE::Anim::FAttributes::Attributes)
```

<a id="sym-75227"></a>

## UK2Node_EvaluateLiveLinkFrameWithSpecificRole::AllocateDefaultPins

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkCustom.cpp, строка 21 · function

```
void UK2Node_EvaluateLiveLinkFrameWithSpecificRole::AllocateDefaultPins()
```

Передаёт управление Super::AllocateDefaultPins без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-75228"></a>

## UK2Node_EvaluateLiveLinkFrameAtWorldTime::AllocateDefaultPins

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkCustom.cpp, строка 26 · function

```
void UK2Node_EvaluateLiveLinkFrameAtWorldTime::AllocateDefaultPins()
```

AST · строки 26–35

```
28 Вызывает Super::AllocateDefaultPins()
30 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
32 Объявляет — UEdGraphPin* LiveLinkWorldTimePin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Real, UEdGraphSchema_K2::PC_Double, UK2Node_EvaluateLiveLinkFrameHelper::LiveLinkWorldTimePinName);
33 Записывает в LiveLinkWorldTimePin->PinFriendlyName значение LOCTEXT("LiveLinkWorldTimePin", "World Time")
34 Вызывает SetPinToolTip(*LiveLinkWorldTimePin, LOCTEXT("LiveLinkWorldTimePinDescription", "The World Time the subject will be evaluated to"))
```

<a id="sym-75229"></a>

## UK2Node_EvaluateLiveLinkFrameAtSceneTime::AllocateDefaultPins

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkCustom.cpp, строка 37 · function

```
void UK2Node_EvaluateLiveLinkFrameAtSceneTime::AllocateDefaultPins()
```

AST · строки 37–49

```
39 Вызывает Super::AllocateDefaultPins()
41 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
44 Объявляет — UScriptStruct* TimecodeScriptStruct = FindObject<UScriptStruct>(nullptr, TEXT("/Script/CoreUObject.Timecode"), EFindObjectFlags::ExactClass);
45 Вызывает check(TimecodeScriptStruct)
46 Объявляет — UEdGraphPin* LiveLinkSceneTimePin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Struct, TimecodeScriptStruct, UK2Node_EvaluateLiveLinkFrameHelper::LiveLinkSceneTimePinName);
47 Записывает в LiveLinkSceneTimePin->PinFriendlyName значение LOCTEXT("LiveLinkSceneTimePin", "Scene Time")
48 Вызывает SetPinToolTip(*LiveLinkSceneTimePin, LOCTEXT("LiveLinkSceneTimePinDescription", "The Scene Time the subject will be evaluated to"))
```

<a id="sym-75230"></a>

## UK2Node_EvaluateLiveLinkFrameWithSpecificRole::GetNodeTitle

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkCustom.cpp, строка 51 · function

```
FText UK2Node_EvaluateLiveLinkFrameWithSpecificRole::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "EvaluateLiveLinkFrameTitle", "Evaluate Live Link Frame". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает LOCTEXT("EvaluateLiveLinkFrameTitle", "Evaluate Live Link Frame")
```

<a id="sym-75231"></a>

## UK2Node_EvaluateLiveLinkFrameAtWorldTime::GetNodeTitle

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkCustom.cpp, строка 56 · function

```
FText UK2Node_EvaluateLiveLinkFrameAtWorldTime::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "EvaluateLiveLinkFrameAtWorldTimeTitle", "Evaluate Live Link Frame at World Time". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает LOCTEXT("EvaluateLiveLinkFrameAtWorldTimeTitle", "Evaluate Live Link Frame at World Time")
```

<a id="sym-75232"></a>

## UK2Node_EvaluateLiveLinkFrameAtSceneTime::GetNodeTitle

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkCustom.cpp, строка 61 · function

```
FText UK2Node_EvaluateLiveLinkFrameAtSceneTime::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "EvaluateLiveLinkFrameAtSceneTimeTitle", "Evaluate Live Link Frame at Scene Time". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает LOCTEXT("EvaluateLiveLinkFrameAtSceneTimeTitle", "Evaluate Live Link Frame at Scene Time")
```

<a id="sym-75233"></a>

## UK2Node_EvaluateLiveLinkFrameWithSpecificRole::GetEvaluateFunctionName

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkCustom.cpp, строка 66 · function

```
FName UK2Node_EvaluateLiveLinkFrameWithSpecificRole::GetEvaluateFunctionName() const
```

Возвращает результат GET_FUNCTION_NAME_CHECKED с аргументами ULiveLinkBlueprintLibrary, EvaluateLiveLinkFrameWithSpecificRole. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает GET_FUNCTION_NAME_CHECKED(ULiveLinkBlueprintLibrary, EvaluateLiveLinkFrameWithSpecificRole)
```

<a id="sym-75234"></a>

## UK2Node_EvaluateLiveLinkFrameAtWorldTime::GetEvaluateFunctionName

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkCustom.cpp, строка 71 · function

```
FName UK2Node_EvaluateLiveLinkFrameAtWorldTime::GetEvaluateFunctionName() const
```

Возвращает результат GET_FUNCTION_NAME_CHECKED с аргументами ULiveLinkBlueprintLibrary, EvaluateLiveLinkFrameAtWorldTimeOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает GET_FUNCTION_NAME_CHECKED(ULiveLinkBlueprintLibrary, EvaluateLiveLinkFrameAtWorldTimeOffset)
```

<a id="sym-75235"></a>

## UK2Node_EvaluateLiveLinkFrameAtSceneTime::GetEvaluateFunctionName

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkCustom.cpp, строка 76 · function

```
FName UK2Node_EvaluateLiveLinkFrameAtSceneTime::GetEvaluateFunctionName() const
```

Возвращает результат GET_FUNCTION_NAME_CHECKED с аргументами ULiveLinkBlueprintLibrary, EvaluateLiveLinkFrameAtSceneTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает GET_FUNCTION_NAME_CHECKED(ULiveLinkBlueprintLibrary, EvaluateLiveLinkFrameAtSceneTime)
```

<a id="sym-75236"></a>

## UK2Node_EvaluateLiveLinkFrameWithSpecificRole::AddPins

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkCustom.cpp, строка 81 · function

```
void UK2Node_EvaluateLiveLinkFrameWithSpecificRole::AddPins(FKismetCompilerContext & CompilerContext,UK2Node_CallFunction * EvaluateLiveLinkFrameFunction)
```

AST · строки 81–83

```
82 Пустое тело функции.
```

<a id="sym-75237"></a>

## UK2Node_EvaluateLiveLinkFrameAtWorldTime::AddPins

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkCustom.cpp, строка 85 · function

```
void UK2Node_EvaluateLiveLinkFrameAtWorldTime::AddPins(FKismetCompilerContext & CompilerContext,UK2Node_CallFunction * EvaluateLiveLinkFrameFunction)
```

AST · строки 85–90

```
87 Объявляет — UEdGraphPin* InPinSwitch = FindPinChecked(UK2Node_EvaluateLiveLinkFrameHelper::LiveLinkWorldTimePinName);
88 Объявляет — UEdGraphPin* TimePin = EvaluateLiveLinkFrameFunction->FindPinChecked(TEXT("WorldTime"));
89 Вызывает CompilerContext.CopyPinLinksToIntermediate(*InPinSwitch, *TimePin)
```

<a id="sym-75238"></a>

## UK2Node_EvaluateLiveLinkFrameAtSceneTime::AddPins

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkCustom.cpp, строка 92 · function

```
void UK2Node_EvaluateLiveLinkFrameAtSceneTime::AddPins(FKismetCompilerContext & CompilerContext,UK2Node_CallFunction * EvaluateLiveLinkFrameFunction)
```

AST · строки 92–97

```
94 Объявляет — UEdGraphPin* InPinSwitch = FindPinChecked(UK2Node_EvaluateLiveLinkFrameHelper::LiveLinkSceneTimePinName);
95 Объявляет — UEdGraphPin* TimePin = EvaluateLiveLinkFrameFunction->FindPinChecked(TEXT("SceneTime"));
96 Вызывает CompilerContext.CopyPinLinksToIntermediate(*InPinSwitch, *TimePin)
```

<a id="sym-75239"></a>

## UK2Node_EvaluateLiveLinkFrameWithSpecificRole::AllocateDefaultPins

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkCustom.h, строка 17 · prototype

```
void UK2Node_EvaluateLiveLinkFrameWithSpecificRole::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0076.md#sym-75227)

<a id="sym-75240"></a>

## UK2Node_EvaluateLiveLinkFrameWithSpecificRole::GetNodeTitle

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkCustom.h, строка 18 · prototype

```
FText UK2Node_EvaluateLiveLinkFrameWithSpecificRole::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75230)

<a id="sym-75241"></a>

## UK2Node_EvaluateLiveLinkFrameWithSpecificRole::GetEvaluateFunctionName

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkCustom.h, строка 20 · prototype

```
FName UK2Node_EvaluateLiveLinkFrameWithSpecificRole::GetEvaluateFunctionName() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75233)

<a id="sym-75242"></a>

## UK2Node_EvaluateLiveLinkFrameWithSpecificRole::AddPins

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkCustom.h, строка 21 · prototype

```
void UK2Node_EvaluateLiveLinkFrameWithSpecificRole::AddPins(FKismetCompilerContext & CompilerContext,UK2Node_CallFunction * EvaluateLiveLinkFrameFunction)
```

[Разбор связанной реализации](symbols-0076.md#sym-75236)

<a id="sym-75243"></a>

## UK2Node_EvaluateLiveLinkFrameAtWorldTime::AllocateDefaultPins

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkCustom.h, строка 30 · prototype

```
void UK2Node_EvaluateLiveLinkFrameAtWorldTime::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0076.md#sym-75228)

<a id="sym-75244"></a>

## UK2Node_EvaluateLiveLinkFrameAtWorldTime::GetNodeTitle

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkCustom.h, строка 31 · prototype

```
FText UK2Node_EvaluateLiveLinkFrameAtWorldTime::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75231)

<a id="sym-75245"></a>

## UK2Node_EvaluateLiveLinkFrameAtWorldTime::GetEvaluateFunctionName

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkCustom.h, строка 33 · prototype

```
FName UK2Node_EvaluateLiveLinkFrameAtWorldTime::GetEvaluateFunctionName() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75234)

<a id="sym-75246"></a>

## UK2Node_EvaluateLiveLinkFrameAtWorldTime::AddPins

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkCustom.h, строка 34 · prototype

```
void UK2Node_EvaluateLiveLinkFrameAtWorldTime::AddPins(FKismetCompilerContext & CompilerContext,UK2Node_CallFunction * EvaluateLiveLinkFrameFunction)
```

[Разбор связанной реализации](symbols-0076.md#sym-75237)

<a id="sym-75247"></a>

## UK2Node_EvaluateLiveLinkFrameAtSceneTime::AllocateDefaultPins

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkCustom.h, строка 43 · prototype

```
void UK2Node_EvaluateLiveLinkFrameAtSceneTime::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0076.md#sym-75229)

<a id="sym-75248"></a>

## UK2Node_EvaluateLiveLinkFrameAtSceneTime::GetNodeTitle

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkCustom.h, строка 44 · prototype

```
FText UK2Node_EvaluateLiveLinkFrameAtSceneTime::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75232)

<a id="sym-75249"></a>

## UK2Node_EvaluateLiveLinkFrameAtSceneTime::GetEvaluateFunctionName

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkCustom.h, строка 46 · prototype

```
FName UK2Node_EvaluateLiveLinkFrameAtSceneTime::GetEvaluateFunctionName() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75235)

<a id="sym-75250"></a>

## UK2Node_EvaluateLiveLinkFrameAtSceneTime::AddPins

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkCustom.h, строка 47 · prototype

```
void UK2Node_EvaluateLiveLinkFrameAtSceneTime::AddPins(FKismetCompilerContext & CompilerContext,UK2Node_CallFunction * EvaluateLiveLinkFrameFunction)
```

[Разбор связанной реализации](symbols-0076.md#sym-75238)

<a id="sym-75251"></a>

## UK2Node_EvaluateLiveLinkFrame::AllocateDefaultPins

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkFrame.cpp, строка 27 · function

```
void UK2Node_EvaluateLiveLinkFrame::AllocateDefaultPins()
```

AST · строки 27–63

```
29 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
32 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
36 Объявляет — UEdGraphPin* FrameAvailablePin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Then);
37 Записывает в FrameAvailablePin->PinFriendlyName значение LOCTEXT("FrameAvailablePin", "Valid Frame")
38 Объявляет — UEdGraphPin* FrameInvalidePin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UK2Node_EvaluateLiveLinkFrameHelper::FrameNotAvailablePinName);
39 Записывает в FrameInvalidePin->PinFriendlyName значение LOCTEXT("FrameNotAvailablePinName", "Invalid Frame")
43 Объявляет — UEdGraphPin* DataResultPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Wildcard, UK2Node_EvaluateLiveLinkFrameHelper::LiveLinkDataResultPinName);
44 Записывает в DataResultPin->PinFriendlyName значение LOCTEXT("LiveLinkDataResultPinName", "DataResult")
45 Вызывает SetPinToolTip(*DataResultPin, LOCTEXT("DataResultPinDescription", "The data struct, if a frame was present for the given role"))
50 Объявляет — UEdGraphPin* LiveLinkSubjectRepPin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Struct, FLiveLinkSubjectName::StaticStruct(), UK2Node_EvaluateLiveLinkFrameHelper::LiveLinkSubjectPinName);
51 Записывает в LiveLinkSubjectRepPin->PinFriendlyName значение LOCTEXT("LiveLinkSubjectPinName", "Subject")
52 Вызывает SetPinToolTip(*LiveLinkSubjectRepPin, LOCTEXT("LiveLinkSubjectNamePinDescription", "The Live Link Subject Name to get a frame from"))
56 Объявляет — UEdGraphPin* LiveLinkRoleRepPin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Class, ULiveLinkRole::StaticClass(), UK2Node_EvaluateLiveLinkFrameHelper::LiveLinkRolePinName);
57 Записывает в LiveLinkRoleRepPin->PinFriendlyName значение LOCTEXT("LiveLinkRolePinName", "Role")
58 Записывает в LiveLinkRoleRepPin->bNotConnectable значение true
59 Вызывает SetPinToolTip(*LiveLinkRoleRepPin, LOCTEXT("LiveLinkRolePinNameDescription", "The Live Link Role the data will be converted to."))
62 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-75252"></a>

## UK2Node_EvaluateLiveLinkFrame::SetPinToolTip

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkFrame.cpp, строка 65 · function

```
void UK2Node_EvaluateLiveLinkFrame::SetPinToolTip(UEdGraphPin & InOutMutatablePin,const FText & InPinDescription) const
```

AST · строки 65–77

```
67 Записывает в InOutMutatablePin.PinToolTip значение UEdGraphSchema_K2::TypeToText(InOutMutatablePin.PinType).ToString()
69 Объявляет — UEdGraphSchema_K2 const* const K2Schema = Cast<const UEdGraphSchema_K2>(GetSchema());
70 Если (K2Schema != nullptr)
72   Обновляет InOutMutatablePin.PinToolTip операцией += с TEXT(" ")
73   Обновляет InOutMutatablePin.PinToolTip операцией += с K2Schema->GetPinDisplayName(&InOutMutatablePin).ToString()
76 Обновляет InOutMutatablePin.PinToolTip операцией += с FString(TEXT("\n")) + InPinDescription.ToString()
```

<a id="sym-75253"></a>

## UK2Node_EvaluateLiveLinkFrame::RefreshDataOutputPinType

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkFrame.cpp, строка 79 · function

```
void UK2Node_EvaluateLiveLinkFrame::RefreshDataOutputPinType()
```

AST · строки 79–83

```
81 Объявляет — UScriptStruct* DataType = GetLiveLinkRoleOutputStructType();
82 Вызывает SetReturnTypeForOutputStruct(DataType)
```

<a id="sym-75254"></a>

## UK2Node_EvaluateLiveLinkFrame::SetReturnTypeForOutputStruct

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkFrame.cpp, строка 85 · function

```
void UK2Node_EvaluateLiveLinkFrame::SetReturnTypeForOutputStruct(UScriptStruct * InClass)
```

AST · строки 85–102

```
87 Объявляет — UScriptStruct* OldDataStruct = GetReturnTypeForOutputDataStruct();
88 Если (InClass != OldDataStruct)
90   Объявляет — UEdGraphPin* ResultPin = GetResultingDataPin();
92   Если (ResultPin->SubPins.Num() > 0)
94     Вызывает GetSchema()->RecombinePin(ResultPin)
99   Записывает в ResultPin->PinType.PinSubCategoryObject значение InClass
100   Записывает в ResultPin->PinType.PinCategory значение (InClass == nullptr) ? UEdGraphSchema_K2::PC_Wildcard : UEdGraphSchema_K2::PC_Struct
```

<a id="sym-75255"></a>

## UK2Node_EvaluateLiveLinkFrame::GetReturnTypeForOutputDataStruct

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkFrame.cpp, строка 104 · function

```
UScriptStruct * UK2Node_EvaluateLiveLinkFrame::GetReturnTypeForOutputDataStruct() const
```

AST · строки 104–107

```
106 Возвращает Cast<UScriptStruct>(GetResultingDataPin()->PinType.PinSubCategoryObject.Get())
```

<a id="sym-75256"></a>

## UK2Node_EvaluateLiveLinkFrame::GetLiveLinkRoleOutputStructType

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkFrame.cpp, строка 109 · function

```
UScriptStruct * UK2Node_EvaluateLiveLinkFrame::GetLiveLinkRoleOutputStructType() const
```

AST · строки 109–119

```
111 Объявляет — UScriptStruct* DataStructType = nullptr;
113 Объявляет — TSubclassOf<ULiveLinkRole> Role = GetDefaultRolePinValue();
114 Если (IsRoleValidForEvaluation(Role))
116   Записывает в DataStructType значение Role.GetDefaultObject()->GetBlueprintDataStruct()
118 Возвращает DataStructType
```

<a id="sym-75257"></a>

## UK2Node_EvaluateLiveLinkFrame::ReallocatePinsDuringReconstruction

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkFrame.cpp, строка 121 · function

```
void UK2Node_EvaluateLiveLinkFrame::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

Передаёт управление Super::ReallocatePinsDuringReconstruction с аргументами OldPins. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает Super::ReallocatePinsDuringReconstruction(OldPins)
```

<a id="sym-75258"></a>

## UK2Node_EvaluateLiveLinkFrame::GetMenuActions

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkFrame.cpp, строка 126 · function

```
void UK2Node_EvaluateLiveLinkFrame::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 126–144

```
132 Объявляет — UClass* ActionKey = GetClass();
137 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
139   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
140   Вызывает check(NodeSpawner != nullptr)
142   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-75259"></a>

## UK2Node_EvaluateLiveLinkFrame::GetMenuCategory

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkFrame.cpp, строка 146 · function

```
FText UK2Node_EvaluateLiveLinkFrame::GetMenuCategory() const
```

AST · строки 146–149

```
148 Возвращает FText::FromString(TEXT("LiveLink"))
```

<a id="sym-75260"></a>

## UK2Node_EvaluateLiveLinkFrame::IsConnectionDisallowed

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkFrame.cpp, строка 151 · function

```
bool UK2Node_EvaluateLiveLinkFrame::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

AST · строки 151–182

```
153 Если (MyPin == GetResultingDataPin() && MyPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Wildcard)
155   Объявляет — bool bDisallowed = true;
156   Если (OtherPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct)
158     Записывает в bDisallowed значение false
159     Если (UScriptStruct* ConnectionType = Cast<UScriptStruct>(OtherPin->PinType.PinSubCategoryObject.Get()))
161       Записывает в bDisallowed значение GetLiveLinkRoleOutputStructType() != ConnectionType
164   Иначе
164     Если (OtherPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Wildcard)
166       Записывает в bDisallowed значение false
169   Если (bDisallowed)
171     Записывает в OutReason значение TEXT("Must be a struct that inherits from FLiveLinkBaseBlueprintData")
173   Возвращает bDisallowed
176 Если (MyPin == GetLiveLinkRolePin())
178   Возвращает true
181 Возвращает false
```

<a id="sym-75261"></a>

## UK2Node_EvaluateLiveLinkFrame::PinDefaultValueChanged

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkFrame.cpp, строка 184 · function

```
void UK2Node_EvaluateLiveLinkFrame::PinDefaultValueChanged(UEdGraphPin * ChangedPin)
```

AST · строки 184–200

```
186 Объявляет — UEdGraphPin* LiveLinkRolePin = GetLiveLinkRolePin();
187 Если (ChangedPin == LiveLinkRolePin && LiveLinkRolePin)
189   Если (LiveLinkRolePin->DefaultObject != nullptr && LiveLinkRolePin->LinkedTo.Num() == 0)
191     Объявляет — UClass* ClassValue = Cast<UClass>(LiveLinkRolePin->DefaultObject);
192     Объявляет — bool bIsValid = ClassValue && ClassValue->IsChildOf(ULiveLinkRole::StaticClass());
193     Если (!bIsValid)
195       Записывает в LiveLinkRolePin->DefaultObject значение nullptr
197     Вызывает RefreshDataOutputPinType()
```

<a id="sym-75262"></a>

## UK2Node_EvaluateLiveLinkFrame::GetTooltipText

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkFrame.cpp, строка 202 · function

```
FText UK2Node_EvaluateLiveLinkFrame::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Attempts to Get a LiveLink Frame from a subject using a given Role". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает LOCTEXT("NodeTooltip", "Attempts to Get a LiveLink Frame from a subject using a given Role")
```

<a id="sym-75263"></a>

## UK2Node_EvaluateLiveLinkFrame::GetLiveLinkRolePin

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkFrame.cpp, строка 207 · function

```
UEdGraphPin * UK2Node_EvaluateLiveLinkFrame::GetLiveLinkRolePin() const
```

AST · строки 207–212

```
209 Объявляет — UEdGraphPin* Pin = FindPinChecked(UK2Node_EvaluateLiveLinkFrameHelper::LiveLinkRolePinName);
210 Вызывает check(Pin == nullptr || Pin->Direction == EGPD_Input)
211 Возвращает Pin
```

<a id="sym-75264"></a>

## UK2Node_EvaluateLiveLinkFrame::GetLiveLinkSubjectPin

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkFrame.cpp, строка 214 · function

```
UEdGraphPin * UK2Node_EvaluateLiveLinkFrame::GetLiveLinkSubjectPin() const
```

AST · строки 214–219

```
216 Объявляет — UEdGraphPin* Pin = FindPinChecked(UK2Node_EvaluateLiveLinkFrameHelper::LiveLinkSubjectPinName);
217 Вызывает check(Pin == nullptr || Pin->Direction == EGPD_Input)
218 Возвращает Pin
```

<a id="sym-75265"></a>

## UK2Node_EvaluateLiveLinkFrame::GetFrameNotAvailablePin

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkFrame.cpp, строка 221 · function

```
UEdGraphPin * UK2Node_EvaluateLiveLinkFrame::GetFrameNotAvailablePin() const
```

AST · строки 221–226

```
223 Объявляет — UEdGraphPin* Pin = FindPinChecked(UK2Node_EvaluateLiveLinkFrameHelper::FrameNotAvailablePinName);
224 Вызывает check(Pin->Direction == EGPD_Output)
225 Возвращает Pin
```

<a id="sym-75266"></a>

## UK2Node_EvaluateLiveLinkFrame::GetResultingDataPin

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkFrame.cpp, строка 228 · function

```
UEdGraphPin * UK2Node_EvaluateLiveLinkFrame::GetResultingDataPin() const
```

AST · строки 228–235

```
230 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
232 Объявляет — UEdGraphPin* Pin = FindPinChecked(UK2Node_EvaluateLiveLinkFrameHelper::LiveLinkDataResultPinName);
233 Вызывает check(Pin->Direction == EGPD_Output)
234 Возвращает Pin
```

<a id="sym-75267"></a>

## UK2Node_EvaluateLiveLinkFrame::ExpandNode

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkFrame.cpp, строка 237 · function

```
void UK2Node_EvaluateLiveLinkFrame::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 237–294

```
239 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
241 Объявляет — TSubclassOf<ULiveLinkRole> Role = GetDefaultRolePinValue();
242 Если (Role == nullptr)
244   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("EvaluateLiveLinkRoleNoRole_Error", "EvaluateLiveLinkFrame must have a Role specified.").ToString(), this)
246   Вызывает BreakAllNodeLinks()
247   Завершает вызов без значения
251 Объявляет — const FName FunctionName = GetEvaluateFunctionName();
252 Объявляет — UK2Node_CallFunction* EvaluateLiveLinkFrameFunction = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
253 Вызывает EvaluateLiveLinkFrameFunction->FunctionReference.SetExternalMember(FunctionName, ULiveLinkBlueprintLibrary::StaticClass())
254 Вызывает EvaluateLiveLinkFrameFunction->AllocateDefaultPins()
255 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetExecPin(), *(EvaluateLiveLinkFrameFunction->GetExecPin()))
259 Объявляет — UEdGraphPin* OriginalLiveLinkSubjectPin = GetLiveLinkSubjectPin();
260 Объявляет — UEdGraphPin* LiveLinkSubjectInPin = EvaluateLiveLinkFrameFunction->FindPinChecked(TEXT("SubjectName"));
261 Вызывает CompilerContext.CopyPinLinksToIntermediate(*OriginalLiveLinkSubjectPin, *LiveLinkSubjectInPin)
264 Объявляет — UEdGraphPin* OriginalLiveLinkRolePin = GetLiveLinkRolePin();
265 Объявляет — UEdGraphPin* LiveLinkRoleInPin = EvaluateLiveLinkFrameFunction->FindPinChecked(TEXT("Role"));
266 Вызывает CompilerContext.CopyPinLinksToIntermediate(*OriginalLiveLinkRolePin, *LiveLinkRoleInPin)
269 Вызывает AddPins(CompilerContext, EvaluateLiveLinkFrameFunction)
272 Объявляет — UEdGraphPin* OriginalDataOutPin = FindPinChecked(UK2Node_EvaluateLiveLinkFrameHelper::LiveLinkDataResultPinName);
273 Объявляет — UEdGraphPin* FunctionDataOutPin = EvaluateLiveLinkFrameFunction->FindPinChecked(TEXT("OutBlueprintData"));
274 Объявляет — UEdGraphPin* FunctionReturnPin = EvaluateLiveLinkFrameFunction->FindPinChecked(UEdGraphSchema_K2::PN_ReturnValue);
275 Объявляет — UEdGraphPin* FunctionThenPin = EvaluateLiveLinkFrameFunction->GetThenPin();
278 Записывает в FunctionDataOutPin->PinType значение OriginalDataOutPin->PinType
279 Записывает в FunctionDataOutPin->PinType.PinSubCategoryObject значение OriginalDataOutPin->PinType.PinSubCategoryObject
282 Объявляет — UK2Node_IfThenElse* BranchNode = CompilerContext.SpawnIntermediateNode<UK2Node_IfThenElse>(this, SourceGraph);
283 Вызывает BranchNode->AllocateDefaultPins()
285 Вызывает FunctionThenPin->MakeLinkTo(BranchNode->GetExecPin())
286 Вызывает FunctionReturnPin->MakeLinkTo(BranchNode->GetConditionPin())
289 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetThenPin(), *(BranchNode->GetThenPin()))
290 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetFrameNotAvailablePin(), *(BranchNode->GetElsePin()))
291 Вызывает CompilerContext.MovePinLinksToIntermediate(*OriginalDataOutPin, *FunctionDataOutPin)
293 Вызывает BreakAllNodeLinks()
```

<a id="sym-75268"></a>

## UK2Node_EvaluateLiveLinkFrame::GetIconAndTint

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkFrame.cpp, строка 296 · function

```
FSlateIcon UK2Node_EvaluateLiveLinkFrame::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 296–301

```
298 Записывает в OutColor значение GetNodeTitleColor()
299 Объявляет — static FSlateIcon Icon(FAppStyle::GetAppStyleSetName(), "Kismet.AllClasses.FunctionIcon");
300 Возвращает Icon
```

<a id="sym-75269"></a>

## UK2Node_EvaluateLiveLinkFrame::PostReconstructNode

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkFrame.cpp, строка 303 · function

```
void UK2Node_EvaluateLiveLinkFrame::PostReconstructNode()
```

AST · строки 303–308

```
305 Вызывает Super::PostReconstructNode()
307 Вызывает RefreshDataOutputPinType()
```

<a id="sym-75270"></a>

## UK2Node_EvaluateLiveLinkFrame::EarlyValidation

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkFrame.cpp, строка 310 · function

```
void UK2Node_EvaluateLiveLinkFrame::EarlyValidation(class FCompilerResultsLog & MessageLog) const
```

AST · строки 310–358

```
312 Вызывает Super::EarlyValidation(MessageLog)
314 Объявляет — const UEdGraphPin* LiveLinkSubjectPin = GetLiveLinkSubjectPin();
315 Если (!LiveLinkSubjectPin)
317   Вызывает MessageLog.Error(*LOCTEXT("MissingPins", "Missing pins in @@").ToString(), this)
318   Завершает вызов без значения
321 Объявляет — TSubclassOf<ULiveLinkRole> Role = GetDefaultRolePinValue();
322 Если (Role.Get() == nullptr)
324   Вызывает MessageLog.Error(*LOCTEXT("NoLiveLinkRole", "No LiveLinkRole in @@").ToString(), this)
325   Завершает вызов без значения
328 Если (!IsRoleValidForEvaluation(Role))
330   Вызывает MessageLog.Error(*FText::Format(LOCTEXT("InvalidRoleClass", "Cannot EvaluateFrame for Role of type '{0}' in @@"), FText::FromString(Role->GetFName().ToString())).ToString(), this)
331   Завершает вызов без значения
334 Объявляет — UScriptStruct* DesiredOutputStruct = GetLiveLinkRoleOutputStructType();
335 Объявляет — UScriptStruct* ActualOutputStruct = GetReturnTypeForOutputDataStruct();
336 Если (DesiredOutputStruct != ActualOutputStruct)
338   Вызывает MessageLog.Error(*LOCTEXT("OutputPinDoNotMatches", "The output data pin does not match in @@").ToString(), this)
339   Завершает вызов без значения
342 Если (ActualOutputStruct != nullptr)
344   Объявляет — UEdGraphPin* ResultPin = GetResultingDataPin();
345   Если (ResultPin && ResultPin->LinkedTo.Num() > 0)
347     Перебор — for (UEdGraphPin* LinkPin : ResultPin->LinkedTo)
349       Объявляет — UScriptStruct* LinkType = Cast<UScriptStruct>(LinkPin->PinType.PinSubCategoryObject.Get());
350       Если (ActualOutputStruct != LinkType)
352         Вызывает MessageLog.Error(*LOCTEXT("OutputLinkPinDoNotMatches", "A linked pin data structure do not match the Live Link Role data structure in @@. Expected: @@.").ToString(), this, ActualOutputStruct)
353         Завершает вызов без значения
```

<a id="sym-75271"></a>

## UK2Node_EvaluateLiveLinkFrame::PreloadRequiredAssets

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkFrame.cpp, строка 360 · function

```
void UK2Node_EvaluateLiveLinkFrame::PreloadRequiredAssets()
```

Возвращает результат Super::PreloadRequiredAssets без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает Super::PreloadRequiredAssets()
```

<a id="sym-75272"></a>

## UK2Node_EvaluateLiveLinkFrame::NotifyPinConnectionListChanged

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkFrame.cpp, строка 365 · function

```
void UK2Node_EvaluateLiveLinkFrame::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 365–387

```
367 Вызывает Super::NotifyPinConnectionListChanged(Pin)
369 Объявляет — UEdGraphPin* LiveLinkRolePin = GetLiveLinkRolePin();
370 Если (Pin == GetResultingDataPin())
373   Объявляет — const bool bIsTypeAuthority = (LiveLinkRolePin->LinkedTo.Num() <= 0 && LiveLinkRolePin->DefaultObject == nullptr);
374   Если (bIsTypeAuthority)
376     Вызывает RefreshDataOutputPinType()
379 Иначе
379   Если (Pin == LiveLinkRolePin)
381     Объявляет — const bool bConnectionAdded = Pin->LinkedTo.Num() > 0;
382     Если (bConnectionAdded)
384       Вызывает RefreshDataOutputPinType()
```

<a id="sym-75273"></a>

## UK2Node_EvaluateLiveLinkFrame::GetDefaultRolePinValue

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkFrame.cpp, строка 389 · function

```
TSubclassOf<ULiveLinkRole> UK2Node_EvaluateLiveLinkFrame::GetDefaultRolePinValue() const
```

AST · строки 389–401

```
391 Объявляет — UEdGraphPin* LiveLinkRolePin = GetLiveLinkRolePin();
392 Если (LiveLinkRolePin && LiveLinkRolePin->DefaultObject != nullptr && LiveLinkRolePin->LinkedTo.Num() == 0)
394   Объявляет — UClass* ClassValue = Cast<UClass>(LiveLinkRolePin->DefaultObject);
395   Если (ClassValue && ClassValue->IsChildOf(ULiveLinkRole::StaticClass()))
397     Возвращает ClassValue
400 Возвращает nullptr
```

<a id="sym-75274"></a>

## UK2Node_EvaluateLiveLinkFrame::IsRoleValidForEvaluation

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_EvaluateLiveLinkFrame.cpp, строка 404 · function

```
bool UK2Node_EvaluateLiveLinkFrame::IsRoleValidForEvaluation(TSubclassOf<ULiveLinkRole> InRoleClass) const
```

AST · строки 404–407

```
406 Возвращает InRoleClass.Get() && !InRoleClass->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_HideDropDown)
```

<a id="sym-75275"></a>

## UK2Node_UpdateVirtualSubjectDataBase::GetStructTypeFromBlueprint

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataBase.cpp, строка 23 · function

```
UScriptStruct * UK2Node_UpdateVirtualSubjectDataBase::GetStructTypeFromBlueprint() const
```

AST · строки 23–46

```
25 Если (HasValidBlueprint())
27   Объявляет — UBlueprint* Blueprint = GetBlueprint();
28   Если (Blueprint->GeneratedClass.Get()->IsChildOf(ULiveLinkBlueprintVirtualSubject::StaticClass()))
30     Если (Blueprint->GeneratedClass->bLayoutChanging)
33       Возвращает nullptr
36     Если (const TSubclassOf<ULiveLinkRole> RoleClass = Blueprint->GeneratedClass->GetDefaultObject<ULiveLinkBlueprintVirtualSubject>()->GetRole())
38       Если (ULiveLinkRole* Role = RoleClass->GetDefaultObject<ULiveLinkRole>())
40         Возвращает GetStructTypeFromRole(Role)
45 Возвращает nullptr
```

<a id="sym-75276"></a>

## UK2Node_UpdateVirtualSubjectDataBase::AllocateDefaultPins

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataBase.cpp, строка 48 · function

```
void UK2Node_UpdateVirtualSubjectDataBase::AllocateDefaultPins()
```

AST · строки 48–66

```
50 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
53 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
54 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Then)
58 Объявляет — UScriptStruct* DataStructType = GetStructTypeFromBlueprint();
59 Объявляет — FName PinCategory = (DataStructType == nullptr) ? UEdGraphSchema_K2::PC_Wildcard : UEdGraphSchema_K2::PC_Struct;
60 Объявляет — UEdGraphPin* LiveLinkStructPin = CreatePin(EGPD_Input, PinCategory, DataStructType, LiveLinkStructPinName);
61 Записывает в LiveLinkStructPin->PinFriendlyName значение GetStructPinName()
62 Вызывает SetPinToolTip(*LiveLinkStructPin, LiveLinkStructPinDescription)
65 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-75277"></a>

## UK2Node_UpdateVirtualSubjectDataBase::GetNodeTitle

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataBase.cpp, строка 68 · function

```
FText UK2Node_UpdateVirtualSubjectDataBase::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Update Virtual Subject Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает LOCTEXT("NodeTitle", "Update Virtual Subject Data")
```

<a id="sym-75278"></a>

## UK2Node_UpdateVirtualSubjectDataBase::GetTooltipText

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataBase.cpp, строка 73 · function

```
FText UK2Node_UpdateVirtualSubjectDataBase::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Updates the data for a specified Virtual Subject.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает LOCTEXT("NodeTooltip", "Updates the data for a specified Virtual Subject.")
```

<a id="sym-75279"></a>

## UK2Node_UpdateVirtualSubjectDataBase::ExpandNode

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataBase.cpp, строка 78 · function

```
void UK2Node_UpdateVirtualSubjectDataBase::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 78–98

```
80 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
82 Объявляет — UK2Node_CallFunction* InternalFunction = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
83 Вызывает InternalFunction->FunctionReference.SetSelfMember(GetUpdateFunctionName())
84 Вызывает InternalFunction->AllocateDefaultPins()
85 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetExecPin(), *(InternalFunction->GetExecPin()))
86 Вызывает CompilerContext.MovePinLinksToIntermediate(*GetThenPin(), *(InternalFunction->GetThenPin()))
89 Объявляет — UEdGraphPin* LiveLinkStructPin = GetLiveLinkStructPin();
90 Объявляет — UEdGraphPin* InStructPin = InternalFunction->FindPinChecked(TEXT("InStruct"));
91 Записывает в InStructPin->PinType значение LiveLinkStructPin->PinType
92 Вызывает CompilerContext.MovePinLinksToIntermediate(*LiveLinkStructPin, *InStructPin)
95 Вызывает AddPins(CompilerContext, InternalFunction)
97 Вызывает BreakAllNodeLinks()
```

<a id="sym-75280"></a>

## UK2Node_UpdateVirtualSubjectDataBase::GetIconAndTint

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataBase.cpp, строка 100 · function

```
FSlateIcon UK2Node_UpdateVirtualSubjectDataBase::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 100–105

```
102 Записывает в OutColor значение GetNodeTitleColor()
103 Объявляет — static const FSlateIcon Icon(FAppStyle::GetAppStyleSetName(), "Kismet.AllClasses.FunctionIcon");
104 Возвращает Icon
```

<a id="sym-75281"></a>

## UK2Node_UpdateVirtualSubjectDataBase::IsCompatibleWithGraph

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataBase.cpp, строка 107 · function

```
bool UK2Node_UpdateVirtualSubjectDataBase::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

AST · строки 107–119

```
110 Если (CanCreateUnderSpecifiedSchema(TargetGraph->GetSchema()))
113   Если (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(TargetGraph))
115     Возвращает Blueprint->ParentClass != nullptr && Blueprint->ParentClass->IsChildOf(ULiveLinkBlueprintVirtualSubject::StaticClass())
118 Возвращает false
```

<a id="sym-75282"></a>

## UK2Node_UpdateVirtualSubjectDataBase::GetMenuActions

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataBase.cpp, строка 121 · function

```
void UK2Node_UpdateVirtualSubjectDataBase::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 121–139

```
127 Объявляет — UClass* ActionKey = GetClass();
132 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
134   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
135   Вызывает check(NodeSpawner != nullptr)
137   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-75283"></a>

## UK2Node_UpdateVirtualSubjectDataBase::GetMenuCategory

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataBase.cpp, строка 141 · function

```
FText UK2Node_UpdateVirtualSubjectDataBase::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "MenuCategory", "LiveLink". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает LOCTEXT("MenuCategory", "LiveLink")
```

<a id="sym-75284"></a>

## UK2Node_UpdateVirtualSubjectDataBase::IsConnectionDisallowed

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataBase.cpp, строка 146 · function

```
bool UK2Node_UpdateVirtualSubjectDataBase::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 146–149

```
148 Возвращает false
```

<a id="sym-75285"></a>

## UK2Node_UpdateVirtualSubjectDataBase::EarlyValidation

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataBase.cpp, строка 151 · function

```
void UK2Node_UpdateVirtualSubjectDataBase::EarlyValidation(class FCompilerResultsLog & MessageLog) const
```

AST · строки 151–162

```
153 Вызывает Super::EarlyValidation(MessageLog)
155 Если (UEdGraphPin* StructPin = GetLiveLinkStructPin())
157   Если (!StructPin->HasAnyConnections() && !StructPin->SubPins.Num())
159     Вызывает MessageLog.Error(*LOCTEXT("StructNoConnectionError", "Pin @@ requires a connection or needs to be expanded.").ToString(), StructPin)
```

<a id="sym-75286"></a>

## UK2Node_UpdateVirtualSubjectDataBase::GetLiveLinkStructPin

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataBase.cpp, строка 164 · function

```
UEdGraphPin * UK2Node_UpdateVirtualSubjectDataBase::GetLiveLinkStructPin() const
```

AST · строки 164–169

```
166 Объявляет — UEdGraphPin* Pin = FindPinChecked(LiveLinkStructPinName);
167 Вызывает check(Pin == nullptr || Pin->Direction == EGPD_Input)
168 Возвращает Pin
```

<a id="sym-75287"></a>

## UK2Node_UpdateVirtualSubjectDataBase::SetPinToolTip

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataBase.cpp, строка 171 · function

```
void UK2Node_UpdateVirtualSubjectDataBase::SetPinToolTip(UEdGraphPin & InOutMutatablePin,const FText & InPinDescription) const
```

AST · строки 171–183

```
173 Записывает в InOutMutatablePin.PinToolTip значение UEdGraphSchema_K2::TypeToText(InOutMutatablePin.PinType).ToString()
175 Объявляет — UEdGraphSchema_K2 const* const K2Schema = Cast<const UEdGraphSchema_K2>(GetSchema());
176 Если (K2Schema != nullptr)
178   Обновляет InOutMutatablePin.PinToolTip операцией += с TEXT(" ")
179   Обновляет InOutMutatablePin.PinToolTip операцией += с K2Schema->GetPinDisplayName(&InOutMutatablePin).ToString()
182 Обновляет InOutMutatablePin.PinToolTip операцией += с FString(TEXT("\n")) + InPinDescription.ToString()
```

<a id="sym-75288"></a>

## UK2Node_UpdateVirtualSubjectStaticData::GetNodeTitle

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataTyped.cpp, строка 18 · function

```
FText UK2Node_UpdateVirtualSubjectStaticData::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle_Static", "Update Virtual Subject Static Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("NodeTitle_Static", "Update Virtual Subject Static Data")
```

<a id="sym-75289"></a>

## UK2Node_UpdateVirtualSubjectStaticData::GetStructTypeFromRole

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataTyped.cpp, строка 23 · function

```
UScriptStruct * UK2Node_UpdateVirtualSubjectStaticData::GetStructTypeFromRole(ULiveLinkRole * Role) const
```

AST · строки 23–27

```
25 Вызывает check(Role)
26 Возвращает Role->GetStaticDataStruct()
```

<a id="sym-75290"></a>

## UK2Node_UpdateVirtualSubjectStaticData::GetUpdateFunctionName

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataTyped.cpp, строка 29 · function

```
FName UK2Node_UpdateVirtualSubjectStaticData::GetUpdateFunctionName() const
```

Возвращает результат GET_FUNCTION_NAME_CHECKED с аргументами ULiveLinkBlueprintVirtualSubject, UpdateVirtualSubjectStaticData_Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает GET_FUNCTION_NAME_CHECKED(ULiveLinkBlueprintVirtualSubject, UpdateVirtualSubjectStaticData_Internal)
```

<a id="sym-75291"></a>

## UK2Node_UpdateVirtualSubjectStaticData::GetStructPinName

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataTyped.cpp, строка 34 · function

```
FText UK2Node_UpdateVirtualSubjectStaticData::GetStructPinName() const
```

Возвращает результат LOCTEXT с аргументами "StaticPinName", "Static Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает LOCTEXT("StaticPinName", "Static Data")
```

<a id="sym-75292"></a>

## UK2Node_UpdateVirtualSubjectFrameData::AllocateDefaultPins

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataTyped.cpp, строка 39 · function

```
void UK2Node_UpdateVirtualSubjectFrameData::AllocateDefaultPins()
```

AST · строки 39–49

```
42 Вызывает Super::AllocateDefaultPins()
45 Объявляет — UEdGraphPin* StampTimePin = CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Boolean, UK2Node_UpdateVirtualSubjectFrameData::LiveLinkTimestampFramePinName);
46 Записывает в StampTimePin->PinFriendlyName значение LOCTEXT("LiveLinkTimestampFramePin", "Timestamp Frame")
47 Записывает в StampTimePin->DefaultValue значение FString(TEXT("true"))
48 Вызывает SetPinToolTip(*StampTimePin, LOCTEXT("LiveLinkTimestampFramePinDescription", "Whether to timestamp frame data internally"))
```

<a id="sym-75293"></a>

## UK2Node_UpdateVirtualSubjectFrameData::GetNodeTitle

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataTyped.cpp, строка 51 · function

```
FText UK2Node_UpdateVirtualSubjectFrameData::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle_Frame", "Update Virtual Subject Frame Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает LOCTEXT("NodeTitle_Frame", "Update Virtual Subject Frame Data")
```

<a id="sym-75294"></a>

## UK2Node_UpdateVirtualSubjectFrameData::GetStructTypeFromRole

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataTyped.cpp, строка 56 · function

```
UScriptStruct * UK2Node_UpdateVirtualSubjectFrameData::GetStructTypeFromRole(ULiveLinkRole * Role) const
```

AST · строки 56–60

```
58 Вызывает check(Role)
59 Возвращает Role->GetFrameDataStruct()
```

<a id="sym-75295"></a>

## UK2Node_UpdateVirtualSubjectFrameData::GetUpdateFunctionName

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataTyped.cpp, строка 62 · function

```
FName UK2Node_UpdateVirtualSubjectFrameData::GetUpdateFunctionName() const
```

Возвращает результат GET_FUNCTION_NAME_CHECKED с аргументами ULiveLinkBlueprintVirtualSubject, UpdateVirtualSubjectFrameData_Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает GET_FUNCTION_NAME_CHECKED(ULiveLinkBlueprintVirtualSubject, UpdateVirtualSubjectFrameData_Internal)
```

<a id="sym-75296"></a>

## UK2Node_UpdateVirtualSubjectFrameData::GetStructPinName

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataTyped.cpp, строка 67 · function

```
FText UK2Node_UpdateVirtualSubjectFrameData::GetStructPinName() const
```

Возвращает результат LOCTEXT с аргументами "FramePinName", "Frame Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает LOCTEXT("FramePinName", "Frame Data")
```

<a id="sym-75297"></a>

## UK2Node_UpdateVirtualSubjectFrameData::AddPins

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataTyped.cpp, строка 72 · function

```
void UK2Node_UpdateVirtualSubjectFrameData::AddPins(FKismetCompilerContext & CompilerContext,UK2Node_CallFunction * UpdateVirtualSubjectDataFunction) const
```

AST · строки 72–77

```
74 Объявляет — UEdGraphPin* InPinSwitch = FindPinChecked(UK2Node_UpdateVirtualSubjectFrameData::LiveLinkTimestampFramePinName);
75 Объявляет — UEdGraphPin* TimestampPin = UpdateVirtualSubjectDataFunction->FindPinChecked(TEXT("bInShouldStampCurrentTime"));
76 Вызывает CompilerContext.CopyPinLinksToIntermediate(*InPinSwitch, *TimestampPin)
```

<a id="sym-75298"></a>

## UK2Node_UpdateVirtualSubjectStaticData::GetNodeTitle

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataTyped.h, строка 18 · prototype

```
UE_API FText UK2Node_UpdateVirtualSubjectStaticData::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75288)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-75299"></a>

## UK2Node_UpdateVirtualSubjectStaticData::GetStructTypeFromRole

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataTyped.h, строка 24 · prototype

```
UE_API UScriptStruct * UK2Node_UpdateVirtualSubjectStaticData::GetStructTypeFromRole(ULiveLinkRole * Role) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75289)

Комментарий исходника

```
~ Begin UK2Node_UpdateVirtualSubjectDataBase interface
```

<a id="sym-75300"></a>

## UK2Node_UpdateVirtualSubjectStaticData::GetUpdateFunctionName

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataTyped.h, строка 25 · prototype

```
UE_API FName UK2Node_UpdateVirtualSubjectStaticData::GetUpdateFunctionName() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75290)

<a id="sym-75301"></a>

## UK2Node_UpdateVirtualSubjectStaticData::GetStructPinName

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataTyped.h, строка 26 · prototype

```
UE_API FText UK2Node_UpdateVirtualSubjectStaticData::GetStructPinName() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75291)

<a id="sym-75302"></a>

## UK2Node_UpdateVirtualSubjectStaticData::AddPins

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataTyped.h, строка 27 · function

```
void UK2Node_UpdateVirtualSubjectStaticData::AddPins(FKismetCompilerContext & CompilerContext,UK2Node_CallFunction * UpdateVirtualSubjectDataFunction) const
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-75303"></a>

## UK2Node_UpdateVirtualSubjectFrameData::AllocateDefaultPins

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataTyped.h, строка 39 · prototype

```
UE_API void UK2Node_UpdateVirtualSubjectFrameData::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0076.md#sym-75292)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-75304"></a>

## UK2Node_UpdateVirtualSubjectFrameData::GetNodeTitle

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataTyped.h, строка 40 · prototype

```
UE_API FText UK2Node_UpdateVirtualSubjectFrameData::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75293)

<a id="sym-75305"></a>

## UK2Node_UpdateVirtualSubjectFrameData::GetStructTypeFromRole

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataTyped.h, строка 46 · prototype

```
UE_API UScriptStruct * UK2Node_UpdateVirtualSubjectFrameData::GetStructTypeFromRole(ULiveLinkRole * Role) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75294)

Комментарий исходника

```
~ Begin UK2Node_UpdateVirtualSubjectDataBase interface
```

<a id="sym-75306"></a>

## UK2Node_UpdateVirtualSubjectFrameData::GetUpdateFunctionName

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataTyped.h, строка 47 · prototype

```
UE_API FName UK2Node_UpdateVirtualSubjectFrameData::GetUpdateFunctionName() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75295)

<a id="sym-75307"></a>

## UK2Node_UpdateVirtualSubjectFrameData::GetStructPinName

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataTyped.h, строка 48 · prototype

```
UE_API FText UK2Node_UpdateVirtualSubjectFrameData::GetStructPinName() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75296)

<a id="sym-75308"></a>

## UK2Node_UpdateVirtualSubjectFrameData::AddPins

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataTyped.h, строка 49 · prototype

```
UE_API void UK2Node_UpdateVirtualSubjectFrameData::AddPins(FKismetCompilerContext & CompilerContext,UK2Node_CallFunction * UpdateVirtualSubjectDataFunction) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75297)

<a id="sym-75309"></a>

## UK2Node_UpdateVirtualSubjectFrameData::GetTimestampFramePin

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/K2Node_UpdateVirtualSubjectDataTyped.h, строка 53 · prototype

```
UE_API UEdGraphPin * UK2Node_UpdateVirtualSubjectFrameData::GetTimestampFramePin() const
```

Комментарий исходника

```
Returns the Timestamp pin
```

<a id="sym-75310"></a>

## IMPLEMENT_MODULE

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Private/LiveLinkGraphNodeModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,LiveLinkGraphNode)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-75311"></a>

## UAnimGraphNode_LiveLinkPose::GetNodeTitle

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/AnimGraphNode_LiveLinkPose.h, строка 24 · prototype

```
UE_API FText UAnimGraphNode_LiveLinkPose::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75220)

Комментарий исходника

```
~ UEdGraphNode interface
```

<a id="sym-75312"></a>

## UAnimGraphNode_LiveLinkPose::GetTooltipText

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/AnimGraphNode_LiveLinkPose.h, строка 25 · prototype

```
UE_API FText UAnimGraphNode_LiveLinkPose::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75221)

<a id="sym-75313"></a>

## UAnimGraphNode_LiveLinkPose::GetMenuCategory

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/AnimGraphNode_LiveLinkPose.h, строка 26 · prototype

```
UE_API FText UAnimGraphNode_LiveLinkPose::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75222)

<a id="sym-75314"></a>

## UAnimGraphNode_LiveLinkPose::ConvertDeprecatedNode

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/AnimGraphNode_LiveLinkPose.h, строка 30 · prototype

```
UE_API void UAnimGraphNode_LiveLinkPose::ConvertDeprecatedNode(UEdGraph * Graph,bool bOnlySafeChanges)
```

[Разбор связанной реализации](symbols-0076.md#sym-75223)

Комментарий исходника

```
~ Begin UK2Node interface
```

<a id="sym-75315"></a>

## UAnimGraphNode_LiveLinkPose::GetOutputLinkAttributes

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/AnimGraphNode_LiveLinkPose.h, строка 31 · prototype

```
UE_API void UAnimGraphNode_LiveLinkPose::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75226)

<a id="sym-75316"></a>

## UK2Node_EvaluateLiveLinkFrame::AllocateDefaultPins

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 28 · prototype

```
UE_API void UK2Node_EvaluateLiveLinkFrame::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0076.md#sym-75251)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-75317"></a>

## UK2Node_EvaluateLiveLinkFrame::PinDefaultValueChanged

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 29 · prototype

```
UE_API void UK2Node_EvaluateLiveLinkFrame::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0076.md#sym-75261)

<a id="sym-75318"></a>

## UK2Node_EvaluateLiveLinkFrame::GetTooltipText

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 30 · prototype

```
UE_API FText UK2Node_EvaluateLiveLinkFrame::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75262)

<a id="sym-75319"></a>

## UK2Node_EvaluateLiveLinkFrame::ExpandNode

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 31 · prototype

```
UE_API void UK2Node_EvaluateLiveLinkFrame::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0076.md#sym-75267)

<a id="sym-75320"></a>

## UK2Node_EvaluateLiveLinkFrame::GetIconAndTint

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 32 · prototype

```
UE_API FSlateIcon UK2Node_EvaluateLiveLinkFrame::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75268)

<a id="sym-75321"></a>

## UK2Node_EvaluateLiveLinkFrame::PostReconstructNode

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 33 · prototype

```
UE_API void UK2Node_EvaluateLiveLinkFrame::PostReconstructNode()
```

[Разбор связанной реализации](symbols-0076.md#sym-75269)

<a id="sym-75322"></a>

## UK2Node_EvaluateLiveLinkFrame::IsNodeSafeToIgnore

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 37 · function

```
bool UK2Node_EvaluateLiveLinkFrame::IsNodeSafeToIgnore() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-75323"></a>

## UK2Node_EvaluateLiveLinkFrame::ReallocatePinsDuringReconstruction

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 38 · prototype

```
UE_API void UK2Node_EvaluateLiveLinkFrame::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

[Разбор связанной реализации](symbols-0076.md#sym-75257)

<a id="sym-75324"></a>

## UK2Node_EvaluateLiveLinkFrame::GetMenuActions

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 39 · prototype

```
UE_API void UK2Node_EvaluateLiveLinkFrame::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75258)

<a id="sym-75325"></a>

## UK2Node_EvaluateLiveLinkFrame::GetMenuCategory

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 40 · prototype

```
UE_API FText UK2Node_EvaluateLiveLinkFrame::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75259)

<a id="sym-75326"></a>

## UK2Node_EvaluateLiveLinkFrame::IsConnectionDisallowed

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 41 · prototype

```
UE_API bool UK2Node_EvaluateLiveLinkFrame::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75260)

<a id="sym-75327"></a>

## UK2Node_EvaluateLiveLinkFrame::EarlyValidation

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 42 · prototype

```
UE_API void UK2Node_EvaluateLiveLinkFrame::EarlyValidation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75270)

<a id="sym-75328"></a>

## UK2Node_EvaluateLiveLinkFrame::PreloadRequiredAssets

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 43 · prototype

```
UE_API void UK2Node_EvaluateLiveLinkFrame::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-0076.md#sym-75271)

<a id="sym-75329"></a>

## UK2Node_EvaluateLiveLinkFrame::NotifyPinConnectionListChanged

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 44 · prototype

```
UE_API void UK2Node_EvaluateLiveLinkFrame::NotifyPinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0076.md#sym-75272)

<a id="sym-75330"></a>

## UK2Node_EvaluateLiveLinkFrame::GetReturnTypeForOutputDataStruct

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 48 · prototype

```
UE_API UScriptStruct * UK2Node_EvaluateLiveLinkFrame::GetReturnTypeForOutputDataStruct() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75255)

Комментарий исходника

```
Get the return types of our struct
```

<a id="sym-75331"></a>

## UK2Node_EvaluateLiveLinkFrame::GetLiveLinkRolePin

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 51 · prototype

```
UE_API UEdGraphPin * UK2Node_EvaluateLiveLinkFrame::GetLiveLinkRolePin() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75263)

Комментарий исходника

```
Get the Live Link Role input pin
```

<a id="sym-75332"></a>

## UK2Node_EvaluateLiveLinkFrame::GetLiveLinkSubjectPin

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 54 · prototype

```
UE_API UEdGraphPin * UK2Node_EvaluateLiveLinkFrame::GetLiveLinkSubjectPin() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75264)

Комментарий исходника

```
Get the Live Link Subject input pin
```

<a id="sym-75333"></a>

## UK2Node_EvaluateLiveLinkFrame::GetFrameNotAvailablePin

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 57 · prototype

```
UE_API UEdGraphPin * UK2Node_EvaluateLiveLinkFrame::GetFrameNotAvailablePin() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75265)

Комментарий исходника

```
Get the exec output pin for when no frame is available for the desired role
```

<a id="sym-75334"></a>

## UK2Node_EvaluateLiveLinkFrame::GetResultingDataPin

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 60 · prototype

```
UE_API UEdGraphPin * UK2Node_EvaluateLiveLinkFrame::GetResultingDataPin() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75266)

Комментарий исходника

```
Get the result output pin
```

<a id="sym-75335"></a>

## UK2Node_EvaluateLiveLinkFrame::GetLiveLinkRoleOutputStructType

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 63 · prototype

```
UE_API UScriptStruct * UK2Node_EvaluateLiveLinkFrame::GetLiveLinkRoleOutputStructType() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75256)

Комментарий исходника

```
Get the type that the Live Link Role evaluates to to return
```

<a id="sym-75336"></a>

## UK2Node_EvaluateLiveLinkFrame::GetLiveLinkRoleOutputFrameStructType

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 64 · prototype

```
UE_API UScriptStruct * UK2Node_EvaluateLiveLinkFrame::GetLiveLinkRoleOutputFrameStructType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-75337"></a>

## UK2Node_EvaluateLiveLinkFrame::GetEvaluateFunctionName

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 69 · prototype

```
FName UK2Node_EvaluateLiveLinkFrame::GetEvaluateFunctionName() const
```

Явное объявление · строки 69–69

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-75338"></a>

## UK2Node_EvaluateLiveLinkFrame::AddPins

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 72 · prototype

```
void UK2Node_EvaluateLiveLinkFrame::AddPins(FKismetCompilerContext & CompilerContext,UK2Node_CallFunction * EvaluateLiveLinkFrameFunction)
```

Явное объявление · строки 72–72

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-75339"></a>

## UK2Node_EvaluateLiveLinkFrame::SetPinToolTip

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 81 · prototype

```
UE_API void UK2Node_EvaluateLiveLinkFrame::SetPinToolTip(UEdGraphPin & InOutMutatablePin,const FText & InPinDescription) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75252)

Комментарий исходника

```
Takes the specified "MutatablePin" and sets its 'PinToolTip' field (according
to the specified description)

@param   MutatablePin	The pin you want to set tool-tip text on
@param   PinDescription	A string describing the pin's purpose
```

<a id="sym-75340"></a>

## UK2Node_EvaluateLiveLinkFrame::SetReturnTypeForOutputStruct

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 84 · prototype

```
UE_API void UK2Node_EvaluateLiveLinkFrame::SetReturnTypeForOutputStruct(UScriptStruct * InClass)
```

[Разбор связанной реализации](symbols-0076.md#sym-75254)

Комментарий исходника

```
Set the return type of our structs
```

<a id="sym-75341"></a>

## UK2Node_EvaluateLiveLinkFrame::RefreshDataOutputPinType

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 87 · prototype

```
UE_API void UK2Node_EvaluateLiveLinkFrame::RefreshDataOutputPinType()
```

[Разбор связанной реализации](symbols-0076.md#sym-75253)

Комментарий исходника

```
Queries for the authoritative return type, then modifies the return pin to match
```

<a id="sym-75342"></a>

## UK2Node_EvaluateLiveLinkFrame::GetDefaultRolePinValue

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 89 · prototype

```
UE_API TSubclassOf<ULiveLinkRole> UK2Node_EvaluateLiveLinkFrame::GetDefaultRolePinValue() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75273)

<a id="sym-75343"></a>

## UK2Node_EvaluateLiveLinkFrame::IsRoleValidForEvaluation

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_EvaluateLiveLinkFrame.h, строка 92 · prototype

```
UE_API bool UK2Node_EvaluateLiveLinkFrame::IsRoleValidForEvaluation(TSubclassOf<ULiveLinkRole> InRoleClass) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75274)

Комментарий исходника

```
Verify if selected role class is valid for evaluation
```

<a id="sym-75344"></a>

## UK2Node_UpdateVirtualSubjectDataBase::AllocateDefaultPins

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_UpdateVirtualSubjectDataBase.h, строка 27 · prototype

```
UE_API void UK2Node_UpdateVirtualSubjectDataBase::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0076.md#sym-75276)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-75345"></a>

## UK2Node_UpdateVirtualSubjectDataBase::GetNodeTitle

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_UpdateVirtualSubjectDataBase.h, строка 28 · prototype

```
UE_API FText UK2Node_UpdateVirtualSubjectDataBase::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75277)

<a id="sym-75346"></a>

## UK2Node_UpdateVirtualSubjectDataBase::GetTooltipText

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_UpdateVirtualSubjectDataBase.h, строка 29 · prototype

```
UE_API FText UK2Node_UpdateVirtualSubjectDataBase::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75278)

<a id="sym-75347"></a>

## UK2Node_UpdateVirtualSubjectDataBase::ExpandNode

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_UpdateVirtualSubjectDataBase.h, строка 30 · prototype

```
UE_API void UK2Node_UpdateVirtualSubjectDataBase::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0076.md#sym-75279)

<a id="sym-75348"></a>

## UK2Node_UpdateVirtualSubjectDataBase::GetIconAndTint

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_UpdateVirtualSubjectDataBase.h, строка 31 · prototype

```
UE_API FSlateIcon UK2Node_UpdateVirtualSubjectDataBase::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75280)

<a id="sym-75349"></a>

## UK2Node_UpdateVirtualSubjectDataBase::IsCompatibleWithGraph

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_UpdateVirtualSubjectDataBase.h, строка 32 · prototype

```
UE_API bool UK2Node_UpdateVirtualSubjectDataBase::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75281)

<a id="sym-75350"></a>

## UK2Node_UpdateVirtualSubjectDataBase::IsNodeSafeToIgnore

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_UpdateVirtualSubjectDataBase.h, строка 36 · function

```
bool UK2Node_UpdateVirtualSubjectDataBase::IsNodeSafeToIgnore() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-75351"></a>

## UK2Node_UpdateVirtualSubjectDataBase::GetMenuActions

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_UpdateVirtualSubjectDataBase.h, строка 37 · prototype

```
UE_API void UK2Node_UpdateVirtualSubjectDataBase::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75282)

<a id="sym-75352"></a>

## UK2Node_UpdateVirtualSubjectDataBase::GetMenuCategory

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_UpdateVirtualSubjectDataBase.h, строка 38 · prototype

```
UE_API FText UK2Node_UpdateVirtualSubjectDataBase::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75283)

<a id="sym-75353"></a>

## UK2Node_UpdateVirtualSubjectDataBase::IsConnectionDisallowed

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_UpdateVirtualSubjectDataBase.h, строка 39 · prototype

```
UE_API bool UK2Node_UpdateVirtualSubjectDataBase::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75284)

<a id="sym-75354"></a>

## UK2Node_UpdateVirtualSubjectDataBase::EarlyValidation

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_UpdateVirtualSubjectDataBase.h, строка 40 · prototype

```
UE_API void UK2Node_UpdateVirtualSubjectDataBase::EarlyValidation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75285)

<a id="sym-75355"></a>

## UK2Node_UpdateVirtualSubjectDataBase::GetLiveLinkStructPin

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_UpdateVirtualSubjectDataBase.h, строка 44 · prototype

```
UE_API UEdGraphPin * UK2Node_UpdateVirtualSubjectDataBase::GetLiveLinkStructPin() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75286)

Комментарий исходника

```
Get the Live Link Struct input pin
```

<a id="sym-75356"></a>

## UK2Node_UpdateVirtualSubjectDataBase::SetPinToolTip

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_UpdateVirtualSubjectDataBase.h, строка 54 · prototype

```
UE_API void UK2Node_UpdateVirtualSubjectDataBase::SetPinToolTip(UEdGraphPin & InOutMutatablePin,const FText & InPinDescription) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75287)

Комментарий исходника

```
Takes the specified "MutatablePin" and sets its 'PinToolTip' field (according
to the specified description)

@param   MutatablePin	The pin you want to set tool-tip text on
@param   PinDescription	A string describing the pin's purpose
```

<a id="sym-75357"></a>

## UK2Node_UpdateVirtualSubjectDataBase::GetStructTypeFromRole

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_UpdateVirtualSubjectDataBase.h, строка 57 · prototype

```
UScriptStruct * UK2Node_UpdateVirtualSubjectDataBase::GetStructTypeFromRole(ULiveLinkRole * Role) const
```

Явное объявление · строки 57–57

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-75358"></a>

## UK2Node_UpdateVirtualSubjectDataBase::GetUpdateFunctionName

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_UpdateVirtualSubjectDataBase.h, строка 60 · prototype

```
FName UK2Node_UpdateVirtualSubjectDataBase::GetUpdateFunctionName() const
```

Явное объявление · строки 60–60

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-75359"></a>

## UK2Node_UpdateVirtualSubjectDataBase::GetStructPinName

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_UpdateVirtualSubjectDataBase.h, строка 63 · prototype

```
FText UK2Node_UpdateVirtualSubjectDataBase::GetStructPinName() const
```

Явное объявление · строки 63–63

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-75360"></a>

## UK2Node_UpdateVirtualSubjectDataBase::AddPins

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_UpdateVirtualSubjectDataBase.h, строка 66 · prototype

```
void UK2Node_UpdateVirtualSubjectDataBase::AddPins(FKismetCompilerContext & CompilerContext,UK2Node_CallFunction * UpdateVirtualSubjectDataFunction) const
```

Явное объявление · строки 66–66

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-75361"></a>

## UK2Node_UpdateVirtualSubjectDataBase::GetStructTypeFromBlueprint

Plugins/Animation/LiveLink/Source/LiveLinkGraphNode/Public/K2Node_UpdateVirtualSubjectDataBase.h, строка 71 · prototype

```
UE_API UScriptStruct * UK2Node_UpdateVirtualSubjectDataBase::GetStructTypeFromBlueprint() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75275)

Комментарий исходника

```
Returns the Struct type associated to the role
```

<a id="sym-75362"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/LiveLinkMovieSceneModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogLiveLinkMovieScene)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-75363"></a>

## IMPLEMENT_MODULE

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/LiveLinkMovieSceneModule.cpp, строка 11 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,LiveLinkMovieScene)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-75364"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/LiveLinkMovieScenePrivate.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLiveLinkMovieScene,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-75365"></a>

## FMovieSceneLiveLinkEnumHandler::CreateChannels

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkEnumHandler.cpp, строка 16 · function

```
void FMovieSceneLiveLinkEnumHandler::CreateChannels(const UScriptStruct & InStruct,int32 InElementCount)
```

AST · строки 16–33

```
18 Объявляет — FProperty* FoundProperty = PropertyBinding.GetProperty(InStruct);
19 Вызывает check(InElementCount > 0)
21 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(FoundProperty))
23   Вызывает check(ArrayProperty->Inner->IsA<FEnumProperty>())
25 Иначе
27   Вызывает check(FoundProperty->IsA<FEnumProperty>())
30 Вызывает PropertyStorage->ByteChannel.SetNum(InElementCount)
31 Записывает в ElementCount значение InElementCount
32 Вызывает Keys.SetNum(ElementCount)
```

<a id="sym-75366"></a>

## FMovieSceneLiveLinkEnumHandler::RecordFrame

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkEnumHandler.cpp, строка 35 · function

```
void FMovieSceneLiveLinkEnumHandler::RecordFrame(const FFrameNumber & InFrameNumber,const UScriptStruct & InStruct,const FLiveLinkBaseFrameData * InFrameData)
```

AST · строки 35–49

```
37 Если (InFrameData != nullptr)
39   Цикл — for (int32 i = 0; i < ElementCount; ++i)
41     Объявляет — const int64 NewValue = PropertyBinding.GetCurrentValueForEnumAt(i, InStruct, InFrameData);
43     Объявляет — FLiveLinkPropertyKey<int64> Key;
44     Записывает в Key.Time значение InFrameNumber
45     Записывает в Key.Value значение NewValue
46     Вызывает Keys[i].Add(Key)
```

<a id="sym-75367"></a>

## FMovieSceneLiveLinkEnumHandler::Finalize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkEnumHandler.cpp, строка 51 · function

```
void FMovieSceneLiveLinkEnumHandler::Finalize(bool bInReduceKeys,const FKeyDataOptimizationParams & InOptimizationParams)
```

AST · строки 51–66

```
53 Цикл — for (int32 i = 0; i < Keys.Num(); ++i)
55   Объявляет — const TArray<FLiveLinkPropertyKey<int64>>& ElementKeys = Keys[i];
56   Перебор — for (const FLiveLinkPropertyKey<int64>& Key : ElementKeys)
58     Вызывает PropertyStorage->ByteChannel[i].GetData().AddKey(Key.Time, Key.Value)
62 Если (bInReduceKeys)
```

<a id="sym-75368"></a>

## FMovieSceneLiveLinkEnumHandler::InitializeFromExistingChannels

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkEnumHandler.cpp, строка 68 · function

```
void FMovieSceneLiveLinkEnumHandler::InitializeFromExistingChannels(const UScriptStruct & InStruct)
```

AST · строки 68–85

```
70 Записывает в ElementCount значение PropertyStorage->ByteChannel.Num()
71 Вызывает check(ElementCount > 0)
73 Объявляет — FProperty* FoundProperty = PropertyBinding.GetProperty(InStruct);
74 Если (FoundProperty)
76   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(FoundProperty))
78     Вызывает check(ArrayProperty->Inner->IsA<FEnumProperty>())
80   Иначе
82     Вызывает check(FoundProperty->IsA<FEnumProperty>())
```

<a id="sym-75369"></a>

## FMovieSceneLiveLinkEnumHandler::FillFrame

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkEnumHandler.cpp, строка 87 · function

```
void FMovieSceneLiveLinkEnumHandler::FillFrame(int32 InKeyIndex,const FLiveLinkWorldTime & InWorldTime,const TOptional<FQualifiedFrameTime> & InTimecodeTime,const UScriptStruct & InStruct,FLiveLinkBaseFrameData * OutFrame)
```

AST · строки 87–95

```
89 Объявляет — int32 ChannelIndex = 0;
90 Цикл — for (int32 i = 0; i < ElementCount; ++i)
92   Объявляет — const int64 Value = GetChannelValue(InKeyIndex, i);
93   Вызывает PropertyBinding.SetCurrentValueForEnumAt(i, InStruct, OutFrame, Value)
```

<a id="sym-75370"></a>

## FMovieSceneLiveLinkEnumHandler::FillFrameInterpolated

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkEnumHandler.cpp, строка 97 · function

```
void FMovieSceneLiveLinkEnumHandler::FillFrameInterpolated(const FFrameTime & InFrameTime,const FLiveLinkWorldTime & InWorldTime,const TOptional<FQualifiedFrameTime> & InTimecodeTime,const UScriptStruct & InStruct,FLiveLinkBaseFrameData * OutFrame)
```

AST · строки 97–105

```
99 Объявляет — int32 ChannelIndex = 0;
100 Цикл — for (int32 i = 0; i < ElementCount; ++i)
102   Объявляет — const int64 Value = GetChannelValueInterpolated(InFrameTime, i);
103   Вызывает PropertyBinding.SetCurrentValueForEnumAt(i, InStruct, OutFrame, Value)
```

<a id="sym-75371"></a>

## FMovieSceneLiveLinkEnumHandler::GetChannelValue

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkEnumHandler.cpp, строка 107 · function

```
int64 FMovieSceneLiveLinkEnumHandler::GetChannelValue(int32 InKeyIndex,int32 InChannelIndex)
```

AST · строки 107–110

```
109 Возвращает PropertyStorage->ByteChannel[InChannelIndex].GetData().GetValues()[InKeyIndex]
```

<a id="sym-75372"></a>

## FMovieSceneLiveLinkEnumHandler::GetChannelValueInterpolated

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkEnumHandler.cpp, строка 112 · function

```
int64 FMovieSceneLiveLinkEnumHandler::GetChannelValueInterpolated(const FFrameTime & InFrameTime,int32 InChannelIndex)
```

AST · строки 112–117

```
114 Объявляет — uint8 Value;
115 Вызывает PropertyStorage->ByteChannel[InChannelIndex].Evaluate(InFrameTime, Value)
116 Возвращает (int64)Value
```

<a id="sym-75373"></a>

## LiveLinkPropertyHandlerUtils::FillVectorInterpolated

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 14 · function

```
void LiveLinkPropertyHandlerUtils::FillVectorInterpolated(const FFrameTime & InFrameTime,int32 & InOutStartIndex,const TArray<FMovieSceneFloatChannel> & InSourceChannels,FVector & OutVector)
```

AST · строки 14–24

```
16 Объявляет — FVector3f TempVector;
18 Цикл — for (int32 i = 0; i < 3; ++i)
20   Вызывает InSourceChannels[InOutStartIndex++].Evaluate(InFrameTime, TempVector[i])
23 Записывает в OutVector значение (FVector)TempVector
```

<a id="sym-75374"></a>

## LiveLinkPropertyHandlerUtils::FillVector

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 26 · function

```
void LiveLinkPropertyHandlerUtils::FillVector(int32 InKeyIndex,int32 & InOutStartIndex,const TArray<FMovieSceneFloatChannel> & InSourceChannels,FVector & OutVector)
```

AST · строки 26–37

```
28 Объявляет — FVector TempVector;
30 Цикл — for (int32 i = 0; i < 3; ++i)
32   Записывает в TempVector[i] значение InSourceChannels[InOutStartIndex].GetValues()[InKeyIndex].Value
33   Операция — ++InOutStartIndex
36 Записывает в OutVector значение TempVector
```

<a id="sym-75375"></a>

## LiveLinkPropertyHandlerUtils::FillColorInterpolated

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 39 · function

```
void LiveLinkPropertyHandlerUtils::FillColorInterpolated(const FFrameTime & InFrameTime,int32 & InOutStartIndex,const TArray<FMovieSceneByteChannel> & InSourceChannels,FColor & OutColor)
```

AST · строки 39–48

```
41 Объявляет — FColor TempColor;
43 Вызывает InSourceChannels[InOutStartIndex++].Evaluate(InFrameTime, TempColor.R)
44 Вызывает InSourceChannels[InOutStartIndex++].Evaluate(InFrameTime, TempColor.G)
45 Вызывает InSourceChannels[InOutStartIndex++].Evaluate(InFrameTime, TempColor.B)
46 Вызывает InSourceChannels[InOutStartIndex++].Evaluate(InFrameTime, TempColor.A)
47 Записывает в OutColor значение TempColor
```

<a id="sym-75376"></a>

## LiveLinkPropertyHandlerUtils::FillColor

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 50 · function

```
void LiveLinkPropertyHandlerUtils::FillColor(int32 InKeyIndex,int32 & InOutStartIndex,const TArray<FMovieSceneByteChannel> & InSourceChannels,FColor & OutColor)
```

AST · строки 50–63

```
52 Объявляет — FColor TempColor;
54 Записывает в TempColor.R значение InSourceChannels[InOutStartIndex].GetValues()[InKeyIndex]
55 Операция — ++InOutStartIndex
56 Записывает в TempColor.G значение InSourceChannels[InOutStartIndex].GetValues()[InKeyIndex]
57 Операция — ++InOutStartIndex
58 Записывает в TempColor.B значение InSourceChannels[InOutStartIndex].GetValues()[InKeyIndex]
59 Операция — ++InOutStartIndex
60 Записывает в TempColor.A значение InSourceChannels[InOutStartIndex].GetValues()[InKeyIndex]
61 Операция — ++InOutStartIndex
62 Записывает в OutColor значение TempColor
```

<a id="sym-75377"></a>

## FMovieSceneLiveLinkPropertyHandler::CreateChannels

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 71 · function

```
void FMovieSceneLiveLinkPropertyHandler::CreateChannels(const UScriptStruct & InStruct,int32 InElementCount)
```

AST · строки 71–88

```
73 Объявляет — FProperty* FoundProperty = PropertyBinding.GetProperty(InStruct);
74 Вызывает check(InElementCount > 0)
76 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(FoundProperty))
78   Вызывает check(ArrayProperty->Inner->IsA<FFloatProperty>())
80 Иначе
82   Вызывает check(FoundProperty->IsA<FFloatProperty>())
85 Вызывает PropertyStorage->FloatChannel.SetNum(InElementCount)
86 Записывает в ElementCount значение InElementCount
87 Вызывает Keys.SetNum(ElementCount)
```

<a id="sym-75378"></a>

## FMovieSceneLiveLinkPropertyHandler::InitializeFromExistingChannels

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 91 · function

```
void FMovieSceneLiveLinkPropertyHandler::InitializeFromExistingChannels(const UScriptStruct & InStruct)
```

AST · строки 91–108

```
93 Записывает в ElementCount значение PropertyStorage->FloatChannel.Num()
94 Вызывает check(ElementCount > 0)
96 Объявляет — FProperty* FoundProperty = PropertyBinding.GetProperty(InStruct);
97 Если (FoundProperty)
99   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(FoundProperty))
101     Вызывает check(ArrayProperty->Inner->IsA<FFloatProperty>())
103   Иначе
105     Вызывает check(FoundProperty->IsA<FFloatProperty>())
```

<a id="sym-75379"></a>

## FMovieSceneLiveLinkPropertyHandler::Finalize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 111 · function

```
void FMovieSceneLiveLinkPropertyHandler::Finalize(bool bInReduceKeys,const FKeyDataOptimizationParams & InOptimizationParams)
```

AST · строки 111–146

```
113 Цикл — for (int32 i = 0; i < Keys.Num(); ++i)
115   Объявляет — const TArray<FLiveLinkPropertyKey<float>>& ElementKeys = Keys[i];
117   Объявляет — TArray<FFrameNumber> Times;
118   Вызывает Times.SetNum(ElementKeys.Num())
119   Объявляет — TArray<FMovieSceneFloatValue> Values;
120   Вызывает Values.SetNum(ElementKeys.Num())
121   Объявляет — int32 j = 0;
122   Перебор — for (const FLiveLinkPropertyKey<float>& Key : ElementKeys)
124     Записывает в Times[j] значение Key.Time
125     Записывает в Values[j] значение FMovieSceneFloatValue(Key.Value)
126     Операция — j++
129   Вызывает PropertyStorage->FloatChannel[i].Set(Times, Values)
132 Если (bInReduceKeys)
134   Перебор — for (FMovieSceneFloatChannel& Channel : PropertyStorage->FloatChannel)
136     Вызывает UE::MovieScene::Optimize(&Channel, InOptimizationParams)
139 Иначе
141   Перебор — for (FMovieSceneFloatChannel& Channel : PropertyStorage->FloatChannel)
143     Вызывает Channel.AutoSetTangents()
```

<a id="sym-75380"></a>

## FMovieSceneLiveLinkPropertyHandler::GetChannelValue

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 149 · function

```
float FMovieSceneLiveLinkPropertyHandler::GetChannelValue(int32 InKeyIndex,int32 InChannelIndex)
```

AST · строки 149–152

```
151 Возвращает PropertyStorage->FloatChannel[InChannelIndex].GetValues()[InKeyIndex].Value
```

<a id="sym-75381"></a>

## FMovieSceneLiveLinkPropertyHandler::GetChannelValueInterpolated

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 155 · function

```
float FMovieSceneLiveLinkPropertyHandler::GetChannelValueInterpolated(const FFrameTime & InFrameTime,int32 InChannelIndex)
```

AST · строки 155–160

```
157 Объявляет — float Value;
158 Вызывает PropertyStorage->FloatChannel[InChannelIndex].Evaluate(InFrameTime, Value)
159 Возвращает Value
```

<a id="sym-75382"></a>

## FMovieSceneLiveLinkPropertyHandler::CreateChannels

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 167 · function

```
void FMovieSceneLiveLinkPropertyHandler::CreateChannels(const UScriptStruct & InStruct,int32 InElementCount)
```

AST · строки 167–184

```
169 Объявляет — FProperty* FoundProperty = PropertyBinding.GetProperty(InStruct);
170 Вызывает check(InElementCount > 0)
172 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(FoundProperty))
174   Вызывает check(ArrayProperty->Inner->IsA<FIntProperty>())
176 Иначе
178   Вызывает check(FoundProperty->IsA<FIntProperty>())
181 Вызывает PropertyStorage->IntegerChannel.SetNum(InElementCount)
182 Записывает в ElementCount значение InElementCount
183 Вызывает Keys.SetNum(ElementCount)
```

<a id="sym-75383"></a>

## FMovieSceneLiveLinkPropertyHandler::InitializeFromExistingChannels

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 187 · function

```
void FMovieSceneLiveLinkPropertyHandler::InitializeFromExistingChannels(const UScriptStruct & InStruct)
```

AST · строки 187–204

```
189 Записывает в ElementCount значение PropertyStorage->IntegerChannel.Num()
190 Вызывает check(ElementCount > 0)
192 Объявляет — FProperty* FoundProperty = PropertyBinding.GetProperty(InStruct);
193 Если (FoundProperty)
195   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(FoundProperty))
197     Вызывает check(ArrayProperty->Inner->IsA<FIntProperty>())
199   Иначе
201     Вызывает check(FoundProperty->IsA<FIntProperty>())
```

<a id="sym-75384"></a>

## FMovieSceneLiveLinkPropertyHandler::Finalize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 207 · function

```
void FMovieSceneLiveLinkPropertyHandler::Finalize(bool bInReduceKeys,const FKeyDataOptimizationParams & InOptimizationParams)
```

AST · строки 207–222

```
209 Цикл — for (int32 i = 0; i < Keys.Num(); ++i)
211   Объявляет — const TArray<FLiveLinkPropertyKey<int32>>& ElementKeys = Keys[i];
212   Перебор — for (const FLiveLinkPropertyKey<int32>& Key : ElementKeys)
214     Вызывает PropertyStorage->IntegerChannel[i].GetData().AddKey(Key.Time, Key.Value)
218 Если (bInReduceKeys)
```

<a id="sym-75385"></a>

## FMovieSceneLiveLinkPropertyHandler::GetChannelValue

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 225 · function

```
int32 FMovieSceneLiveLinkPropertyHandler::GetChannelValue(int32 InKeyIndex,int32 InChannelIndex)
```

AST · строки 225–228

```
227 Возвращает PropertyStorage->IntegerChannel[InChannelIndex].GetData().GetValues()[InKeyIndex]
```

<a id="sym-75386"></a>

## FMovieSceneLiveLinkPropertyHandler::GetChannelValueInterpolated

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 231 · function

```
int32 FMovieSceneLiveLinkPropertyHandler::GetChannelValueInterpolated(const FFrameTime & InFrameTime,int32 InChannelIndex)
```

AST · строки 231–236

```
233 Объявляет — int32 Value;
234 Вызывает PropertyStorage->IntegerChannel[InChannelIndex].Evaluate(InFrameTime, Value)
235 Возвращает Value
```

<a id="sym-75387"></a>

## FMovieSceneLiveLinkPropertyHandler::CreateChannels

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 243 · function

```
void FMovieSceneLiveLinkPropertyHandler::CreateChannels(const UScriptStruct & InStruct,int32 InElementCount)
```

AST · строки 243–260

```
245 Объявляет — FProperty* FoundProperty = PropertyBinding.GetProperty(InStruct);
246 Вызывает check(InElementCount > 0)
248 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(FoundProperty))
250   Вызывает check(ArrayProperty->Inner->IsA<FStrProperty>())
252 Иначе
254   Вызывает check(FoundProperty->IsA<FStrProperty>())
257 Вызывает PropertyStorage->StringChannel.SetNum(InElementCount)
258 Записывает в ElementCount значение InElementCount
259 Вызывает Keys.SetNum(ElementCount)
```

<a id="sym-75388"></a>

## FMovieSceneLiveLinkPropertyHandler::InitializeFromExistingChannels

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 263 · function

```
void FMovieSceneLiveLinkPropertyHandler::InitializeFromExistingChannels(const UScriptStruct & InStruct)
```

AST · строки 263–280

```
265 Записывает в ElementCount значение PropertyStorage->StringChannel.Num()
266 Вызывает check(ElementCount > 0)
268 Объявляет — FProperty* FoundProperty = PropertyBinding.GetProperty(InStruct);
269 Если (FoundProperty)
271   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(FoundProperty))
273     Вызывает check(ArrayProperty->Inner->IsA<FStrProperty>())
275   Иначе
277     Вызывает check(FoundProperty->IsA<FStrProperty>())
```

<a id="sym-75389"></a>

## FMovieSceneLiveLinkPropertyHandler::Finalize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 283 · function

```
void FMovieSceneLiveLinkPropertyHandler::Finalize(bool bInReduceKeys,const FKeyDataOptimizationParams & InOptimizationParams)
```

AST · строки 283–298

```
285 Цикл — for (int32 i = 0; i < Keys.Num(); ++i)
287   Объявляет — const TArray<FLiveLinkPropertyKey<FString>>& ElementKeys = Keys[i];
288   Перебор — for (const FLiveLinkPropertyKey<FString>& Key : ElementKeys)
290     Вызывает PropertyStorage->StringChannel[i].GetData().AddKey(Key.Time, Key.Value)
294 Если (bInReduceKeys)
```

<a id="sym-75390"></a>

## FMovieSceneLiveLinkPropertyHandler::GetChannelValue

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 301 · function

```
FString FMovieSceneLiveLinkPropertyHandler::GetChannelValue(int32 InKeyIndex,int32 InChannelIndex)
```

AST · строки 301–304

```
303 Возвращает PropertyStorage->StringChannel[InChannelIndex].GetData().GetValues()[InKeyIndex]
```

<a id="sym-75391"></a>

## FMovieSceneLiveLinkPropertyHandler::GetChannelValueInterpolated

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 307 · function

```
FString FMovieSceneLiveLinkPropertyHandler::GetChannelValueInterpolated(const FFrameTime & InFrameTime,int32 InChannelIndex)
```

AST · строки 307–311

```
309 Объявляет — const FString* Value = PropertyStorage->StringChannel[InChannelIndex].Evaluate(InFrameTime);
310 Возвращает Value ? *Value : FString()
```

<a id="sym-75392"></a>

## FMovieSceneLiveLinkPropertyHandler::CreateChannels

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 318 · function

```
void FMovieSceneLiveLinkPropertyHandler::CreateChannels(const UScriptStruct & InStruct,int32 InElementCount)
```

AST · строки 318–335

```
320 Объявляет — FProperty* FoundProperty = PropertyBinding.GetProperty(InStruct);
321 Вызывает check(InElementCount > 0)
323 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(FoundProperty))
325   Вызывает check(ArrayProperty->Inner->IsA<FByteProperty>())
327 Иначе
329   Вызывает check(FoundProperty->IsA<FByteProperty>())
332 Вызывает PropertyStorage->ByteChannel.SetNum(InElementCount)
333 Записывает в ElementCount значение InElementCount
334 Вызывает Keys.SetNum(ElementCount)
```

<a id="sym-75393"></a>

## FMovieSceneLiveLinkPropertyHandler::InitializeFromExistingChannels

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 339 · function

```
void FMovieSceneLiveLinkPropertyHandler::InitializeFromExistingChannels(const UScriptStruct & InStruct)
```

AST · строки 339–356

```
341 Записывает в ElementCount значение PropertyStorage->ByteChannel.Num()
342 Вызывает check(ElementCount > 0)
344 Объявляет — FProperty* FoundProperty = PropertyBinding.GetProperty(InStruct);
345 Если (FoundProperty)
347   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(FoundProperty))
349     Вызывает check(ArrayProperty->Inner->IsA<FByteProperty>())
351   Иначе
353     Вызывает check(FoundProperty->IsA<FByteProperty>())
```

<a id="sym-75394"></a>

## FMovieSceneLiveLinkPropertyHandler::Finalize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 359 · function

```
void FMovieSceneLiveLinkPropertyHandler::Finalize(bool bInReduceKeys,const FKeyDataOptimizationParams & InOptimizationParams)
```

AST · строки 359–374

```
361 Цикл — for (int32 i = 0; i < Keys.Num(); ++i)
363   Объявляет — const TArray<FLiveLinkPropertyKey<uint8>>& ElementKeys = Keys[i];
364   Перебор — for (const FLiveLinkPropertyKey<uint8>& Key : ElementKeys)
366     Вызывает PropertyStorage->ByteChannel[i].GetData().AddKey(Key.Time, Key.Value)
370 Если (bInReduceKeys)
```

<a id="sym-75395"></a>

## FMovieSceneLiveLinkPropertyHandler::GetChannelValue

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 377 · function

```
uint8 FMovieSceneLiveLinkPropertyHandler::GetChannelValue(int32 InKeyIndex,int32 InChannelIndex)
```

AST · строки 377–380

```
379 Возвращает PropertyStorage->ByteChannel[InChannelIndex].GetData().GetValues()[InKeyIndex]
```

<a id="sym-75396"></a>

## FMovieSceneLiveLinkPropertyHandler::GetChannelValueInterpolated

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 383 · function

```
uint8 FMovieSceneLiveLinkPropertyHandler::GetChannelValueInterpolated(const FFrameTime & InFrameTime,int32 InChannelIndex)
```

AST · строки 383–388

```
385 Объявляет — uint8 Value;
386 Вызывает PropertyStorage->ByteChannel[InChannelIndex].Evaluate(InFrameTime, Value)
387 Возвращает Value
```

<a id="sym-75397"></a>

## FMovieSceneLiveLinkPropertyHandler::CreateChannels

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 395 · function

```
void FMovieSceneLiveLinkPropertyHandler::CreateChannels(const UScriptStruct & InStruct,int32 InElementCount)
```

AST · строки 395–412

```
397 Объявляет — FProperty* FoundProperty = PropertyBinding.GetProperty(InStruct);
398 Вызывает check(InElementCount > 0)
400 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(FoundProperty))
402   Вызывает check(ArrayProperty->Inner->IsA<FBoolProperty>())
404 Иначе
406   Вызывает check(FoundProperty->IsA<FBoolProperty>())
409 Вызывает PropertyStorage->BoolChannel.SetNum(InElementCount)
410 Записывает в ElementCount значение InElementCount
411 Вызывает Keys.SetNum(ElementCount)
```

<a id="sym-75398"></a>

## FMovieSceneLiveLinkPropertyHandler::InitializeFromExistingChannels

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 415 · function

```
void FMovieSceneLiveLinkPropertyHandler::InitializeFromExistingChannels(const UScriptStruct & InStruct)
```

AST · строки 415–432

```
417 Записывает в ElementCount значение PropertyStorage->BoolChannel.Num()
418 Вызывает check(ElementCount > 0)
420 Объявляет — FProperty* FoundProperty = PropertyBinding.GetProperty(InStruct);
421 Если (FoundProperty)
423   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(FoundProperty))
425     Вызывает check(ArrayProperty->Inner->IsA<FBoolProperty>())
427   Иначе
429     Вызывает check(FoundProperty->IsA<FBoolProperty>())
```

<a id="sym-75399"></a>

## FMovieSceneLiveLinkPropertyHandler::Finalize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 435 · function

```
void FMovieSceneLiveLinkPropertyHandler::Finalize(bool bInReduceKeys,const FKeyDataOptimizationParams & InOptimizationParams)
```

AST · строки 435–450

```
437 Цикл — for (int32 i = 0; i < Keys.Num(); ++i)
439   Объявляет — const TArray<FLiveLinkPropertyKey<bool>>& ElementKeys = Keys[i];
440   Перебор — for (const FLiveLinkPropertyKey<bool>& Key : ElementKeys)
442     Вызывает PropertyStorage->BoolChannel[i].GetData().AddKey(Key.Time, Key.Value)
446 Если (bInReduceKeys)
```

<a id="sym-75400"></a>

## FMovieSceneLiveLinkPropertyHandler::GetChannelValue

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 453 · function

```
bool FMovieSceneLiveLinkPropertyHandler::GetChannelValue(int32 InKeyIndex,int32 InChannelIndex)
```

AST · строки 453–456

```
455 Возвращает PropertyStorage->BoolChannel[InChannelIndex].GetData().GetValues()[InKeyIndex]
```

<a id="sym-75401"></a>

## FMovieSceneLiveLinkPropertyHandler::GetChannelValueInterpolated

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 459 · function

```
bool FMovieSceneLiveLinkPropertyHandler::GetChannelValueInterpolated(const FFrameTime & InFrameTime,int32 InChannelIndex)
```

AST · строки 459–464

```
461 Объявляет — bool Value;
462 Вызывает PropertyStorage->BoolChannel[InChannelIndex].Evaluate(InFrameTime, Value)
463 Возвращает Value
```

<a id="sym-75402"></a>

## FMovieSceneLiveLinkPropertyHandler::CreateChannels

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 471 · function

```
void FMovieSceneLiveLinkPropertyHandler::CreateChannels(const UScriptStruct & InStruct,int32 InElementCount)
```

AST · строки 471–490

```
473 Объявляет — FProperty* FoundProperty = PropertyBinding.GetProperty(InStruct);
474 Вызывает check(InElementCount > 0)
476 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(FoundProperty))
478   Объявляет — FStructProperty* ArrayInnerProperty = CastFieldChecked<FStructProperty>(ArrayProperty->Inner);
479   Вызывает check(ArrayInnerProperty->Struct->GetFName() == NAME_Vector)
481 Иначе
483   Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(FoundProperty);
484   Вызывает check(StructProperty->Struct->GetFName() == NAME_Vector)
487 Вызывает PropertyStorage->FloatChannel.SetNum(InElementCount * 3)
488 Записывает в ElementCount значение InElementCount
489 Вызывает Keys.SetNum(ElementCount)
```

<a id="sym-75403"></a>

## FMovieSceneLiveLinkPropertyHandler::InitializeFromExistingChannels

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 494 · function

```
void FMovieSceneLiveLinkPropertyHandler::InitializeFromExistingChannels(const UScriptStruct & InStruct)
```

AST · строки 494–516

```
496 Вызывает check((PropertyStorage->FloatChannel.Num() % 3) == 0)
498 Записывает в ElementCount значение PropertyStorage->FloatChannel.Num() / 3
499 Вызывает check(ElementCount > 0)
501 Объявляет — FProperty* FoundProperty = PropertyBinding.GetProperty(InStruct);
502 Если (FoundProperty)
504   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(FoundProperty))
506     Объявляет — FStructProperty* ArrayStructProperty = CastFieldChecked<FStructProperty>(ArrayProperty->Inner);
507     Вызывает check(ArrayStructProperty->Struct->GetFName() == NAME_Vector)
510   Иначе
512     Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(FoundProperty);
513     Вызывает check(StructProperty->Struct->GetFName() == NAME_Vector)
```

<a id="sym-75404"></a>

## FMovieSceneLiveLinkPropertyHandler::Finalize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 519 · function

```
void FMovieSceneLiveLinkPropertyHandler::Finalize(bool bInReduceKeys,const FKeyDataOptimizationParams & InOptimizationParams)
```

AST · строки 519–560

```
521 Цикл — for (int32 i = 0; i < Keys.Num(); ++i)
523   Объявляет — const TArray<FLiveLinkPropertyKey<FVector>>& ElementKeys = Keys[i];
525   Объявляет — TArray<FFrameNumber> Times;
526   Вызывает Times.SetNum(ElementKeys.Num())
527   Объявляет — TArray<FMovieSceneFloatValue> ValuesX, ValuesY, ValuesZ;
528   Вызывает ValuesX.SetNum(ElementKeys.Num())
529   Вызывает ValuesY.SetNum(ElementKeys.Num())
530   Вызывает ValuesZ.SetNum(ElementKeys.Num())
531   Объявляет — int32 j = 0;
532   Перебор — for (const FLiveLinkPropertyKey<FVector>& Key : ElementKeys)
534     Записывает в Times[j] значение Key.Time
535     Записывает в ValuesX[j] значение FMovieSceneFloatValue(Key.Value.X)
536     Записывает в ValuesY[j] значение FMovieSceneFloatValue(Key.Value.Y)
537     Записывает в ValuesZ[j] значение FMovieSceneFloatValue(Key.Value.Z)
538     Операция — j++
541   Вызывает PropertyStorage->FloatChannel[(i * 3) + 0].Set(Times, ValuesX)
542   Вызывает PropertyStorage->FloatChannel[(i * 3) + 1].Set(Times, ValuesY)
543   Вызывает PropertyStorage->FloatChannel[(i * 3) + 2].Set(Times, ValuesZ)
546 Если (bInReduceKeys)
548   Перебор — for (FMovieSceneFloatChannel& Channel : PropertyStorage->FloatChannel)
550     Вызывает UE::MovieScene::Optimize(&Channel, InOptimizationParams)
553 Иначе
555   Перебор — for (FMovieSceneFloatChannel& Channel : PropertyStorage->FloatChannel)
557     Вызывает Channel.AutoSetTangents()
```

<a id="sym-75405"></a>

## FMovieSceneLiveLinkPropertyHandler::GetChannelValue

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 563 · function

```
FVector FMovieSceneLiveLinkPropertyHandler::GetChannelValue(int32 InKeyIndex,int32 InChannelIndex)
```

AST · строки 563–569

```
565 Объявляет — FVector Value;
566 Объявляет — int32 OffsetChannelIndex = InChannelIndex * 3;
567 Вызывает LiveLinkPropertyHandlerUtils::FillVector(InKeyIndex, OffsetChannelIndex, PropertyStorage->FloatChannel, Value)
568 Возвращает Value
```

<a id="sym-75406"></a>

## FMovieSceneLiveLinkPropertyHandler::GetChannelValueInterpolated

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 572 · function

```
FVector FMovieSceneLiveLinkPropertyHandler::GetChannelValueInterpolated(const FFrameTime & InFrameTime,int32 InChannelIndex)
```

AST · строки 572–578

```
574 Объявляет — FVector Value;
575 Объявляет — int32 OffsetChannelIndex = InChannelIndex * 3;
576 Вызывает LiveLinkPropertyHandlerUtils::FillVectorInterpolated(InFrameTime, OffsetChannelIndex, PropertyStorage->FloatChannel, Value)
577 Возвращает Value
```

<a id="sym-75407"></a>

## FMovieSceneLiveLinkPropertyHandler::CreateChannels

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 585 · function

```
void FMovieSceneLiveLinkPropertyHandler::CreateChannels(const UScriptStruct & InStruct,int32 InElementCount)
```

AST · строки 585–604

```
587 Объявляет — FProperty* FoundProperty = PropertyBinding.GetProperty(InStruct);
588 Вызывает check(InElementCount > 0)
590 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(FoundProperty))
592   Объявляет — FStructProperty* ArrayInnerProperty = CastFieldChecked<FStructProperty>(ArrayProperty->Inner);
593   Вызывает check(ArrayInnerProperty->Struct->GetFName() == NAME_Color)
595 Иначе
597   Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(FoundProperty);
598   Вызывает check(StructProperty->Struct->GetFName() == NAME_Color)
601 Вызывает PropertyStorage->ByteChannel.SetNum(InElementCount * 4)
602 Записывает в ElementCount значение InElementCount
603 Вызывает Keys.SetNum(ElementCount)
```

<a id="sym-75408"></a>

## FMovieSceneLiveLinkPropertyHandler::InitializeFromExistingChannels

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 607 · function

```
void FMovieSceneLiveLinkPropertyHandler::InitializeFromExistingChannels(const UScriptStruct & InStruct)
```

AST · строки 607–629

```
609 Вызывает check((PropertyStorage->ByteChannel.Num() % 4) == 0)
611 Записывает в ElementCount значение PropertyStorage->ByteChannel.Num() / 3
612 Вызывает check(ElementCount > 0)
614 Объявляет — FProperty* FoundProperty = PropertyBinding.GetProperty(InStruct);
615 Если (FoundProperty)
617   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(FoundProperty))
619     Объявляет — FStructProperty* ArrayStructProperty = CastFieldChecked<FStructProperty>(ArrayProperty->Inner);
620     Вызывает check(ArrayStructProperty->Struct->GetFName() == NAME_Color)
623   Иначе
625     Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(FoundProperty);
626     Вызывает check(StructProperty->Struct->GetFName() == NAME_Color)
```

<a id="sym-75409"></a>

## FMovieSceneLiveLinkPropertyHandler::Finalize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 632 · function

```
void FMovieSceneLiveLinkPropertyHandler::Finalize(bool bInReduceKeys,const FKeyDataOptimizationParams & InOptimizationParams)
```

AST · строки 632–653

```
634 Цикл — for (int32 i = 0; i < Keys.Num(); ++i)
636   Объявляет — const TArray<FLiveLinkPropertyKey<FColor>>& ElementKeys = Keys[i];
637   Перебор — for (const FLiveLinkPropertyKey<FColor>& Key : ElementKeys)
639     Вызывает PropertyStorage->ByteChannel[(i * 4) + 0].GetData().AddKey(Key.Time, Key.Value.R)
640     Вызывает PropertyStorage->ByteChannel[(i * 4) + 1].GetData().AddKey(Key.Time, Key.Value.G)
641     Вызывает PropertyStorage->ByteChannel[(i * 4) + 2].GetData().AddKey(Key.Time, Key.Value.B)
642     Вызывает PropertyStorage->ByteChannel[(i * 4) + 3].GetData().AddKey(Key.Time, Key.Value.A)
646 Если (bInReduceKeys)
648   Перебор — for (FMovieSceneByteChannel& Channel : PropertyStorage->ByteChannel)
650     Вызывает UE::MovieScene::Optimize(&Channel, InOptimizationParams)
```

<a id="sym-75410"></a>

## FMovieSceneLiveLinkPropertyHandler::GetChannelValue

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 656 · function

```
FColor FMovieSceneLiveLinkPropertyHandler::GetChannelValue(int32 InKeyIndex,int32 InChannelIndex)
```

AST · строки 656–662

```
658 Объявляет — FColor Value;
659 Объявляет — int32 OffsetChannelIndex = InChannelIndex * 4;
660 Вызывает LiveLinkPropertyHandlerUtils::FillColor(InKeyIndex, OffsetChannelIndex, PropertyStorage->ByteChannel, Value)
661 Возвращает Value
```

<a id="sym-75411"></a>

## FMovieSceneLiveLinkPropertyHandler::GetChannelValueInterpolated

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkPropertyHandler.cpp, строка 665 · function

```
FColor FMovieSceneLiveLinkPropertyHandler::GetChannelValueInterpolated(const FFrameTime & InFrameTime,int32 InChannelIndex)
```

AST · строки 665–671

```
667 Объявляет — FColor Value;
668 Объявляет — int32 OffsetChannelIndex = InChannelIndex * 4;
669 Вызывает LiveLinkPropertyHandlerUtils::FillColorInterpolated(InFrameTime, OffsetChannelIndex, PropertyStorage->ByteChannel, Value)
670 Возвращает Value
```

<a id="sym-75412"></a>

## LiveLinkSectionUtils::SetupDefaultValues

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSection.cpp, строка 25 · function

```
void LiveLinkSectionUtils::SetupDefaultValues(UMovieSceneLiveLinkSubSection * SubSection)
```

AST · строки 25–71

```
28 Перебор — for (FLiveLinkPropertyData& Data : SubSection->SubSectionData.Properties)
30   Перебор — for (FMovieSceneFloatChannel& Channel : Data.FloatChannel)
32     Если (Channel.GetNumKeys() > 0 && !Channel.GetDefault().IsSet())
34       Вызывает Channel.SetDefault(Channel.GetValues()[0].Value)
38   Перебор — for (FMovieSceneStringChannel& Channel : Data.StringChannel)
40     Если (Channel.GetNumKeys() > 0 && !Channel.GetDefault().IsSet())
42       Объявляет — TMovieSceneChannelData<const FString> StringData = Channel.GetData();
43       Вызывает Channel.SetDefault(StringData.GetValues()[0])
47   Перебор — for (FMovieSceneIntegerChannel& Channel : Data.IntegerChannel)
49     Если (Channel.GetNumKeys() > 0 && !Channel.GetDefault().IsSet())
51       Вызывает Channel.SetDefault(Channel.GetValues()[0])
55   Перебор — for (FMovieSceneBoolChannel& Channel : Data.BoolChannel)
57     Если (Channel.GetNumKeys() > 0 && !Channel.GetDefault().IsSet())
59       Вызывает Channel.SetDefault(Channel.GetValues()[0])
63   Перебор — for (FMovieSceneByteChannel& Channel : Data.ByteChannel)
65     Если (Channel.GetNumKeys() > 0 && !Channel.GetDefault().IsSet())
67       Вызывает Channel.SetDefault(Channel.GetValues()[0])
```

<a id="sym-75413"></a>

## UMovieSceneLiveLinkSection::UMovieSceneLiveLinkSection

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSection.cpp, строка 77 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UMovieSceneLiveLinkSection::UMovieSceneLiveLinkSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 77–81

```
78 Инициализирует — : Super(ObjectInitializer)
80 Записывает в BlendType значение EMovieSceneBlendType::Absolute
```

<a id="sym-75414"></a>

## UMovieSceneLiveLinkSection::SetMask

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSection.cpp, строка 84 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UMovieSceneLiveLinkSection::SetMask(const TArray<bool> & InChannelMask)
```

AST · строки 84–89

```
86 Записывает в ChannelMask значение InChannelMask
88 Вызывает UpdateChannelProxy()
```

<a id="sym-75415"></a>

## UMovieSceneLiveLinkSection::RecordFrame

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSection.cpp, строка 91 · function

```
void UMovieSceneLiveLinkSection::RecordFrame(FFrameNumber InFrameNumber,const FLiveLinkFrameDataStruct & InFrameData)
```

AST · строки 91–99

```
93 Вызывает ExpandToFrame(InFrameNumber)
95 Перебор — for (UMovieSceneLiveLinkSubSection* SubSection : SubSections)
97   Вызывает SubSection->RecordFrame(InFrameNumber, InFrameData)
```

<a id="sym-75416"></a>

## UMovieSceneLiveLinkSection::FinalizeSection

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSection.cpp, строка 101 · function

```
void UMovieSceneLiveLinkSection::FinalizeSection(bool bInReduceKeys,const FKeyDataOptimizationParams & InOptimizationParams)
```

AST · строки 101–108

```
103 Перебор — for (UMovieSceneLiveLinkSubSection* SubSection : SubSections)
105   Вызывает SubSection->FinalizeSection(bInReduceKeys, InOptimizationParams)
106   Вызывает LiveLinkSectionUtils::SetupDefaultValues(SubSection)
```

<a id="sym-75417"></a>

## UMovieSceneLiveLinkSection::CreateChannelProxy

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSection.cpp, строка 110 · function

```
int32 UMovieSceneLiveLinkSection::CreateChannelProxy()
```

AST · строки 110–123

```
112 Объявляет — int ChannelIndex = 0;
113 Объявляет — FMovieSceneChannelProxyData Channels;
115 Перебор — for (UMovieSceneLiveLinkSubSection* SubSection : SubSections)
117   Обновляет ChannelIndex операцией += с SubSection->CreateChannelProxy(ChannelIndex, ChannelMask, Channels)
120 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
122 Возвращает ChannelIndex
```

<a id="sym-75418"></a>

## UMovieSceneLiveLinkSection::UpdateChannelProxy

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSection.cpp, строка 125 · function

```
void UMovieSceneLiveLinkSection::UpdateChannelProxy()
```

AST · строки 125–138

```
129 Объявляет — int ChannelIndex = 0;
130 Объявляет — FMovieSceneChannelProxyData Channels;
131 Перебор — for (UMovieSceneLiveLinkSubSection* SubSection : SubSections)
133   Вызывает SubSection->SetStaticData(StaticData)
134   Обновляет ChannelIndex операцией += с SubSection->CreateChannelProxy(ChannelIndex, ChannelMask, Channels)
137 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
```

<a id="sym-75419"></a>

## UMovieSceneLiveLinkSection::Initialize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSection.cpp, строка 140 · function

```
void UMovieSceneLiveLinkSection::Initialize(const FLiveLinkSubjectPreset & InSubjectPreset,const TSharedPtr<FLiveLinkStaticDataStruct> & InStaticData)
```

AST · строки 140–158

```
142 Записывает в SubjectPreset значение InSubjectPreset
143 Записывает в StaticData значение InStaticData
145 Объявляет — const TArray<TSubclassOf<UMovieSceneLiveLinkSubSection>> FoundSubSections = UMovieSceneLiveLinkSubSection::GetLiveLinkSubSectionForRole(SubjectPreset.Role);
146 Перебор — for (const TSubclassOf<UMovieSceneLiveLinkSubSection>& SubSection : FoundSubSections)
148   Если (SubSection.GetDefaultObject()->IsRoleSupported(SubjectPreset.Role))
150     Объявляет — UMovieSceneLiveLinkSubSection* NewSubSection = NewObject<UMovieSceneLiveLinkSubSection>(this, SubSection.Get(), NAME_None, RF_Transactional);
151     Вызывает NewSubSection->Initialize(SubjectPreset.Role, StaticData)
152     Вызывает SubSections.Add(NewSubSection)
157 Вызывает ChannelMask.Init(true, GetChannelCount())
```

<a id="sym-75420"></a>

## UMovieSceneLiveLinkSection::GetChannelCount

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSection.cpp, строка 160 · function

```
int32 UMovieSceneLiveLinkSection::GetChannelCount() const
```

AST · строки 160–169

```
162 Объявляет — int32 ChannelCount = 0;
163 Перебор — for (const UMovieSceneLiveLinkSubSection* SubSection : SubSections)
165   Обновляет ChannelCount операцией += с SubSection->GetChannelCount()
168 Возвращает ChannelCount
```

<a id="sym-75421"></a>

## UMovieSceneLiveLinkSection::Serialize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSection.cpp, строка 171 · function

```
void UMovieSceneLiveLinkSection::Serialize(FArchive & Ar)
```

AST · строки 171–204

```
173 Вызывает Super::Serialize(Ar)
175 Вызывает Ar.UsingCustomVersion(FLiveLinkCustomVersion::GUID)
177 Если (Ar.IsLoading())
179   Записывает в StaticData значение MakeShared<FLiveLinkStaticDataStruct>()
181   Если (Ar.CustomVer(FLiveLinkCustomVersion::GUID) < FLiveLinkCustomVersion::NewLiveLinkRoleSystem)
183     Вызывает ConvertPreRoleData()
185   Иначе
187     Объявляет — bool bValidStaticData = false;
188     Операция — Ar << bValidStaticData
189     Если (bValidStaticData)
191       Операция — Ar << *StaticData
195 Иначе
195   Если (Ar.IsSaving())
197     Объявляет — bool bValidStaticData = StaticData.IsValid();
198     Операция — Ar << bValidStaticData
199     Если (bValidStaticData)
201       Операция — Ar << *StaticData
```

<a id="sym-75422"></a>

## UMovieSceneLiveLinkSection::PostEditImport

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSection.cpp, строка 206 · function

```
void UMovieSceneLiveLinkSection::PostEditImport()
```

AST · строки 206–211

```
208 Вызывает Super::PostEditImport()
210 Вызывает UpdateChannelProxy()
```

<a id="sym-75423"></a>

## UMovieSceneLiveLinkSection::PostLoad

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSection.cpp, строка 213 · function

```
void UMovieSceneLiveLinkSection::PostLoad()
```

AST · строки 213–232

```
215 Вызывает Super::PostLoad()
217 Перебор — for (UMovieSceneLiveLinkSubSection* SubSection : SubSections)
219   Вызывает SubSection->ConditionalPostLoad()
222 Вызывает UpdateChannelProxy()
228 Перебор — for (UMovieSceneLiveLinkSubSection* SubSection : SubSections)
230   Вызывает LiveLinkSectionUtils::SetupDefaultValues(SubSection)
```

<a id="sym-75424"></a>

## UMovieSceneLiveLinkSection::Modify

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSection.cpp, строка 235 · function

```
bool UMovieSceneLiveLinkSection::Modify(bool bAlwaysMarkDirty)
```

AST · строки 235–245

```
237 Объявляет — bool bWasModified = Super::Modify(bAlwaysMarkDirty);
239 Перебор — for (UMovieSceneLiveLinkSubSection* SubSection : SubSections)
241   Обновляет bWasModified операцией |= с SubSection->Modify(bAlwaysMarkDirty)
244 Возвращает bWasModified
```

<a id="sym-75425"></a>

## UMovieSceneLiveLinkSection::PostEditChangeProperty

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSection.cpp, строка 247 · function

```
void UMovieSceneLiveLinkSection::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 247–253

```
249 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
252 Вызывает UpdateChannelProxy()
```

<a id="sym-75426"></a>

## UMovieSceneLiveLinkSection::ExportCustomProperties

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSection.cpp, строка 255 · function

```
void UMovieSceneLiveLinkSection::ExportCustomProperties(FOutputDevice & Out,uint32 Indent)
```

AST · строки 255–265

```
257 Вызывает Super::ExportCustomProperties(Out, Indent)
259 Если (StaticData)
261   Объявляет — FString Text;
262   Вызывает StaticData->GetStruct()->ExportText(Text, StaticData->GetBaseData(), nullptr, nullptr, PPF_None, nullptr)
263   Вызывает Out.Logf(TEXT("%sCustomProperties StaticDataStruct Path=%s StaticData=%s\r\n"), FCString::Spc(Indent), *StaticData->GetStruct()->GetPathName(), *Text)
```

<a id="sym-75427"></a>

## UMovieSceneLiveLinkSection::ImportCustomProperties

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSection.cpp, строка 267 · function

```
void UMovieSceneLiveLinkSection::ImportCustomProperties(const TCHAR * SourceText,FFeedbackContext * Warn)
```

AST · строки 267–293

```
269 Если (FParse::Command(&SourceText, TEXT("StaticDataStruct")))
271   Объявляет — FString StructPath;
272   Если (!FParse::Value(SourceText, TEXT("Path="), StructPath))
274     Завершает вызов без значения
277   Объявляет — FString StructValue;
278   Если (FParse::Value(SourceText, TEXT("StaticData="), StructValue, false))
280     Если (UScriptStruct* Struct = FindObject<UScriptStruct>(nullptr, *StructPath))
282       Объявляет — TSharedPtr<FLiveLinkStaticDataStruct> StaticStruct = MakeShared<FLiveLinkStaticDataStruct>(Struct);
284       Вызывает Struct->ImportText(*StructValue, StaticStruct->GetBaseData(), this, PPF_None, nullptr, Struct->GetName())
285       Записывает в StaticData значение MoveTemp(StaticStruct)
289 Иначе
291   Вызывает Super::ImportCustomProperties(SourceText, Warn)
```

<a id="sym-75428"></a>

## UMovieSceneLiveLinkSection::GetMovieSectionForRole

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSection.cpp, строка 296 · function

```
TArray<TSubclassOf<UMovieSceneLiveLinkSection>> UMovieSceneLiveLinkSection::GetMovieSectionForRole(const TSubclassOf<ULiveLinkRole> & InRoleToSupport)
```

AST · строки 296–307

```
298 Объявляет — TArray<TSubclassOf<UMovieSceneLiveLinkSection>> Results;
299 Цикл — for (TObjectIterator<UClass> Itt; Itt; ++Itt)
301   Если (Itt->IsChildOf(UMovieSceneLiveLinkSection::StaticClass()) && !Itt->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated))
303     Вызывает Results.Add(*Itt)
306 Возвращает MoveTemp(Results)
```

<a id="sym-75429"></a>

## UMovieSceneLiveLinkSection::CreateSectionTemplate

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSection.cpp, строка 309 · function

```
FMovieSceneEvalTemplatePtr UMovieSceneLiveLinkSection::CreateSectionTemplate(const UMovieScenePropertyTrack & InTrack) const
```

Возвращает результат FMovieSceneLiveLinkSectionTemplate с аргументами *this, InTrack. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает FMovieSceneLiveLinkSectionTemplate(*this, InTrack)
```

<a id="sym-75430"></a>

## UMovieSceneLiveLinkSection::ConvertPreRoleData

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSection.cpp, строка 314 · function

```
void UMovieSceneLiveLinkSection::ConvertPreRoleData()
```

AST с фрагментами · строки 314–369

```
316 Фрагмент с неоднозначным синтаксисом — PRAGMA_DISABLE_DEPRECATION_WARNINGS SubjectPreset.Key.Source.Invalidate()
317 Операция — ;
318 Записывает в SubjectPreset.Key.SubjectName значение SubjectName_DEPRECATED
321 Записывает в SubjectPreset.Role значение ULiveLinkAnimationRole::StaticClass()
322 Вызывает StaticData->InitializeWith(FLiveLinkSkeletonStaticData::StaticStruct(), nullptr)
326 Объявляет — FLiveLinkSkeletonStaticData* SkeletonData = StaticData->Cast<FLiveLinkSkeletonStaticData>();
327 Записывает в SkeletonData->BoneNames значение MoveTemp(RefSkeleton_DEPRECATED.BoneNames)
328 Записывает в SkeletonData->BoneParents значение MoveTemp(RefSkeleton_DEPRECATED.BoneParents)
331 Объявляет — UMovieSceneLiveLinkSubSectionAnimation* AnimationSubSection = NewObject<UMovieSceneLiveLinkSubSectionAnimation>(this, UMovieSceneLiveLinkSubSectionAnimation::StaticClass(), NAME_None, RF_Transactional);
332 Вызывает AnimationSubSection->Initialize(SubjectPreset.Role, StaticData)
335 Объявляет — const int32 TransformCount = SkeletonData->BoneNames.Num() * 9;
336 Если (TransformCount > 0)
338   Вызывает ensure(AnimationSubSection->SubSectionData.Properties[0].FloatChannel.Num() == TransformCount)
339   Записывает в AnimationSubSection->SubSectionData.Properties[0].FloatChannel значение TArray<FMovieSceneFloatChannel>(PropertyFloatChannels_DEPRECATED.GetData(), TransformCount)
340   Вызывает PropertyFloatChannels_DEPRECATED.RemoveAtSwap(0, TransformCount)
341   Вызывает SubSections.Add(AnimationSubSection)
345 Если (CurveNames_DEPRECATED.Num() > 0)
347   Объявляет — FLiveLinkBaseStaticData* BaseStaticData = StaticData->Cast<FLiveLinkBaseStaticData>();
348   Записывает в BaseStaticData->PropertyNames значение MoveTemp(CurveNames_DEPRECATED)
351   Объявляет — UMovieSceneLiveLinkSubSectionBasicRole* BasicRoleSubSection = NewObject<UMovieSceneLiveLinkSubSectionBasicRole>(this, UMovieSceneLiveLinkSubSectionBasicRole::StaticClass(), NAME_None, RF_Transactional);
352   Вызывает BasicRoleSubSection->Initialize(SubjectPreset.Role, StaticData)
353   Вызывает ensure(BasicRoleSubSection->SubSectionData.Properties[0].FloatChannel.Num() == PropertyFloatChannels_DEPRECATED.Num())
354   Записывает в BasicRoleSubSection->SubSectionData.Properties[0].FloatChannel значение MoveTemp(PropertyFloatChannels_DEPRECATED)
355   Вызывает SubSections.Add(BasicRoleSubSection)
359 Объявляет — UMovieSceneLiveLinkSubSectionProperties* PropertiesSubSection = NewObject<UMovieSceneLiveLinkSubSectionProperties>(this, UMovieSceneLiveLinkSubSectionProperties::StaticClass(), NAME_None, RF_Transactional);
360 Вызывает PropertiesSubSection->Initialize(SubjectPreset.Role, StaticData)
361 Вызывает SubSections.Add(PropertiesSubSection)
364 Объявляет — const int32 ChannelCount = GetChannelCount();
365 Вызывает ChannelMask.SetNum(ChannelCount)
366 Вызывает ChannelMask.Init(true, ChannelCount)
368 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-75431"></a>

## ConvertFrameTimeToTimeCodeTime

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.cpp, строка 32 · function

```
FQualifiedFrameTime ConvertFrameTimeToTimeCodeTime(const FFrameTime & FrameTime,const FFrameRate & FrameRate,const FFrameTime & FrameTimeEqualToTimecodeFrameTime,const FQualifiedFrameTime & TimecodeTime)
```

AST · строки 32–37

```
34 Объявляет — FFrameTime DiffFrameTime = FrameTime - FrameTimeEqualToTimecodeFrameTime;
35 Записывает в DiffFrameTime значение FFrameRate::TransformTime(DiffFrameTime, FrameRate, TimecodeTime.Rate)
36 Возвращает FQualifiedFrameTime(TimecodeTime.Time + DiffFrameTime, TimecodeTime.Rate)
```

<a id="sym-75432"></a>

## ConvertFrameTimeToLiveLinkWorldTime

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.cpp, строка 39 · function

```
FLiveLinkWorldTime ConvertFrameTimeToLiveLinkWorldTime(const FFrameTime & FrameTime,const FFrameRate & FrameRate,const FFrameTime & FrameTimeEqualToWorldFrameTime,const FLiveLinkWorldTime & LiveLinkWorldTime)
```

AST · строки 39–44

```
41 Объявляет — FFrameTime DiffFrameTime = FrameTime - FrameTimeEqualToWorldFrameTime;
42 Объявляет — double DiffSeconds = FrameRate.AsSeconds(DiffFrameTime);
43 Возвращает FLiveLinkWorldTime(DiffSeconds + LiveLinkWorldTime.GetOffsettedTime(), 0.0)
```

<a id="sym-75433"></a>

## LiveLinkSectionTemplateUtils::AreChannelsUsable

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.cpp, строка 57 · function

```
bool LiveLinkSectionTemplateUtils::AreChannelsUsable(const TArray<ChannelType> & Channels)
```

AST · строки 57–74

```
60 Если (Channels.Num() <= 0)
62   Возвращает true
65 Перебор — for (const ChannelType& Channel : Channels)
67   Если (Channel.GetTimes().Num() > 0 || Channel.GetDefault().IsSet())
69     Возвращает true
73 Возвращает false
```

<a id="sym-75434"></a>

## FMovieSceneLiveLinkSectionTemplate::FMovieSceneLiveLinkSectionTemplate

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.cpp, строка 78 · function

```
FMovieSceneLiveLinkSectionTemplate::FMovieSceneLiveLinkSectionTemplate()
```

AST · строки 78–83

```
81 Записывает в bMustDoInterpolation значение AreChannelKeyCountEqual() == false
82 Записывает в bIsSectionUsable значение CacheIsSectionUsable()
```

<a id="sym-75435"></a>

## FMovieSceneLiveLinkSectionTemplate::FMovieSceneLiveLinkSectionTemplate

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.cpp, строка 85 · function

```
FMovieSceneLiveLinkSectionTemplate::FMovieSceneLiveLinkSectionTemplate(const UMovieSceneLiveLinkSection & Section,const UMovieScenePropertyTrack & Track)
```

AST · строки 85–107

```
86 Инициализирует — : FMovieScenePropertySectionTemplate(Track.GetPropertyName(), Track.GetPropertyPath().ToString()) , SubjectPreset(Section.SubjectPreset) , ChannelMask(Section.ChannelMask) , StaticData(Section.StaticData)
91 Перебор — for (const UMovieSceneLiveLinkSubSection* SubSection : Section.SubSections)
93   Вызывает SubSectionsData.Add(SubSection->SubSectionData)
97 Записывает в bMustDoInterpolation значение AreChannelKeyCountEqual() == false
100 Записывает в bIsSectionUsable значение CacheIsSectionUsable()
101 Если (SubjectPreset.Key.SubjectName.Name != NAME_None && !bIsSectionUsable)
103   Вызывает UE_LOGF(LogLiveLinkMovieScene, Verbose, "Subject '%ls' LiveLinkSection isn't usable. No samples were recorded.", *SubjectPreset.Key.SubjectName.ToString())
106 Вызывает InitializePropertyHandlers()
```

<a id="sym-75436"></a>

## FMovieSceneLiveLinkSectionTemplate::FMovieSceneLiveLinkSectionTemplate

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.cpp, строка 109 · function

```
FMovieSceneLiveLinkSectionTemplate::FMovieSceneLiveLinkSectionTemplate(const FMovieSceneLiveLinkSectionTemplate & InOther)
```

AST · строки 109–119

```
110 Инициализирует — : Super(InOther) , SubjectPreset(InOther.SubjectPreset) , ChannelMask(InOther.ChannelMask) , SubSectionsData(InOther.SubSectionsData) , bMustDoInterpolation(InOther.bMustDoInterpolation) , bIsSectionUsable(InOther.bIsSectionUsable) , StaticData(InOther.StaticData)
118 Вызывает InitializePropertyHandlers()
```

<a id="sym-75437"></a>

## FMovieSceneLiveLinkSectionTemplate::Serialize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.cpp, строка 121 · function

```
bool FMovieSceneLiveLinkSectionTemplate::Serialize(FArchive & Ar)
```

AST · строки 121–161

```
123 Вызывает Ar.UsingCustomVersion(FLiveLinkCustomVersion::GUID)
125 Объявляет — UScriptStruct& Struct = GetScriptStructImpl();
128 Если (!Ar.IsCountingMemory())
130   Вызывает Struct.SerializeTaggedProperties(Ar, (uint8*)this, &Struct, nullptr)
133 Если (Ar.IsLoading())
135   Если (Ar.CustomVer(FLiveLinkCustomVersion::GUID) >= FLiveLinkCustomVersion::NewLiveLinkRoleSystem)
137     Записывает в StaticData значение MakeShared<FLiveLinkStaticDataStruct>()
139     Объявляет — bool bValidStaticData = false;
140     Операция — Ar << bValidStaticData
141     Если (bValidStaticData)
143       Операция — Ar << *StaticData
146     Вызывает InitializePropertyHandlers()
149 Иначе
149   Если (Ar.IsSaving())
151     Объявляет — bool bValidStaticData = StaticData.IsValid();
152     Операция — Ar << bValidStaticData
153     Если (bValidStaticData)
155       Операция — Ar << *StaticData
160 Возвращает true
```

<a id="sym-75438"></a>

## FMovieSceneLiveLinkSectionTemplate::GetLiveLinkFrameArray

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.cpp, строка 163 · function

```
bool FMovieSceneLiveLinkSectionTemplate::GetLiveLinkFrameArray(const FFrameTime & FrameTime,const FFrameTime & LowerBound,const FFrameTime & UpperBound,TArray<FLiveLinkFrameDataStruct> & LiveLinkFrameDataArray,const FFrameRate & FrameRate) const
```

AST · строки 163–250

```
167 Объявляет — TOptional<FQualifiedFrameTime> TimeCodeFrameTime = FApp::GetCurrentFrameTime();
170 Объявляет — const bool bAlwaysSendInterpolated = CVarSequencerAlwaysSendInterpolatedLiveLink->GetInt() == 0 ? false : true;
172 Объявляет — bool bSendInterpolated = bAlwaysSendInterpolated || !TimeCodeFrameTime.IsSet() || LowerBound == UpperBound || bMustDoInterpolation;
173 Объявляет — FLiveLinkWorldTime WorldTime = FLiveLinkWorldTime();
175 Если (!bSendInterpolated)
177   Объявляет — FFrameTime FrameRangeEnd = LowerBound > UpperBound ? LowerBound : UpperBound;
178   Объявляет — FFrameTime FrameRangeStart = LowerBound > UpperBound ? UpperBound : LowerBound;
180   Объявляет — TArrayView<const FFrameNumber> Times;
181   Вызывает GetFirstTimeArray(Times)
183   Объявляет — int32 EndIndex = INDEX_NONE, StartIndex = INDEX_NONE;
184   Записывает в EndIndex значение Algo::LowerBound(Times, FrameRangeEnd.FrameNumber)
186   Объявляет — FFrameNumber Frame;
187   Если (EndIndex != INDEX_NONE)
189     Если (EndIndex >= Times.Num())
191       Записывает в EndIndex значение Times.Num() - 1
194     Записывает в StartIndex значение Algo::UpperBound(Times, FrameRangeStart.FrameNumber)
195     Если (StartIndex == INDEX_NONE)
197       Записывает в StartIndex значение EndIndex
201   Иначе
203     Записывает в StartIndex значение Algo::UpperBound(Times, FrameRangeStart.FrameNumber)
204     Если (StartIndex >= Times.Num())
206       Записывает в StartIndex значение Times.Num() - 1
208     Если (StartIndex != INDEX_NONE)
210       Записывает в EndIndex значение StartIndex
213   Записывает в bSendInterpolated значение true
214   Если (EndIndex != INDEX_NONE)
216     Вызывает UE_LOGF(LogLiveLinkMovieScene, Verbose, "Send Key LiveLink Start/End Index '%d'  '%d'", StartIndex,EndIndex)
217     Цикл — for (int32 Index = StartIndex; Index <= EndIndex; ++Index)
219       Записывает в Frame значение Times[Index]
220       Если (Frame > FrameRangeStart && Frame <= FrameRangeEnd)
222         Вызывает UE_LOGF(LogLiveLinkMovieScene, Verbose, "Send Key LiveLink Key Index '%d'", Index)
223         Записывает в bSendInterpolated значение false
224         Объявляет — const FLiveLinkWorldTime LiveLinkWorldTime = ConvertFrameTimeToLiveLinkWorldTime(Times[Index], FrameRate, FrameTime, WorldTime);
226         Объявляет — TOptional<FQualifiedFrameTime> TimecodeTime;
227         Если (TimeCodeFrameTime.IsSet())
229           Записывает в TimecodeTime значение ConvertFrameTimeToTimeCodeTime(Times[Index], FrameRate, FrameTime, TimeCodeFrameTime.GetValue())
232         Объявляет — FLiveLinkFrameDataStruct NewFrameStruct(SubjectPreset.Role.GetDefaultObject()->GetFrameDataStruct());
233         Вызывает FillFrame(Index, LiveLinkWorldTime, TimecodeTime, NewFrameStruct)
235         Вызывает LiveLinkFrameDataArray.Add(MoveTemp(NewFrameStruct))
241 Если (bSendInterpolated)
244   Объявляет — FLiveLinkFrameDataStruct NewFrameStruct(SubjectPreset.Role.GetDefaultObject()->GetFrameDataStruct());
245   Вызывает FillFrameInterpolated(FrameTime, WorldTime, TimeCodeFrameTime, NewFrameStruct)
247   Вызывает LiveLinkFrameDataArray.Add(MoveTemp(NewFrameStruct))
249 Возвращает true
```

<a id="sym-75439"></a>

## FMovieSceneLiveLinkSectionTemplate::FillFrame

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.cpp, строка 252 · function

```
void FMovieSceneLiveLinkSectionTemplate::FillFrame(int32 InKeyIndex,const FLiveLinkWorldTime & InWorldTime,const TOptional<FQualifiedFrameTime> & InTimecodeTime,FLiveLinkFrameDataStruct & OutFrame) const
```

AST · строки 252–268

```
254 Объявляет — FLiveLinkBaseFrameData* ContainerData = OutFrame.GetBaseData();
256 Если (InTimecodeTime.IsSet())
258   Записывает в ContainerData->MetaData.SceneTime значение InTimecodeTime.GetValue()
261 Записывает в ContainerData->WorldTime значение InWorldTime
263 Объявляет — const UScriptStruct* Container = SubjectPreset.Role.GetDefaultObject()->GetFrameDataStruct();
264 Перебор — for (TSharedPtr<IMovieSceneLiveLinkPropertyHandler> PropertyHandler : PropertyHandlers)
266   Вызывает PropertyHandler->FillFrame(InKeyIndex, InWorldTime, InTimecodeTime, *Container, OutFrame.GetBaseData())
```

<a id="sym-75440"></a>

## FMovieSceneLiveLinkSectionTemplate::FillFrameInterpolated

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.cpp, строка 270 · function

```
void FMovieSceneLiveLinkSectionTemplate::FillFrameInterpolated(const FFrameTime & InFrameTime,const FLiveLinkWorldTime & InWorldTime,const TOptional<FQualifiedFrameTime> & InTimecodeTime,FLiveLinkFrameDataStruct & OutFrame) const
```

AST · строки 270–286

```
272 Объявляет — FLiveLinkBaseFrameData* ContainerData = OutFrame.GetBaseData();
274 Если (InTimecodeTime.IsSet())
276   Записывает в ContainerData->MetaData.SceneTime значение InTimecodeTime.GetValue()
279 Записывает в ContainerData->WorldTime значение InWorldTime
281 Объявляет — const UScriptStruct* Container = SubjectPreset.Role.GetDefaultObject()->GetFrameDataStruct();
282 Перебор — for (TSharedPtr<IMovieSceneLiveLinkPropertyHandler> PropertyHandler : PropertyHandlers)
284   Вызывает PropertyHandler->FillFrameInterpolated(InFrameTime, InWorldTime, InTimecodeTime, *Container, OutFrame.GetBaseData())
```

<a id="sym-75441"></a>

## FMovieSceneLiveLinkSectionTemplate::EvaluateSwept

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.cpp, строка 288 · function

```
void FMovieSceneLiveLinkSectionTemplate::EvaluateSwept(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const TRange<FFrameNumber> & SweptRange,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

AST · строки 288–298

```
290 Объявляет — FMovieSceneLiveLinkSectionTemplatePersistentData* Data = PersistentData.FindSectionData<FMovieSceneLiveLinkSectionTemplatePersistentData>();
291 Если (bIsSectionUsable && Data && Data->LiveLinkSource.IsValid() && Data->LiveLinkSource->IsSourceStillValid() && SubjectPreset.Role)
293   Объявляет — TArray<FLiveLinkFrameDataStruct> LiveLinkFrameDataArray;
294   Вызывает GetLiveLinkFrameArray(Context.GetTime(), SweptRange.GetLowerBoundValue(), SweptRange.GetUpperBoundValue(), LiveLinkFrameDataArray, Context.GetFrameRate())
296   Вызывает Data->LiveLinkSource->PublishLiveLinkFrameData(LiveLinkFrameDataArray)
```

<a id="sym-75442"></a>

## FMovieSceneLiveLinkSectionTemplate::Evaluate

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.cpp, строка 300 · function

```
void FMovieSceneLiveLinkSectionTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

AST · строки 300–311

```
302 Объявляет — FMovieSceneLiveLinkSectionTemplatePersistentData* Data = PersistentData.FindSectionData<FMovieSceneLiveLinkSectionTemplatePersistentData>();
303 Если (bIsSectionUsable && Data && Data->LiveLinkSource.IsValid() && Data->LiveLinkSource->IsSourceStillValid() && SubjectPreset.Role)
305   Объявляет — TArray<FLiveLinkFrameDataStruct> LiveLinkFrameDataArray;
306   Объявляет — FFrameTime FrameTime = Context.GetTime();
307   Вызывает GetLiveLinkFrameArray(FrameTime, FrameTime, FrameTime, LiveLinkFrameDataArray, Context.GetFrameRate())
309   Вызывает Data->LiveLinkSource->PublishLiveLinkFrameData(LiveLinkFrameDataArray)
```

<a id="sym-75443"></a>

## FMovieSceneLiveLinkSectionTemplate::Setup

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.cpp, строка 313 · function

```
void FMovieSceneLiveLinkSectionTemplate::Setup(FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player) const
```

AST · строки 313–321

```
315 Если (StaticData)
317   Объявляет — FMovieSceneLiveLinkSectionTemplatePersistentData& Data = PersistentData.GetOrAddSectionData<FMovieSceneLiveLinkSectionTemplatePersistentData>();
318   Записывает в Data.LiveLinkSource значение FMovieSceneLiveLinkSource::CreateLiveLinkSource(SubjectPreset)
319   Вызывает Data.LiveLinkSource->PublishLiveLinkStaticData(*StaticData)
```

<a id="sym-75444"></a>

## FMovieSceneLiveLinkSectionTemplate::TearDown

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.cpp, строка 323 · function

```
void FMovieSceneLiveLinkSectionTemplate::TearDown(FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player) const
```

AST · строки 323–335

```
325 Объявляет — FMovieSceneLiveLinkSectionTemplatePersistentData* Data = PersistentData.FindSectionData<FMovieSceneLiveLinkSectionTemplatePersistentData>();
327 Если (Data && Data->LiveLinkSource.IsValid())
329   Если (Data->LiveLinkSource->IsSourceStillValid())
331     Вызывает FMovieSceneLiveLinkSource::RemoveLiveLinkSource(Data->LiveLinkSource)
333   Вызывает Data->LiveLinkSource.Reset()
```

<a id="sym-75445"></a>

## FMovieSceneLiveLinkSectionTemplate::InitializePropertyHandlers

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.cpp, строка 336 · function

```
void FMovieSceneLiveLinkSectionTemplate::InitializePropertyHandlers()
```

AST · строки 336–354

```
338 Если (SubjectPreset.Role)
340   Объявляет — const UScriptStruct* Container = SubjectPreset.Role.GetDefaultObject()->GetFrameDataStruct();
341   Перебор — for (FLiveLinkSubSectionData& SubSection : SubSectionsData)
343     Перебор — for (FLiveLinkPropertyData& PropertyDataElement : SubSection.Properties)
345       Объявляет — TSharedPtr<IMovieSceneLiveLinkPropertyHandler> NewHandler = LiveLinkPropertiesUtils::CreatePropertyHandler(*Container, &PropertyDataElement);
346       Если (NewHandler.IsValid())
348         Вызывает NewHandler->InitializeFromExistingChannels(*Container)
349         Вызывает PropertyHandlers.Add(NewHandler)
```

<a id="sym-75446"></a>

## FMovieSceneLiveLinkSectionTemplate::AreChannelKeyCountEqual

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.cpp, строка 356 · function

```
bool FMovieSceneLiveLinkSectionTemplate::AreChannelKeyCountEqual() const
```

AST · строки 356–426

```
358 Объявляет — int32 KeyCount = -1;
359 Перебор — for (const FLiveLinkSubSectionData& SubSectionData : SubSectionsData)
361   Перебор — for (const FLiveLinkPropertyData& SubSectionProperties : SubSectionData.Properties)
363     Перебор — for (const FMovieSceneFloatChannel& Channel : SubSectionProperties.FloatChannel)
365       Если (KeyCount == -1)
367         Записывает в KeyCount значение Channel.GetTimes().Num()
369       Иначе
369         Если (Channel.GetTimes().Num() != KeyCount)
371           Возвращает false
375     Перебор — for (const FMovieSceneBoolChannel& Channel : SubSectionProperties.BoolChannel)
377       Если (KeyCount == -1)
379         Записывает в KeyCount значение Channel.GetTimes().Num()
381       Иначе
381         Если (Channel.GetTimes().Num() != KeyCount)
383           Возвращает false
387     Перебор — for (const FMovieSceneIntegerChannel& Channel : SubSectionProperties.IntegerChannel)
389       Если (KeyCount == -1)
391         Записывает в KeyCount значение Channel.GetTimes().Num()
393       Иначе
393         Если (Channel.GetTimes().Num() != KeyCount)
395           Возвращает false
399     Перебор — for (const FMovieSceneByteChannel& Channel : SubSectionProperties.ByteChannel)
401       Если (KeyCount == -1)
403         Записывает в KeyCount значение Channel.GetTimes().Num()
405       Иначе
405         Если (Channel.GetTimes().Num() != KeyCount)
407           Возвращает false
411     Перебор — for (const FMovieSceneStringChannel& Channel : SubSectionProperties.StringChannel)
413       Если (KeyCount == -1)
415         Записывает в KeyCount значение Channel.GetTimes().Num()
417       Иначе
417         Если (Channel.GetTimes().Num() != KeyCount)
419           Возвращает false
425 Возвращает true
```

<a id="sym-75447"></a>

## FMovieSceneLiveLinkSectionTemplate::CacheIsSectionUsable

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.cpp, строка 428 · function

```
bool FMovieSceneLiveLinkSectionTemplate::CacheIsSectionUsable() const
```

AST · строки 428–462

```
430 Перебор — for (const FLiveLinkSubSectionData& SubSectionData : SubSectionsData)
432   Перебор — for (const FLiveLinkPropertyData& SubSectionProperties : SubSectionData.Properties)
434     Если (!LiveLinkSectionTemplateUtils::AreChannelsUsable(SubSectionProperties.FloatChannel))
436       Возвращает false
439     Если (!LiveLinkSectionTemplateUtils::AreChannelsUsable(SubSectionProperties.StringChannel))
441       Возвращает false
444     Если (!LiveLinkSectionTemplateUtils::AreChannelsUsable(SubSectionProperties.IntegerChannel))
446       Возвращает false
449     Если (!LiveLinkSectionTemplateUtils::AreChannelsUsable(SubSectionProperties.BoolChannel))
451       Возвращает false
454     Если (!LiveLinkSectionTemplateUtils::AreChannelsUsable(SubSectionProperties.ByteChannel))
456       Возвращает false
461 Возвращает true
```

<a id="sym-75448"></a>

## FMovieSceneLiveLinkSectionTemplate::GetFirstTimeArray

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.cpp, строка 464 · function

```
void FMovieSceneLiveLinkSectionTemplate::GetFirstTimeArray(TArrayView<const FFrameNumber> & OutKeyTimes) const
```

AST · строки 464–496

```
466 Перебор — for (const FLiveLinkSubSectionData& SubSectionData : SubSectionsData)
468   Перебор — for (const FLiveLinkPropertyData& SubSectionProperties : SubSectionData.Properties)
470     Перебор — for (const FMovieSceneFloatChannel& Channel : SubSectionProperties.FloatChannel)
472       Записывает в OutKeyTimes значение Channel.GetTimes()
475     Перебор — for (const FMovieSceneBoolChannel& Channel : SubSectionProperties.BoolChannel)
477       Записывает в OutKeyTimes значение Channel.GetTimes()
480     Перебор — for (const FMovieSceneIntegerChannel& Channel : SubSectionProperties.IntegerChannel)
482       Записывает в OutKeyTimes значение Channel.GetTimes()
485     Перебор — for (const FMovieSceneByteChannel& Channel : SubSectionProperties.ByteChannel)
487       Записывает в OutKeyTimes значение Channel.GetTimes()
490     Перебор — for (const FMovieSceneStringChannel& Channel : SubSectionProperties.StringChannel)
492       Записывает в OutKeyTimes значение Channel.GetTimes()
```

<a id="sym-75449"></a>

## FMovieSceneLiveLinkSectionTemplate::FMovieSceneLiveLinkSectionTemplate

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.h, строка 29 · prototype

```
FMovieSceneLiveLinkSectionTemplate::FMovieSceneLiveLinkSectionTemplate()
```

[Разбор связанной реализации](symbols-0076.md#sym-75434)

<a id="sym-75450"></a>

## FMovieSceneLiveLinkSectionTemplate::FMovieSceneLiveLinkSectionTemplate

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.h, строка 30 · prototype

```
FMovieSceneLiveLinkSectionTemplate::FMovieSceneLiveLinkSectionTemplate(const UMovieSceneLiveLinkSection & Section,const UMovieScenePropertyTrack & Track)
```

[Разбор связанной реализации](symbols-0076.md#sym-75435)

<a id="sym-75451"></a>

## FMovieSceneLiveLinkSectionTemplate::FMovieSceneLiveLinkSectionTemplate

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.h, строка 33 · prototype

```
FMovieSceneLiveLinkSectionTemplate::FMovieSceneLiveLinkSectionTemplate(const FMovieSceneLiveLinkSectionTemplate & InOther)
```

[Разбор связанной реализации](symbols-0076.md#sym-75436)

Комментарий исходника

```
Template is copied after being created. We need to re-link property storage to property handler
```

<a id="sym-75452"></a>

## FMovieSceneLiveLinkSectionTemplate::~FMovieSceneLiveLinkSectionTemplate

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.h, строка 35 · prototype

```
FMovieSceneLiveLinkSectionTemplate::~FMovieSceneLiveLinkSectionTemplate()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-75453"></a>

## FMovieSceneLiveLinkSectionTemplate::Serialize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.h, строка 39 · prototype

```
bool FMovieSceneLiveLinkSectionTemplate::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0076.md#sym-75437)

Комментарий исходника

```
Implementing Serialize to adjust old data and save static data
```

<a id="sym-75454"></a>

## FMovieSceneLiveLinkSectionTemplate::GetLiveLinkFrameArray

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.h, строка 42 · prototype

```
bool FMovieSceneLiveLinkSectionTemplate::GetLiveLinkFrameArray(const FFrameTime & FrameTime,const FFrameTime & LowerBound,const FFrameTime & UpperBound,TArray<FLiveLinkFrameDataStruct> & LiveLinkFrameDataArray,const FFrameRate & FrameRate) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75438)

<a id="sym-75455"></a>

## FMovieSceneLiveLinkSectionTemplate::FillFrame

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.h, строка 43 · prototype

```
void FMovieSceneLiveLinkSectionTemplate::FillFrame(int32 InKeyIndex,const FLiveLinkWorldTime & InWorldTime,const TOptional<FQualifiedFrameTime> & InTimecodeTime,FLiveLinkFrameDataStruct & OutFrame) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75439)

<a id="sym-75456"></a>

## FMovieSceneLiveLinkSectionTemplate::FillFrameInterpolated

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.h, строка 44 · prototype

```
void FMovieSceneLiveLinkSectionTemplate::FillFrameInterpolated(const FFrameTime & InFrameTime,const FLiveLinkWorldTime & InWorldTime,const TOptional<FQualifiedFrameTime> & InTimecodeTime,FLiveLinkFrameDataStruct & OutFrame) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75440)

<a id="sym-75457"></a>

## FMovieSceneLiveLinkSectionTemplate::GetScriptStructImpl

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.h, строка 47 · function

```
UScriptStruct & FMovieSceneLiveLinkSectionTemplate::GetScriptStructImpl() const
```

Границы Ctags · строки 47–47

```
47 Возвращает *StaticStruct()
```

<a id="sym-75458"></a>

## FMovieSceneLiveLinkSectionTemplate::Evaluate

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.h, строка 48 · prototype

```
void FMovieSceneLiveLinkSectionTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75442)

<a id="sym-75459"></a>

## FMovieSceneLiveLinkSectionTemplate::EvaluateSwept

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.h, строка 50 · prototype

```
void FMovieSceneLiveLinkSectionTemplate::EvaluateSwept(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const TRange<FFrameNumber> & SweptRange,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75441)

<a id="sym-75460"></a>

## FMovieSceneLiveLinkSectionTemplate::SetupOverrides

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.h, строка 52 · function

```
void FMovieSceneLiveLinkSectionTemplate::SetupOverrides()
```

Передаёт управление EnableOverrides с аргументами RequiresSetupFlag | RequiresTearDownFlag . Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает EnableOverrides(RequiresSetupFlag | RequiresTearDownFlag )
```

<a id="sym-75461"></a>

## FMovieSceneLiveLinkSectionTemplate::Setup

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.h, строка 56 · prototype

```
void FMovieSceneLiveLinkSectionTemplate::Setup(FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75443)

<a id="sym-75462"></a>

## FMovieSceneLiveLinkSectionTemplate::TearDown

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.h, строка 57 · prototype

```
void FMovieSceneLiveLinkSectionTemplate::TearDown(FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75444)

<a id="sym-75463"></a>

## FMovieSceneLiveLinkSectionTemplate::FillPropertyArray

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.h, строка 60 · prototype

```
void FMovieSceneLiveLinkSectionTemplate::FillPropertyArray(int32 InKeyIndex,const FLiveLinkPropertyData & InSourceData,FArrayProperty * InSourceArray,void * InDestinationAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-75464"></a>

## FMovieSceneLiveLinkSectionTemplate::FillPropertyArrayInterpolated

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.h, строка 61 · prototype

```
void FMovieSceneLiveLinkSectionTemplate::FillPropertyArrayInterpolated(const FFrameTime & InFrameTime,const FLiveLinkPropertyData & InSourceData,FArrayProperty * InSourceArray,void * InDestinationAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-75465"></a>

## FMovieSceneLiveLinkSectionTemplate::InitializePropertyHandlers

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.h, строка 63 · prototype

```
void FMovieSceneLiveLinkSectionTemplate::InitializePropertyHandlers()
```

[Разбор связанной реализации](symbols-0076.md#sym-75445)

<a id="sym-75466"></a>

## FMovieSceneLiveLinkSectionTemplate::AreChannelKeyCountEqual

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.h, строка 65 · prototype

```
bool FMovieSceneLiveLinkSectionTemplate::AreChannelKeyCountEqual() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75446)

<a id="sym-75467"></a>

## FMovieSceneLiveLinkSectionTemplate::CacheIsSectionUsable

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.h, строка 66 · prototype

```
bool FMovieSceneLiveLinkSectionTemplate::CacheIsSectionUsable() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75447)

<a id="sym-75468"></a>

## FMovieSceneLiveLinkSectionTemplate::GetFirstTimeArray

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSectionTemplate.h, строка 67 · prototype

```
void FMovieSceneLiveLinkSectionTemplate::GetFirstTimeArray(TArrayView<const FFrameNumber> & OutKeyTimes) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75448)

<a id="sym-75469"></a>

## FMovieSceneLiveLinkSource::FMovieSceneLiveLinkSource

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSource.cpp, строка 9 · function

```
FMovieSceneLiveLinkSource::FMovieSceneLiveLinkSource()
```

AST · строки 9–12

```
10 Инициализирует — : Client(nullptr)
11 Пустое тело функции.
```

<a id="sym-75470"></a>

## FMovieSceneLiveLinkSource::CreateLiveLinkSource

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSource.cpp, строка 14 · function

```
TSharedPtr<FMovieSceneLiveLinkSource> FMovieSceneLiveLinkSource::CreateLiveLinkSource(const FLiveLinkSubjectPreset & InSubjectPreset)
```

AST · строки 14–27

```
16 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
18 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
20   Объявляет — ILiveLinkClient* LiveLinkClient = &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
21   Объявляет — TSharedPtr<FMovieSceneLiveLinkSource> Source = MakeShared<FMovieSceneLiveLinkSource>();
22   Записывает в Source->SubjectPreset значение InSubjectPreset
23   Вызывает LiveLinkClient->AddSource(Source)
24   Возвращает Source
26 Возвращает TSharedPtr<FMovieSceneLiveLinkSource>()
```

<a id="sym-75471"></a>

## FMovieSceneLiveLinkSource::RemoveLiveLinkSource

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSource.cpp, строка 29 · function

```
void FMovieSceneLiveLinkSource::RemoveLiveLinkSource(TSharedPtr<FMovieSceneLiveLinkSource> InSource)
```

AST · строки 29–45

```
31 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
33 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
35   Объявляет — ILiveLinkClient* LiveLinkClient = &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
38   Если (InSource->PreviousSubjectEnabled.Source.IsValid() && LiveLinkClient->IsSubjectEnabled(InSource->SubjectPreset.Key, false))
40     Вызывает LiveLinkClient->SetSubjectEnabled(InSource->PreviousSubjectEnabled, true)
43   Вызывает LiveLinkClient->RemoveSource(InSource)
```

<a id="sym-75472"></a>

## FMovieSceneLiveLinkSource::ReceiveClient

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSource.cpp, строка 47 · function

```
void FMovieSceneLiveLinkSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

AST · строки 47–71

```
49 Записывает в Client значение InClient
50 Записывает в SourceGuid значение InSourceGuid
53 Записывает в SubjectPreset.Key.Source значение SourceGuid
54 Записывает в SubjectPreset.bEnabled значение true
57 Объявляет — const bool bIncludeDisabledSubjects = false;
58 Объявляет — const bool bIncludeVirtualSubjects = false;
59 Объявляет — TArray<FLiveLinkSubjectKey> EnabledSubjects = Client->GetSubjects(bIncludeDisabledSubjects, bIncludeVirtualSubjects);
60 Объявляет — const FLiveLinkSubjectKey* FoundSubjectPtr = EnabledSubjects.FindByPredicate([this](const FLiveLinkSubjectKey& InOther) { return SubjectPreset.Key.SubjectName.Name == InOther.SubjectName.Name; });
61 Если (FoundSubjectPtr && FoundSubjectPtr->Source != SourceGuid)
63   Записывает в PreviousSubjectEnabled значение *FoundSubjectPtr
65 Иначе
67   Вызывает PreviousSubjectEnabled.Source.Invalidate()
70 Вызывает Client->CreateSubject(SubjectPreset)
```

<a id="sym-75473"></a>

## FMovieSceneLiveLinkSource::ReceiveClient::__anonc5697d220102

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSource.cpp, строка 60 · function

```
FMovieSceneLiveLinkSource::ReceiveClient::__anonc5697d220102(const FLiveLinkSubjectKey& InOther)
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — [this]
60 Возвращает SubjectPreset.Key.SubjectName.Name == InOther.SubjectName.Name
```

<a id="sym-75474"></a>

## FMovieSceneLiveLinkSource::InitializeSettings

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSource.cpp, строка 73 · function

```
void FMovieSceneLiveLinkSource::InitializeSettings(ULiveLinkSourceSettings * Settings)
```

AST · строки 73–78

```
75 Вызывает ILiveLinkSource::InitializeSettings(Settings)
77 Записывает в Settings->BufferSettings.MaxNumberOfFrameToBuffered значение 1
```

<a id="sym-75475"></a>

## FMovieSceneLiveLinkSource::IsSourceStillValid

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSource.cpp, строка 80 · function

```
bool FMovieSceneLiveLinkSource::IsSourceStillValid() const
```

Результат определяет оператор != для левого операнда Client и правого операнда nullptr.

AST · строки 80–83

```
82 Возвращает Client != nullptr
```

<a id="sym-75476"></a>

## FMovieSceneLiveLinkSource::RequestSourceShutdown

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSource.cpp, строка 85 · function

```
bool FMovieSceneLiveLinkSource::RequestSourceShutdown()
```

AST · строки 85–89

```
87 Записывает в Client значение nullptr
88 Возвращает true
```

<a id="sym-75477"></a>

## FMovieSceneLiveLinkSource::GetSourceMachineName

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSource.cpp, строка 91 · function

```
FText FMovieSceneLiveLinkSource::GetSourceMachineName() const
```

AST · строки 91–94

```
93 Возвращает FText().FromString(FPlatformProcess::ComputerName())
```

<a id="sym-75478"></a>

## FMovieSceneLiveLinkSource::GetSourceStatus

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSource.cpp, строка 96 · function

```
FText FMovieSceneLiveLinkSource::GetSourceStatus() const
```

Возвращает результат NSLOCTEXT с аргументами  "MovieSceneLiveLinkSource", "MovieSceneLiveLinkSourceStatus", "Active" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает NSLOCTEXT( "MovieSceneLiveLinkSource", "MovieSceneLiveLinkSourceStatus", "Active" )
```

<a id="sym-75479"></a>

## FMovieSceneLiveLinkSource::GetSourceType

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSource.cpp, строка 101 · function

```
FText FMovieSceneLiveLinkSource::GetSourceType() const
```

AST · строки 101–106

```
103 Возвращает FText::Format(NSLOCTEXT("FMovieSceneLiveLinkSource", "MovieSceneLiveLinkSourceType", "{0} ({1})"), FText::FromString(UE::LiveLink::SourceTypes::SequencerSourcePrefix), FText::FromName(SubjectPreset.Key.SubjectName))
```

<a id="sym-75480"></a>

## FMovieSceneLiveLinkSource::PublishLiveLinkStaticData

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSource.cpp, строка 108 · function

```
void FMovieSceneLiveLinkSource::PublishLiveLinkStaticData(FLiveLinkStaticDataStruct & StaticData)
```

AST · строки 108–115

```
110 Вызывает check(Client != nullptr)
112 Объявляет — FLiveLinkStaticDataStruct TempStaticData;
113 Вызывает TempStaticData.InitializeWith(StaticData)
114 Вызывает Client->PushSubjectStaticData_AnyThread(SubjectPreset.Key, SubjectPreset.Role, MoveTemp(TempStaticData))
```

<a id="sym-75481"></a>

## FMovieSceneLiveLinkSource::PublishLiveLinkFrameData

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSource.cpp, строка 117 · function

```
void FMovieSceneLiveLinkSource::PublishLiveLinkFrameData(TArray<FLiveLinkFrameDataStruct> & LiveLinkFrameDataArray)
```

AST · строки 117–125

```
119 Вызывает check(Client != nullptr)
120 Перебор — for (FLiveLinkFrameDataStruct& LiveLinkFrame : LiveLinkFrameDataArray)
123   Вызывает Client->PushSubjectFrameData_AnyThread(SubjectPreset.Key, MoveTemp(LiveLinkFrame))
```

<a id="sym-75482"></a>

## FMovieSceneLiveLinkSource::FMovieSceneLiveLinkSource

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSource.h, строка 14 · prototype

```
FMovieSceneLiveLinkSource::FMovieSceneLiveLinkSource()
```

[Разбор связанной реализации](symbols-0076.md#sym-75469)

<a id="sym-75483"></a>

## FMovieSceneLiveLinkSource::~FMovieSceneLiveLinkSource

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSource.h, строка 15 · prototype

```
FMovieSceneLiveLinkSource::~FMovieSceneLiveLinkSource()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-75484"></a>

## FMovieSceneLiveLinkSource::CreateLiveLinkSource

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSource.h, строка 16 · prototype

```
TSharedPtr<FMovieSceneLiveLinkSource> FMovieSceneLiveLinkSource::CreateLiveLinkSource(const FLiveLinkSubjectPreset & SubjectPreset)
```

[Разбор связанной реализации](symbols-0076.md#sym-75470)

<a id="sym-75485"></a>

## FMovieSceneLiveLinkSource::RemoveLiveLinkSource

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSource.h, строка 17 · prototype

```
void FMovieSceneLiveLinkSource::RemoveLiveLinkSource(TSharedPtr<FMovieSceneLiveLinkSource> Source)
```

[Разбор связанной реализации](symbols-0076.md#sym-75471)

<a id="sym-75486"></a>

## FMovieSceneLiveLinkSource::PublishLiveLinkStaticData

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSource.h, строка 18 · prototype

```
void FMovieSceneLiveLinkSource::PublishLiveLinkStaticData(FLiveLinkStaticDataStruct & StaticData)
```

[Разбор связанной реализации](symbols-0076.md#sym-75480)

<a id="sym-75487"></a>

## FMovieSceneLiveLinkSource::PublishLiveLinkFrameData

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSource.h, строка 19 · prototype

```
void FMovieSceneLiveLinkSource::PublishLiveLinkFrameData(TArray<FLiveLinkFrameDataStruct> & LiveLinkFrameDataArray)
```

[Разбор связанной реализации](symbols-0076.md#sym-75481)

<a id="sym-75488"></a>

## FMovieSceneLiveLinkSource::ReceiveClient

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSource.h, строка 23 · prototype

```
void FMovieSceneLiveLinkSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

[Разбор связанной реализации](symbols-0076.md#sym-75472)

Комментарий исходника

```
ILiveLinkSource interface
```

<a id="sym-75489"></a>

## FMovieSceneLiveLinkSource::InitializeSettings

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSource.h, строка 24 · prototype

```
void FMovieSceneLiveLinkSource::InitializeSettings(ULiveLinkSourceSettings * Settings)
```

[Разбор связанной реализации](symbols-0076.md#sym-75474)

<a id="sym-75490"></a>

## FMovieSceneLiveLinkSource::IsSourceStillValid

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSource.h, строка 25 · prototype

```
bool FMovieSceneLiveLinkSource::IsSourceStillValid() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75475)

<a id="sym-75491"></a>

## FMovieSceneLiveLinkSource::RequestSourceShutdown

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSource.h, строка 26 · prototype

```
bool FMovieSceneLiveLinkSource::RequestSourceShutdown()
```

[Разбор связанной реализации](symbols-0076.md#sym-75476)

<a id="sym-75492"></a>

## FMovieSceneLiveLinkSource::GetSourceMachineName

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSource.h, строка 27 · prototype

```
FText FMovieSceneLiveLinkSource::GetSourceMachineName() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75477)

<a id="sym-75493"></a>

## FMovieSceneLiveLinkSource::GetSourceStatus

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSource.h, строка 28 · prototype

```
FText FMovieSceneLiveLinkSource::GetSourceStatus() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75478)

<a id="sym-75494"></a>

## FMovieSceneLiveLinkSource::GetSourceType

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSource.h, строка 29 · prototype

```
FText FMovieSceneLiveLinkSource::GetSourceType() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75479)

<a id="sym-75495"></a>

## FLiveLinkPropertyData::FLiveLinkPropertyData

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkStructProperties.cpp, строка 26 · prototype

```
FLiveLinkPropertyData::FLiveLinkPropertyData()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-75496"></a>

## FLiveLinkPropertyData::~FLiveLinkPropertyData

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkStructProperties.cpp, строка 27 · prototype

```
FLiveLinkPropertyData::~FLiveLinkPropertyData()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-75497"></a>

## LiveLinkPropertiesUtils::CreateHandlerFromProperty

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkStructProperties.cpp, строка 31 · function

```
TSharedPtr<IMovieSceneLiveLinkPropertyHandler> LiveLinkPropertiesUtils::CreateHandlerFromProperty(FProperty * InProperty,const FLiveLinkStructPropertyBindings & InBinding,FLiveLinkPropertyData * InPropertyData)
```

AST · строки 31–77

```
33 Если (InProperty->IsA(FFloatProperty::StaticClass()))
35   Возвращает MakeShared<FMovieSceneLiveLinkPropertyHandler<float>>(InBinding, InPropertyData)
37 Иначе
37   Если (InProperty->IsA(FIntProperty::StaticClass()))
39     Возвращает MakeShared<FMovieSceneLiveLinkPropertyHandler<int32>>(InBinding, InPropertyData)
41   Иначе
41     Если (InProperty->IsA(FBoolProperty::StaticClass()))
43       Возвращает MakeShared<FMovieSceneLiveLinkPropertyHandler<bool>>(InBinding, InPropertyData)
45     Иначе
45       Если (InProperty->IsA(FStrProperty::StaticClass()))
47         Возвращает MakeShared<FMovieSceneLiveLinkPropertyHandler<FString>>(InBinding, InPropertyData)
49       Иначе
49         Если (InProperty->IsA(FByteProperty::StaticClass()))
51           Возвращает MakeShared<FMovieSceneLiveLinkPropertyHandler<uint8>>(InBinding, InPropertyData)
53         Иначе
53           Если (InProperty->IsA(FEnumProperty::StaticClass()))
55             Возвращает MakeShared<FMovieSceneLiveLinkEnumHandler>(InBinding, InPropertyData)
57           Иначе
57             Если (InProperty->IsA(FStructProperty::StaticClass()))
59               Если (FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
61                 Если (StructProperty->Struct->GetFName() == NAME_Transform)
63                   Возвращает MakeShared<FMovieSceneLiveLinkTransformHandler>(InBinding, InPropertyData)
65                 Иначе
65                   Если (StructProperty->Struct->GetFName() == NAME_Vector)
67                     Возвращает MakeShared<FMovieSceneLiveLinkPropertyHandler<FVector>>(InBinding, InPropertyData)
69                   Иначе
69                     Если (StructProperty->Struct->GetFName() == NAME_Color)
71                       Возвращает MakeShared<FMovieSceneLiveLinkPropertyHandler<FColor>>(InBinding, InPropertyData)
76 Возвращает TSharedPtr<IMovieSceneLiveLinkPropertyHandler>()
```

<a id="sym-75498"></a>

## LiveLinkPropertiesUtils::CreatePropertyHandler

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkStructProperties.cpp, строка 79 · function

```
TSharedPtr<IMovieSceneLiveLinkPropertyHandler> LiveLinkPropertiesUtils::CreatePropertyHandler(const UScriptStruct & InStruct,FLiveLinkPropertyData * InPropertyData)
```

AST · строки 79–96

```
81 Объявляет — FLiveLinkStructPropertyBindings PropertyBinding(InPropertyData->PropertyName, InPropertyData->PropertyName.ToString());
82 Объявляет — FProperty* PropertyPtr = PropertyBinding.GetProperty(InStruct);
83 Если (PropertyPtr == nullptr)
85   Возвращает TSharedPtr<IMovieSceneLiveLinkPropertyHandler>()
88 Если (PropertyPtr->IsA(FArrayProperty::StaticClass()))
90   Возвращает CreateHandlerFromProperty(CastFieldChecked<FArrayProperty>(PropertyPtr)->Inner, PropertyBinding, InPropertyData)
92 Иначе
94   Возвращает CreateHandlerFromProperty(PropertyPtr, PropertyBinding, InPropertyData)
```

<a id="sym-75499"></a>

## FLiveLinkSubSectionData::Serialize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkStructProperties.cpp, строка 100 · function

```
bool FLiveLinkSubSectionData::Serialize(FArchive & Ar)
```

AST · строки 100–157

```
102 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
104 Если (Ar.IsPersistent() && !Ar.IsObjectReferenceCollector())
106   Объявляет — TArray<uint8> DataBuffer;
107   Объявляет — int32 UncompressedBufferSize = 0;
108   Объявляет — const UScriptStruct* Struct = FLiveLinkSubSectionData::StaticStruct();
110   Если (Ar.IsLoading())
112     Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::LiveLinkCompressSubSectionData)
115       Возвращает false
119     Операция — Ar << UncompressedBufferSize
120     Вызывает DataBuffer.SetNumUninitialized(UncompressedBufferSize)
122     Если (UncompressedBufferSize > 0)
124       Вызывает Ar.SerializeCompressedNew(DataBuffer.GetData(), DataBuffer.Num(), NAME_Oodle, NAME_Oodle, COMPRESS_BiasMemory)
127     Объявляет — FMemoryReader Reader(DataBuffer);
128     Объявляет — FObjectAndNameAsStringProxyArchive StructAr(Reader, false);
130     Вызывает Struct->SerializeTaggedProperties(StructAr, (uint8*)this, Struct, nullptr)
131     Возвращает true
133   Иначе
133     Если (CVarLiveLinkCompressSubSectionData.GetValueOnAnyThread())
135       Объявляет — FMemoryWriter MemoryWriter(DataBuffer);
137       Объявляет — FObjectAndNameAsStringProxyArchive StructAr(MemoryWriter, false);
139       Вызывает Struct->SerializeTaggedProperties(StructAr, (uint8*)this, Struct, nullptr)
142       Записывает в UncompressedBufferSize значение DataBuffer.Num()
144       Операция — Ar << UncompressedBufferSize
146       Если (UncompressedBufferSize > 0)
148         Вызывает Ar.SerializeCompressedNew(DataBuffer.GetData(), DataBuffer.Num(), NAME_Oodle, NAME_Oodle, COMPRESS_BiasMemory)
151       Возвращает true
156 Возвращает false
```

<a id="sym-75500"></a>

## FLiveLinkStructPropertyBindings::FLiveLinkStructPropertyBindings

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkStructPropertyBindings.cpp, строка 14 · function

```
FLiveLinkStructPropertyBindings::FLiveLinkStructPropertyBindings(FName InPropertyName,const FString & InPropertyPath)
```

AST · строки 14–18

```
15 Инициализирует — : PropertyPath(InPropertyPath) , PropertyName(InPropertyName)
17 Пустое тело функции.
```

<a id="sym-75501"></a>

## FLiveLinkStructPropertyBindings::CacheBinding

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkStructPropertyBindings.cpp, строка 20 · function

```
void FLiveLinkStructPropertyBindings::CacheBinding(const UScriptStruct & InStruct)
```

AST · строки 20–24

```
22 Объявляет — FPropertyWrapper Property = FindProperty(InStruct, PropertyPath);
23 Вызывает PropertyCache.Add(FPropertyNameKey(InStruct.GetFName(), PropertyName), Property)
```

<a id="sym-75502"></a>

## FLiveLinkStructPropertyBindings::GetProperty

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkStructPropertyBindings.cpp, строка 26 · function

```
FProperty * FLiveLinkStructPropertyBindings::GetProperty(const UScriptStruct & InStruct) const
```

AST · строки 26–35

```
28 Объявляет — FPropertyWrapper FoundProperty = PropertyCache.FindRef(FPropertyNameKey(InStruct.GetFName(), PropertyName));
29 Если (FProperty* Property = FoundProperty.GetProperty())
31   Возвращает Property
34 Возвращает FindProperty(InStruct, PropertyPath).GetProperty()
```

<a id="sym-75503"></a>

## FLiveLinkStructPropertyBindings::GetCurrentValueForEnumAt

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkStructPropertyBindings.cpp, строка 37 · function

```
int64 FLiveLinkStructPropertyBindings::GetCurrentValueForEnumAt(int32 InIndex,const UScriptStruct & InStruct,const void * InSourceAddress)
```

AST · строки 37–78

```
39 Объявляет — FPropertyWrapper FoundProperty = FindOrAdd(InStruct);
41 Если (FProperty* Property = FoundProperty.GetProperty())
43   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
45     Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(ArrayProperty->Inner))
47       Объявляет — const void* BaseAddr = FoundProperty.GetPropertyAddress<void>(InSourceAddress, 0);
48       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, BaseAddr);
49       Вызывает ArrayHelper.ExpandForIndex(InIndex)
50       Объявляет — const void* ValueAddr = ArrayHelper.GetRawPtr(InIndex);
52       Объявляет — FNumericProperty* UnderlyingProperty = EnumProperty->GetUnderlyingProperty();
53       Возвращает UnderlyingProperty->GetSignedIntPropertyValue(ValueAddr)
55     Иначе
57       Вызывает UE_LOGF(LogLiveLinkMovieScene, Error, "Mismatch in property binding evaluation. %ls is not of type: %ls", *Property->GetName(), *FEnumProperty::StaticClass()->GetName())
60   Иначе
62     Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
64       Объявляет — FNumericProperty* UnderlyingProperty = EnumProperty->GetUnderlyingProperty();
65       Объявляет — const void* ValueAddr = FoundProperty.GetPropertyAddress<void>(InSourceAddress, InIndex);
66       Возвращает UnderlyingProperty->GetSignedIntPropertyValue(ValueAddr)
68     Иначе
70       Вызывает UE_LOGF(LogLiveLinkMovieScene, Error, "Mismatch in property binding evaluation. %ls is not of type: %ls", *Property->GetName(), *FEnumProperty::StaticClass()->GetName())
77 Возвращает 0
```

<a id="sym-75504"></a>

## FLiveLinkStructPropertyBindings::SetCurrentValueForEnumAt

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkStructPropertyBindings.cpp, строка 80 · function

```
void FLiveLinkStructPropertyBindings::SetCurrentValueForEnumAt(int32 InIndex,const UScriptStruct & InStruct,void * InSourceAddress,int64 InValue)
```

AST · строки 80–117

```
82 Объявляет — FPropertyWrapper FoundProperty = FindOrAdd(InStruct);
84 Если (FProperty* Property = FoundProperty.GetProperty())
86   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
88     Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(ArrayProperty->Inner))
90       Объявляет — const void* BaseAddr = FoundProperty.GetPropertyAddress<void>(InSourceAddress, 0);
91       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, BaseAddr);
92       Вызывает ArrayHelper.ExpandForIndex(InIndex)
93       Объявляет — void* ValueAddr = ArrayHelper.GetRawPtr(InIndex);
95       Объявляет — FNumericProperty* UnderlyingProperty = EnumProperty->GetUnderlyingProperty();
96       Вызывает UnderlyingProperty->SetIntPropertyValue(ValueAddr, InValue)
98     Иначе
100       Вызывает UE_LOGF(LogLiveLinkMovieScene, Error, "Mismatch in property binding evaluation. %ls is not of type: %ls", *Property->GetName(), *FEnumProperty::StaticClass()->GetName())
103   Иначе
105     Если (FEnumProperty* EnumProperty = CastFieldChecked<FEnumProperty>(Property))
107       Объявляет — FNumericProperty* UnderlyingProperty = EnumProperty->GetUnderlyingProperty();
108       Объявляет — void* ValueAddr = FoundProperty.GetPropertyAddress<void>(InSourceAddress, InIndex);
109       Вызывает UnderlyingProperty->SetIntPropertyValue(ValueAddr, InValue)
111     Иначе
113       Вызывает UE_LOGF(LogLiveLinkMovieScene, Error, "Mismatch in property binding evaluation. %ls is not of type: %ls", *Property->GetName(), *FEnumProperty::StaticClass()->GetName())
```

<a id="sym-75505"></a>

## FLiveLinkStructPropertyBindings::GetCurrentValue

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkStructPropertyBindings.cpp, строка 119 · function

```
bool FLiveLinkStructPropertyBindings::GetCurrentValue(const UScriptStruct & InStruct,const void * InSourceAddress)
```

Границы Ctags · строки 119–122

```
121 Возвращает GetCurrentValueAt<bool>(0, InStruct, InSourceAddress)
```

<a id="sym-75506"></a>

## FLiveLinkStructPropertyBindings::GetCurrentValueAt

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkStructPropertyBindings.cpp, строка 124 · function

```
bool FLiveLinkStructPropertyBindings::GetCurrentValueAt(int32 InIndex,const UScriptStruct & InStruct,const void * InSourceAddress)
```

Границы Ctags · строки 124–159

```
126 Объявляет — FPropertyWrapper FoundProperty = FindOrAdd(InStruct);
127 Если (FProperty* Property = FoundProperty.GetProperty())
129   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
131     Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(ArrayProperty->Inner))
133       Объявляет — const void* BaseAddr = FoundProperty.GetPropertyAddress<void>(InSourceAddress, 0);
134       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, BaseAddr);
135       Вызывает ArrayHelper.ExpandForIndex(InIndex)
136       Объявляет — const uint8* ValuePtr = ArrayHelper.GetRawPtr(InIndex);
137       Возвращает BoolProperty->GetPropertyValue(ValuePtr)
139     Иначе
141       Вызывает UE_LOGF(LogLiveLinkMovieScene, Error, "Mismatch in property binding evaluation. %ls is not of type: %ls", *Property->GetName(), *FBoolProperty::StaticClass()->GetName())
144   Иначе
146     Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
148       Объявляет — const uint8* ValuePtr = FoundProperty.GetPropertyAddress<uint8>(InSourceAddress, InIndex);
149       Возвращает BoolProperty->GetPropertyValue(ValuePtr)
151     Иначе
153       Вызывает UE_LOGF(LogLiveLinkMovieScene, Error, "Mismatch in property binding evaluation. %ls is not of type: %ls", *Property->GetName(), *FBoolProperty::StaticClass()->GetName())
158 Возвращает false
```

<a id="sym-75507"></a>

## FLiveLinkStructPropertyBindings::SetCurrentValue

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkStructPropertyBindings.cpp, строка 161 · function

```
void FLiveLinkStructPropertyBindings::SetCurrentValue(const UScriptStruct & InStruct,void * InSourceAddress,TCallTraits<bool>::ParamType InValue)
```

Границы Ctags · строки 161–164

```
163 Вызывает SetCurrentValueAt<bool>(0, InStruct, InSourceAddress, InValue)
```

<a id="sym-75508"></a>

## FLiveLinkStructPropertyBindings::SetCurrentValueAt

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkStructPropertyBindings.cpp, строка 166 · function

```
void FLiveLinkStructPropertyBindings::SetCurrentValueAt(int32 InIndex,const UScriptStruct & InStruct,void * InSourceAddress,TCallTraits<bool>::ParamType InValue)
```

Границы Ctags · строки 166–194

```
168 Объявляет — FPropertyWrapper FoundProperty = FindOrAdd(InStruct);
169 Если (FProperty* Property = FoundProperty.GetProperty())
171   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
173     Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(ArrayProperty->Inner))
175       Объявляет — const void* BaseAddr = FoundProperty.GetPropertyAddress<void>(InSourceAddress, 0);
176       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, BaseAddr);
177       Вызывает ArrayHelper.ExpandForIndex(InIndex)
178       Объявляет — void* ValuePtr = ArrayHelper.GetRawPtr(InIndex);
179       Если (ValuePtr)
181         Вызывает BoolProperty->SetPropertyValue(ValuePtr, InValue)
185   Иначе
187     Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
189       Объявляет — uint8* ValuePtr = FoundProperty.GetPropertyAddress<uint8>(InSourceAddress, InIndex);
190       Вызывает BoolProperty->SetPropertyValue(ValuePtr, InValue)
```

<a id="sym-75509"></a>

## FLiveLinkStructPropertyBindings::FindPropertyRecursive

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkStructPropertyBindings.cpp, строка 196 · function

```
FLiveLinkStructPropertyBindings::FPropertyWrapper FLiveLinkStructPropertyBindings::FindPropertyRecursive(const UScriptStruct * InStruct,TArray<FString> & InPropertyNames,uint32 Index,void * ContainerAddress,int32 PreviousDelta)
```

AST · строки 196–218

```
198 Объявляет — FPropertyWrapper FoundProperty;
199 Записывает в FoundProperty.Property значение FindFProperty<FProperty>(InStruct, *InPropertyNames[Index])
200 Записывает в FoundProperty.DeltaAddress значение PreviousDelta
202 Если (FStructProperty* StructProp = CastField<FStructProperty>(FoundProperty.Property.Get()))
204   Если (InPropertyNames.IsValidIndex(Index + 1))
207     Объявляет — void* StructContainer = StructProp->ContainerPtrToValuePtr<void>(ContainerAddress);
208     Объявляет — const int32 NewDelta = ((int64)StructContainer - (int64)ContainerAddress) + PreviousDelta;
209     Возвращает FindPropertyRecursive(StructProp->Struct, InPropertyNames, Index + 1, StructContainer, NewDelta)
211   Иначе
213     Вызывает check(StructProp->GetName() == InPropertyNames[Index])
217 Возвращает FoundProperty
```

<a id="sym-75510"></a>

## FLiveLinkStructPropertyBindings::FindProperty

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkStructPropertyBindings.cpp, строка 220 · function

```
FLiveLinkStructPropertyBindings::FPropertyWrapper FLiveLinkStructPropertyBindings::FindProperty(const UScriptStruct & InStruct,const FString & InPropertyPath)
```

AST · строки 220–234

```
223 Объявляет — TArray<FString> PropertyNames;
224 Вызывает InPropertyPath.ParseIntoArray(PropertyNames, TEXT("."), true)
226 Если (PropertyNames.Num() > 0)
228   Возвращает FindPropertyRecursive(&InStruct, PropertyNames, 0, (void*)&InStruct, 0)
230 Иначе
232   Возвращает FPropertyWrapper()
```

<a id="sym-75511"></a>

## UMovieSceneLiveLinkSubSection::UMovieSceneLiveLinkSubSection

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSection.cpp, строка 12 · function

```
UMovieSceneLiveLinkSubSection::UMovieSceneLiveLinkSubSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-75512"></a>

## UMovieSceneLiveLinkSubSection::Initialize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSection.cpp, строка 18 · function

```
void UMovieSceneLiveLinkSubSection::Initialize(TSubclassOf<ULiveLinkRole> InSubjectRole,const TSharedPtr<FLiveLinkStaticDataStruct> & InStaticData)
```

AST · строки 18–22

```
20 Записывает в SubjectRole значение InSubjectRole
21 Вызывает SetStaticData(InStaticData)
```

<a id="sym-75513"></a>

## UMovieSceneLiveLinkSubSection::GetChannelCount

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSection.cpp, строка 24 · function

```
int32 UMovieSceneLiveLinkSubSection::GetChannelCount() const
```

AST · строки 24–33

```
26 Объявляет — int32 ChannelCount = 0;
27 Перебор — for (const FLiveLinkPropertyData& Data : SubSectionData.Properties)
29   Обновляет ChannelCount операцией += с Data.GetChannelCount()
32 Возвращает ChannelCount
```

<a id="sym-75514"></a>

## UMovieSceneLiveLinkSubSection::GetLiveLinkSubSectionForRole

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSection.cpp, строка 35 · function

```
TArray<TSubclassOf<UMovieSceneLiveLinkSubSection>> UMovieSceneLiveLinkSubSection::GetLiveLinkSubSectionForRole(const TSubclassOf<ULiveLinkRole> & InRoleToSupport)
```

AST · строки 35–46

```
37 Объявляет — TArray<TSubclassOf<UMovieSceneLiveLinkSubSection>> Results;
38 Цикл — for (TObjectIterator<UClass> Itt; Itt; ++Itt)
40   Если (Itt->IsChildOf(UMovieSceneLiveLinkSubSection::StaticClass()) && !Itt->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated))
42     Вызывает Results.Add(*Itt)
45 Возвращает MoveTemp(Results)
```

<a id="sym-75515"></a>

## UMovieSceneLiveLinkSubSection::SetStaticData

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSection.cpp, строка 48 · function

```
void UMovieSceneLiveLinkSubSection::SetStaticData(const TSharedPtr<FLiveLinkStaticDataStruct> & InStaticData)
```

Выполняет присваивание StaticData из InStaticData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в StaticData значение InStaticData
```

<a id="sym-75516"></a>

## UMovieSceneLiveLinkSubSection::PostLoad

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSection.cpp, строка 53 · function

```
void UMovieSceneLiveLinkSubSection::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает Super::PostLoad()
```

<a id="sym-75517"></a>

## UMovieSceneLiveLinkSubSectionAnimation::UMovieSceneLiveLinkSubSectionAnimation

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSectionAnimation.cpp, строка 33 · function

```
UMovieSceneLiveLinkSubSectionAnimation::UMovieSceneLiveLinkSubSectionAnimation(const FObjectInitializer & ObjectInitializer)
```

AST · строки 33–36

```
34 Инициализирует — : Super(ObjectInitializer)
35 Пустое тело функции.
```

<a id="sym-75518"></a>

## UMovieSceneLiveLinkSubSectionAnimation::Initialize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSectionAnimation.cpp, строка 38 · function

```
void UMovieSceneLiveLinkSubSectionAnimation::Initialize(TSubclassOf<ULiveLinkRole> InSubjectRole,const TSharedPtr<FLiveLinkStaticDataStruct> & InStaticData)
```

AST · строки 38–43

```
40 Вызывает Super::Initialize(InSubjectRole, InStaticData)
42 Вызывает CreatePropertiesChannel()
```

<a id="sym-75519"></a>

## UMovieSceneLiveLinkSubSectionAnimation::CreateChannelProxy

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSectionAnimation.cpp, строка 45 · function

```
int32 UMovieSceneLiveLinkSubSectionAnimation::CreateChannelProxy(int32 InChannelIndex,TArray<bool> & OutChannelMask,FMovieSceneChannelProxyData & OutChannelData)
```

AST · строки 45–70

```
47 Объявляет — int32 StartIndex = InChannelIndex;
48 Записывает в InChannelIndex значение 0
50 Объявляет — FLiveLinkSkeletonStaticData* SkeletonData = StaticData->Cast<FLiveLinkSkeletonStaticData>();
51 Вызывает check(SkeletonData)
53 Цикл — for (int32 i = 0; i < SkeletonData->BoneNames.Num(); ++i)
55   Объявляет — const FName BoneName = SkeletonData->BoneNames[i];
56   Перебор — for (FString String : MovieSceneLiveLinkSubSectionAnimationUtil::StringArray)
58     Объявляет — const FText DisplayName = FText::Format(LOCTEXT("LinkLinkFormat", "{0} : {1}"), FText::FromName(BoneName), FText::FromString(String));
59     Ветка препроцессора — #if WITH_EDITOR
60       Вызывает MovieSceneLiveLinkSectionUtils::CreateChannelEditor(DisplayName, SubSectionData.Properties[0].FloatChannel[InChannelIndex], StartIndex + InChannelIndex, TMovieSceneExternalValue<float>(), OutChannelMask, OutChannelData)
61       Ветка препроцессора — #else
62         Вызывает OutChannelData.Add(SubSectionData.Properties[0].FloatChannel[InChannelIndex])
65     Операция — ++InChannelIndex
69 Возвращает InChannelIndex
```

<a id="sym-75520"></a>

## UMovieSceneLiveLinkSubSectionAnimation::CreatePropertiesChannel

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSectionAnimation.cpp, строка 72 · function

```
void UMovieSceneLiveLinkSubSectionAnimation::CreatePropertiesChannel()
```

AST · строки 72–89

```
74 Объявляет — FLiveLinkSkeletonStaticData* SkeletonData = StaticData->Cast<FLiveLinkSkeletonStaticData>();
75 Вызывает check(SkeletonData)
77 Объявляет — const FName TransformsPropertyName = GET_MEMBER_NAME_CHECKED(FLiveLinkAnimationFrameData, Transforms);
78 Объявляет — const int32 TransformCount = SkeletonData->BoneNames.Num();
79 Если (TransformCount <= 0)
81   Завершает вызов без значения
84 Вызывает SubSectionData.Properties.SetNum(1)
85 Записывает в SubSectionData.Properties[0].PropertyName значение TransformsPropertyName
87 Записывает в TransformHandler значение MakeShared<FMovieSceneLiveLinkTransformHandler>(FLiveLinkStructPropertyBindings(TransformsPropertyName, TransformsPropertyName.ToString()), &SubSectionData.Properties[0])
88 Вызывает TransformHandler->CreateChannels(*FLiveLinkAnimationFrameData::StaticStruct(), TransformCount)
```

<a id="sym-75521"></a>

## UMovieSceneLiveLinkSubSectionAnimation::RecordFrame

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSectionAnimation.cpp, строка 91 · function

```
void UMovieSceneLiveLinkSubSectionAnimation::RecordFrame(FFrameNumber InFrameNumber,const FLiveLinkFrameDataStruct & InFrameData)
```

AST · строки 91–100

```
93 Объявляет — const FLiveLinkAnimationFrameData* AnimationFrameData = InFrameData.Cast<FLiveLinkAnimationFrameData>();
94 Вызывает check(AnimationFrameData)
96 Если (TransformHandler.IsValid())
98   Вызывает TransformHandler->RecordFrame(InFrameNumber, *FLiveLinkAnimationFrameData::StaticStruct(), InFrameData.GetBaseData())
```

<a id="sym-75522"></a>

## UMovieSceneLiveLinkSubSectionAnimation::FinalizeSection

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSectionAnimation.cpp, строка 102 · function

```
void UMovieSceneLiveLinkSubSectionAnimation::FinalizeSection(bool bInReduceKeys,const FKeyDataOptimizationParams & InOptimizationParams)
```

AST · строки 102–108

```
104 Если (TransformHandler.IsValid())
106   Вызывает TransformHandler->Finalize(bInReduceKeys, InOptimizationParams)
```

<a id="sym-75523"></a>

## UMovieSceneLiveLinkSubSectionAnimation::IsRoleSupported

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSectionAnimation.cpp, строка 110 · function

```
bool UMovieSceneLiveLinkSubSectionAnimation::IsRoleSupported(const TSubclassOf<ULiveLinkRole> & RoleToSupport) const
```

AST · строки 110–113

```
112 Возвращает RoleToSupport->IsChildOf(ULiveLinkAnimationRole::StaticClass())
```

<a id="sym-75524"></a>

## UMovieSceneLiveLinkSubSectionBasicRole::UMovieSceneLiveLinkSubSectionBasicRole

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSectionBasicRole.cpp, строка 15 · function

```
UMovieSceneLiveLinkSubSectionBasicRole::UMovieSceneLiveLinkSubSectionBasicRole(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-75525"></a>

## UMovieSceneLiveLinkSubSectionBasicRole::Initialize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSectionBasicRole.cpp, строка 20 · function

```
void UMovieSceneLiveLinkSubSectionBasicRole::Initialize(TSubclassOf<ULiveLinkRole> InSubjectRole,const TSharedPtr<FLiveLinkStaticDataStruct> & InStaticData)
```

AST · строки 20–25

```
22 Вызывает Super::Initialize(InSubjectRole, InStaticData)
24 Вызывает CreatePropertiesChannel()
```

<a id="sym-75526"></a>

## UMovieSceneLiveLinkSubSectionBasicRole::CreateChannelProxy

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSectionBasicRole.cpp, строка 27 · function

```
int32 UMovieSceneLiveLinkSubSectionBasicRole::CreateChannelProxy(int32 InChannelIndex,TArray<bool> & OutChannelMask,FMovieSceneChannelProxyData & OutChannelData)
```

AST · строки 27–48

```
29 Объявляет — int32 StartIndex = InChannelIndex;
30 Записывает в InChannelIndex значение 0
32 Объявляет — FLiveLinkBaseStaticData* BasicData = StaticData->Cast<FLiveLinkBaseStaticData>();
33 Вызывает check(BasicData)
34 Цикл — for (int32 i = 0; i < BasicData->PropertyNames.Num(); ++i)
36   Объявляет — const FName PropertyName = BasicData->PropertyNames[i];
37   Объявляет — const FText DisplayName = FText::Format(LOCTEXT("LinkLinkFormat", "{0}"), FText::FromName(PropertyName));
38   Ветка препроцессора — #if WITH_EDITOR
39     Вызывает MovieSceneLiveLinkSectionUtils::CreateChannelEditor(DisplayName, SubSectionData.Properties[0].FloatChannel[InChannelIndex], StartIndex + InChannelIndex, TMovieSceneExternalValue<float>(), OutChannelMask, OutChannelData)
40     Ветка препроцессора — #else
41       Вызывает OutChannelData.Add(SubSectionData.Properties[0].FloatChannel[InChannelIndex])
44   Операция — ++InChannelIndex
47 Возвращает InChannelIndex
```

<a id="sym-75527"></a>

## UMovieSceneLiveLinkSubSectionBasicRole::CreatePropertiesChannel

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSectionBasicRole.cpp, строка 50 · function

```
void UMovieSceneLiveLinkSubSectionBasicRole::CreatePropertiesChannel()
```

AST · строки 50–66

```
52 Объявляет — FLiveLinkBaseStaticData* BasicData = StaticData->Cast<FLiveLinkBaseStaticData>();
53 Вызывает check(BasicData)
55 Объявляет — const int32 PropertyCount = BasicData->PropertyNames.Num();
56 Если (PropertyCount <= 0)
58   Завершает вызов без значения
61 Объявляет — const FName PropertyName = GET_MEMBER_NAME_CHECKED(FLiveLinkBaseFrameData, PropertyValues);
62 Вызывает SubSectionData.Properties.SetNum(1)
63 Записывает в SubSectionData.Properties[0].PropertyName значение PropertyName
64 Записывает в PropertyHandler значение LiveLinkPropertiesUtils::CreatePropertyHandler(*FLiveLinkBaseFrameData::StaticStruct(), &SubSectionData.Properties[0])
65 Вызывает PropertyHandler->CreateChannels(*FLiveLinkBaseFrameData::StaticStruct(), PropertyCount)
```

<a id="sym-75528"></a>

## UMovieSceneLiveLinkSubSectionBasicRole::RecordFrame

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSectionBasicRole.cpp, строка 68 · function

```
void UMovieSceneLiveLinkSubSectionBasicRole::RecordFrame(FFrameNumber InFrameNumber,const FLiveLinkFrameDataStruct & InFrameData)
```

AST · строки 68–77

```
70 Объявляет — const FLiveLinkBaseFrameData* BaseFrameData = InFrameData.GetBaseData();
71 Вызывает check(BaseFrameData)
73 Если (PropertyHandler.IsValid())
75   Вызывает PropertyHandler->RecordFrame(InFrameNumber, *FLiveLinkBaseFrameData::StaticStruct(), InFrameData.GetBaseData())
```

<a id="sym-75529"></a>

## UMovieSceneLiveLinkSubSectionBasicRole::FinalizeSection

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSectionBasicRole.cpp, строка 79 · function

```
void UMovieSceneLiveLinkSubSectionBasicRole::FinalizeSection(bool bInReduceKeys,const FKeyDataOptimizationParams & InOptimizationParams)
```

AST · строки 79–85

```
81 Если (StaticData->GetBaseData()->PropertyNames.Num() > 0)
83   Вызывает PropertyHandler->Finalize(bInReduceKeys, InOptimizationParams)
```

<a id="sym-75530"></a>

## UMovieSceneLiveLinkSubSectionBasicRole::IsRoleSupported

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSectionBasicRole.cpp, строка 87 · function

```
bool UMovieSceneLiveLinkSubSectionBasicRole::IsRoleSupported(const TSubclassOf<ULiveLinkRole> & RoleToSupport) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–90

```
89 Возвращает true
```

<a id="sym-75531"></a>

## UMovieSceneLiveLinkSubSectionProperties::UMovieSceneLiveLinkSubSectionProperties

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSectionProperties.cpp, строка 57 · function

```
UMovieSceneLiveLinkSubSectionProperties::UMovieSceneLiveLinkSubSectionProperties(const FObjectInitializer & ObjectInitializer)
```

AST · строки 57–60

```
58 Инициализирует — : Super(ObjectInitializer)
59 Пустое тело функции.
```

<a id="sym-75532"></a>

## UMovieSceneLiveLinkSubSectionProperties::Initialize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSectionProperties.cpp, строка 62 · function

```
void UMovieSceneLiveLinkSubSectionProperties::Initialize(TSubclassOf<ULiveLinkRole> InSubjectRole,const TSharedPtr<FLiveLinkStaticDataStruct> & InStaticData)
```

AST · строки 62–68

```
64 Вызывает Super::Initialize(InSubjectRole, InStaticData)
66 Объявляет — UScriptStruct* ScriptStruct = SubjectRole.GetDefaultObject()->GetFrameDataStruct();
67 Вызывает CreatePropertiesChannel(ScriptStruct)
```

<a id="sym-75533"></a>

## UMovieSceneLiveLinkSubSectionProperties::CreateChannelProxy

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSectionProperties.cpp, строка 70 · function

```
int32 UMovieSceneLiveLinkSubSectionProperties::CreateChannelProxy(int32 InChannelIndex,TArray<bool> & OutChannelMask,FMovieSceneChannelProxyData & OutChannelData)
```

AST · строки 70–99

```
72 Объявляет — int32 StartIndex = InChannelIndex;
73 Записывает в InChannelIndex значение 0
75 Перебор — for (FLiveLinkPropertyData& Data : SubSectionData.Properties)
77   Объявляет — UScriptStruct* ScriptStruct = SubjectRole.GetDefaultObject()->GetFrameDataStruct();
79   Объявляет — FLiveLinkStructPropertyBindings PropertyBinding(Data.PropertyName, Data.PropertyName.ToString());
80   Если (FProperty* PropertyPtr = PropertyBinding.GetProperty(*ScriptStruct))
82     Если (PropertyPtr->ArrayDim > 1)
84       Цикл — for (int32 CArrayIndex = 0; CArrayIndex < PropertyPtr->ArrayDim; ++CArrayIndex)
86         Объявляет — const FText PropertyName = FText::Format(LOCTEXT("LiveLinkRecordedPropertyName", "{0}[{1}]"), FText::FromName(Data.PropertyName), CArrayIndex);
87         Обновляет InChannelIndex операцией += с CreateChannelProxyInternal(PropertyPtr, Data, CArrayIndex, StartIndex + InChannelIndex, OutChannelMask, OutChannelData, PropertyName)
90     Иначе
92       Объявляет — const FText PropertyName = FText::FromName(Data.PropertyName);
93       Обновляет InChannelIndex операцией += с CreateChannelProxyInternal(PropertyPtr, Data, 0, StartIndex + InChannelIndex, OutChannelMask, OutChannelData, PropertyName)
98 Возвращает InChannelIndex
```

<a id="sym-75534"></a>

## UMovieSceneLiveLinkSubSectionProperties::CreatePropertyList

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSectionProperties.cpp, строка 101 · function

```
void UMovieSceneLiveLinkSubSectionProperties::CreatePropertyList(UScriptStruct * InScriptStruct,bool bCheckInterpFlag,const FString & InOwner)
```

AST · строки 101–139

```
103 Цикл — for (TFieldIterator<FProperty> It(InScriptStruct, EFieldIteratorFlags::IncludeSuper, EFieldIteratorFlags::ExcludeDeprecated, EFieldIteratorFlags::ExcludeInterfaces); It; ++It)
105   Если (bCheckInterpFlag)
107     Объявляет — const bool bIsInterpField = It->HasAllPropertyFlags(CPF_Interp);
108     Если (!bIsInterpField)
110       Переходит к следующей итерации — continue;
114   Если (*It)
116     Объявляет — FString FullPath = InOwner;
117     Если (!FullPath.IsEmpty())
119       Обновляет FullPath операцией += с "."
122     Обновляет FullPath операцией += с *It->GetFName().ToString()
124     Если (!IsPropertyTypeSupported(*It))
127       Если (const FStructProperty* StructProperty = CastField<FStructProperty>(*It))
129         Объявляет — const bool bDeeperCheckInterpFlag = false;
130         Вызывает CreatePropertyList(StructProperty->Struct, bDeeperCheckInterpFlag, FullPath)
132       Переходит к следующей итерации — continue;
135     Объявляет — FLiveLinkPropertyData& NewProperty = SubSectionData.Properties.AddDefaulted_GetRef();
136     Записывает в NewProperty.PropertyName значение *FullPath
```

<a id="sym-75535"></a>

## UMovieSceneLiveLinkSubSectionProperties::CreatePropertiesChannel

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSectionProperties.cpp, строка 141 · function

```
void UMovieSceneLiveLinkSubSectionProperties::CreatePropertiesChannel(UScriptStruct * InScriptStruct)
```

AST · строки 141–162

```
143 Объявляет — const FString EmptyOwner;
144 Объявляет — const bool bCheckForInterpFlag = true;
145 Вызывает CreatePropertyList(InScriptStruct, bCheckForInterpFlag, EmptyOwner)
148 Объявляет — const UScriptStruct* Container = SubjectRole.GetDefaultObject()->GetFrameDataStruct();
149 Перебор — for (FLiveLinkPropertyData& Data : SubSectionData.Properties)
152   Объявляет — FLiveLinkStructPropertyBindings PropertyBinding(Data.PropertyName, Data.PropertyName.ToString());
153   Объявляет — FProperty* PropertyPtr = PropertyBinding.GetProperty(*Container);
156   Вызывает check(PropertyPtr)
158   Объявляет — TSharedPtr<IMovieSceneLiveLinkPropertyHandler> PropertyHandler = LiveLinkPropertiesUtils::CreatePropertyHandler(*Container, &Data);
159   Вызывает PropertyHandler->CreateChannels(*Container, PropertyPtr->ArrayDim)
160   Вызывает PropertyHandlers.Add(PropertyHandler)
```

<a id="sym-75536"></a>

## UMovieSceneLiveLinkSubSectionProperties::RecordFrame

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSectionProperties.cpp, строка 164 · function

```
void UMovieSceneLiveLinkSubSectionProperties::RecordFrame(FFrameNumber InFrameNumber,const FLiveLinkFrameDataStruct & InFrameData)
```

AST · строки 164–170

```
166 Перебор — for (TSharedPtr<IMovieSceneLiveLinkPropertyHandler>& PropertyHandler : PropertyHandlers)
168   Вызывает PropertyHandler->RecordFrame(InFrameNumber, *SubjectRole.GetDefaultObject()->GetFrameDataStruct(), InFrameData.GetBaseData())
```

<a id="sym-75537"></a>

## UMovieSceneLiveLinkSubSectionProperties::FinalizeSection

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSectionProperties.cpp, строка 172 · function

```
void UMovieSceneLiveLinkSubSectionProperties::FinalizeSection(bool bInReduceKeys,const FKeyDataOptimizationParams & InOptimizationParams)
```

AST · строки 172–178

```
174 Перебор — for (TSharedPtr<IMovieSceneLiveLinkPropertyHandler>& PropertyHandler : PropertyHandlers)
176   Вызывает PropertyHandler->Finalize(bInReduceKeys, InOptimizationParams)
```

<a id="sym-75538"></a>

## UMovieSceneLiveLinkSubSectionProperties::IsPropertyTypeSupported

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSectionProperties.cpp, строка 180 · function

```
bool UMovieSceneLiveLinkSubSectionProperties::IsPropertyTypeSupported(const FProperty * InProperty) const
```

AST · строки 180–209

```
182 Если (InProperty == nullptr)
184   Возвращает false
189 Если (CastField<FFloatProperty>(InProperty) || CastField<FIntProperty>(InProperty) || CastField<FStrProperty>(InProperty) || CastField<FByteProperty>(InProperty) || CastField<FBoolProperty>(InProperty) || CastField<FEnumProperty>(InProperty))
196   Возвращает true
198 Иначе
198   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
200     Если (StructProperty->Struct->GetFName() == NAME_Transform || StructProperty->Struct->GetFName() == NAME_Vector || StructProperty->Struct->GetFName() == NAME_Color)
204       Возвращает true
208 Возвращает false
```

<a id="sym-75539"></a>

## UMovieSceneLiveLinkSubSectionProperties::CreateChannelProxyInternal

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSectionProperties.cpp, строка 211 · function

```
int32 UMovieSceneLiveLinkSubSectionProperties::CreateChannelProxyInternal(FProperty * InPropertyPtr,FLiveLinkPropertyData & OutPropertyData,int32 InPropertyIndex,int32 GlobalIndex,TArray<bool> & OutChannelMask,FMovieSceneChannelProxyData & OutChannelData,const FText & InPropertyName)
```

AST · строки 211–331

```
213 Объявляет — int32 CreatedChannelCount = 0;
215 Вызывает check(InPropertyPtr)
217 Если (CastField<FFloatProperty>(InPropertyPtr))
219   Ветка препроцессора — #if WITH_EDITOR
220     Вызывает MovieSceneLiveLinkSectionUtils::CreateChannelEditor(InPropertyName, OutPropertyData.FloatChannel[InPropertyIndex], GlobalIndex, TMovieSceneExternalValue<float>(), OutChannelMask, OutChannelData)
221     Ветка препроцессора — #else
222       Вызывает OutChannelData.Add(OutPropertyData.FloatChannel[InPropertyIndex])
224   Записывает в CreatedChannelCount значение 1
226 Иначе
226   Если (CastField<FIntProperty>(InPropertyPtr))
228     Ветка препроцессора — #if WITH_EDITOR
229       Вызывает MovieSceneLiveLinkSectionUtils::CreateChannelEditor(InPropertyName, OutPropertyData.IntegerChannel[InPropertyIndex], GlobalIndex, TMovieSceneExternalValue<int32>(), OutChannelMask, OutChannelData)
230       Ветка препроцессора — #else
231         Вызывает OutChannelData.Add(OutPropertyData.IntegerChannel[InPropertyIndex])
233     Записывает в CreatedChannelCount значение 1
235   Иначе
235     Если (CastField<FBoolProperty>(InPropertyPtr))
237       Ветка препроцессора — #if WITH_EDITOR
238         Вызывает MovieSceneLiveLinkSectionUtils::CreateChannelEditor(InPropertyName, OutPropertyData.BoolChannel[InPropertyIndex], GlobalIndex, TMovieSceneExternalValue<bool>(), OutChannelMask, OutChannelData)
239         Ветка препроцессора — #else
240           Вызывает OutChannelData.Add(OutPropertyData.BoolChannel[InPropertyIndex])
242       Записывает в CreatedChannelCount значение 1
244     Иначе
244       Если (CastField<FStrProperty>(InPropertyPtr))
246         Ветка препроцессора — #if WITH_EDITOR
247           Вызывает MovieSceneLiveLinkSectionUtils::CreateChannelEditor(InPropertyName, OutPropertyData.StringChannel[InPropertyIndex], GlobalIndex, TMovieSceneExternalValue<FString>(), OutChannelMask, OutChannelData)
248           Ветка препроцессора — #else
249             Вызывает OutChannelData.Add(OutPropertyData.StringChannel[InPropertyIndex])
251         Записывает в CreatedChannelCount значение 1
253       Иначе
253         Если (CastField<FByteProperty>(InPropertyPtr))
255           Ветка препроцессора — #if WITH_EDITOR
256             Вызывает MovieSceneLiveLinkSectionUtils::CreateChannelEditor(InPropertyName, OutPropertyData.ByteChannel[InPropertyIndex], GlobalIndex, TMovieSceneExternalValue<uint8>(), OutChannelMask, OutChannelData)
257             Ветка препроцессора — #else
258               Вызывает OutChannelData.Add(OutPropertyData.ByteChannel[InPropertyIndex])
260           Записывает в CreatedChannelCount значение 1
262         Иначе
262           Если (CastField<FEnumProperty>(InPropertyPtr))
264             Ветка препроцессора — #if WITH_EDITOR
265               Вызывает MovieSceneLiveLinkSectionUtils::CreateChannelEditor(InPropertyName, OutPropertyData.ByteChannel[InPropertyIndex], GlobalIndex, TMovieSceneExternalValue<uint8>(), OutChannelMask, OutChannelData)
266               Ветка препроцессора — #else
267                 Вызывает OutChannelData.Add(OutPropertyData.ByteChannel[InPropertyIndex])
269             Записывает в CreatedChannelCount значение 1
271           Иначе
271             Если (FStructProperty* StructProperty = CastField<FStructProperty>(InPropertyPtr))
273               Если (StructProperty->Struct->GetFName() == NAME_Transform)
275                 Объявляет — const int32 PerPropertyChannelCount = MovieSceneLiveLinkPropertiesUtil::TransformStrings.Num();
276                 Объявляет — const int32 ChannelOffset = PerPropertyChannelCount * InPropertyIndex;
277                 Цикл — for (int32 i = 0; i < PerPropertyChannelCount; ++i)
279                   Объявляет — const FText DisplayName = FText::Format(LOCTEXT("LinkLinkFormat", "{0} : {1}"), InPropertyName, FText::FromString(MovieSceneLiveLinkPropertiesUtil::TransformStrings[i]));
280                   Ветка препроцессора — #if WITH_EDITOR
281                     Вызывает MovieSceneLiveLinkSectionUtils::CreateChannelEditor(DisplayName, OutPropertyData.FloatChannel[i + ChannelOffset], GlobalIndex + CreatedChannelCount, TMovieSceneExternalValue<float>(), OutChannelMask, OutChannelData)
282                     Ветка препроцессора — #else
283                       Вызывает OutChannelData.Add(OutPropertyData.FloatChannel[i + ChannelOffset])
285                   Операция — ++CreatedChannelCount
288               Иначе
288                 Если (StructProperty->Struct->GetFName() == NAME_Vector)
290                   Объявляет — const int32 PerPropertyChannelCount = MovieSceneLiveLinkPropertiesUtil::VectorStrings.Num();
291                   Объявляет — const int32 ChannelOffset = PerPropertyChannelCount * InPropertyIndex;
292                   Цикл — for (int32 i = 0; i < PerPropertyChannelCount; ++i)
294                     Объявляет — const FText DisplayName = FText::Format(LOCTEXT("LinkLinkFormat", "{0} : {1}"), InPropertyName, FText::FromString(MovieSceneLiveLinkPropertiesUtil::VectorStrings[i]));
295                     Ветка препроцессора — #if WITH_EDITOR
296                       Вызывает MovieSceneLiveLinkSectionUtils::CreateChannelEditor(DisplayName, OutPropertyData.FloatChannel[i + ChannelOffset], GlobalIndex + CreatedChannelCount, TMovieSceneExternalValue<float>(), OutChannelMask, OutChannelData)
297                       Ветка препроцессора — #else
298                         Вызывает OutChannelData.Add(OutPropertyData.FloatChannel[i + ChannelOffset])
300                     Операция — ++CreatedChannelCount
303                 Иначе
303                   Если (StructProperty->Struct->GetFName() == NAME_Color)
305                     Объявляет — const int32 PerPropertyChannelCount = MovieSceneLiveLinkPropertiesUtil::ColorStrings.Num();
306                     Объявляет — const int32 ChannelOffset = PerPropertyChannelCount * InPropertyIndex;
307                     Цикл — for (int32 i = 0; i < PerPropertyChannelCount; ++i)
309                       Объявляет — const FText DisplayName = FText::Format(LOCTEXT("LinkLinkFormat", "{0} : {1}"), InPropertyName, FText::FromString(MovieSceneLiveLinkPropertiesUtil::ColorStrings[i]));
310                       Ветка препроцессора — #if WITH_EDITOR
311                         Вызывает MovieSceneLiveLinkSectionUtils::CreateChannelEditor(DisplayName, OutPropertyData.ByteChannel[i + ChannelOffset], GlobalIndex + CreatedChannelCount, TMovieSceneExternalValue<uint8>(), OutChannelMask, OutChannelData)
312                         Ветка препроцессора — #else
313                           Вызывает OutChannelData.Add(OutPropertyData.ByteChannel[i + ChannelOffset])
315                       Операция — ++CreatedChannelCount
318                   Иначе
321                     Вызывает UE_LOGF(LogLiveLinkMovieScene, Warning, "Trying to create a proxy channel for subject role '%ls' for an unsupported structure type '%ls'", *SubjectRole.GetDefaultObject()->GetDisplayName().ToString(), *StructProperty->Struct->GetFName().ToString())
324             Иначе
327               Вызывает UE_LOGF(LogLiveLinkMovieScene, Warning, "Trying to create a proxy channel for subject role '%ls' for an unsupported property type '%ls'", *SubjectRole.GetDefaultObject()->GetDisplayName().ToString(), *InPropertyPtr->GetFName().ToString())
330 Возвращает CreatedChannelCount
```

<a id="sym-75540"></a>

## UMovieSceneLiveLinkSubSectionProperties::IsRoleSupported

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkSubSectionProperties.cpp, строка 333 · function

```
bool UMovieSceneLiveLinkSubSectionProperties::IsRoleSupported(const TSubclassOf<ULiveLinkRole> & RoleToSupport) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 333–336

```
335 Возвращает true
```

<a id="sym-75541"></a>

## UMovieSceneLiveLinkTrack::UMovieSceneLiveLinkTrack

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkTrack.cpp, строка 12 · function

```
UMovieSceneLiveLinkTrack::UMovieSceneLiveLinkTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–19

```
13 Инициализирует — : Super(ObjectInitializer)
15 Ветка препроцессора — #if WITH_EDITORONLY_DATA
16   Записывает в TrackTint значение FColor(48, 227, 255, 65)
18 Записывает в SupportedBlendTypes значение FMovieSceneBlendTypeField::All()
```

<a id="sym-75542"></a>

## UMovieSceneLiveLinkTrack::SupportsType

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkTrack.cpp, строка 21 · function

```
bool UMovieSceneLiveLinkTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 21–24

```
23 Возвращает SectionClass == UMovieSceneLiveLinkSection::StaticClass()
```

<a id="sym-75543"></a>

## UMovieSceneLiveLinkTrack::CreateNewSection

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkTrack.cpp, строка 26 · function

```
UMovieSceneSection * UMovieSceneLiveLinkTrack::CreateNewSection()
```

AST · строки 26–29

```
28 Возвращает NewObject<UMovieSceneSection>(this, UMovieSceneLiveLinkSection::StaticClass(), NAME_None, RF_Transactional)
```

<a id="sym-75544"></a>

## UMovieSceneLiveLinkTrack::CreateTemplateForSection

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkTrack.cpp, строка 31 · function

```
FMovieSceneEvalTemplatePtr UMovieSceneLiveLinkTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

AST · строки 31–34

```
33 Возвращает FMovieSceneLiveLinkSectionTemplate(*CastChecked<const UMovieSceneLiveLinkSection>(&InSection), *this)
```

<a id="sym-75545"></a>

## UMovieSceneLiveLinkTrack::PostCompile

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkTrack.cpp, строка 36 · function

```
void UMovieSceneLiveLinkTrack::PostCompile(FMovieSceneEvaluationTrack & Track,const FMovieSceneTrackCompilerArgs & Args) const
```

Передаёт управление Track.SetEvaluationMethod с аргументами EEvaluationMethod::Swept. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает Track.SetEvaluationMethod(EEvaluationMethod::Swept)
```

<a id="sym-75546"></a>

## UMovieSceneLiveLinkTrack::SetDisplayName

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkTrack.cpp, строка 43 · function

```
void UMovieSceneLiveLinkTrack::SetDisplayName(const FText & NewDisplayName)
```

AST · строки 43–57

```
45 Вызывает Super::SetDisplayName(NewDisplayName)
46 Объявляет — FString StringName = NewDisplayName.ToString();
47 Объявляет — FName Name(*StringName);
48 Вызывает SetPropertyNameAndPath(Name, StringName)
49 Перебор — for (UMovieSceneSection* Section : Sections)
51   Объявляет — UMovieSceneLiveLinkSection* LiveLinkSection = Cast<UMovieSceneLiveLinkSection>(Section);
52   Если (LiveLinkSection)
54     Вызывает LiveLinkSection->SetSubjectName(Name)
```

<a id="sym-75547"></a>

## LiveLinkTransformHandlerUtils::FillTransformInterpolated

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkTransformHandler.cpp, строка 12 · function

```
void LiveLinkTransformHandlerUtils::FillTransformInterpolated(const FFrameTime & InFrameTime,int32 & InOutStartIndex,const TArray<FMovieSceneFloatChannel> & InSourceChannels,FTransform & OutTransform)
```

AST · строки 12–35

```
14 Объявляет — FVector3f TempVector;
16 Цикл — for (int32 i = 0; i < 3; ++i)
18   Вызывает InSourceChannels[InOutStartIndex++].Evaluate(InFrameTime, TempVector[i])
20 Вызывает OutTransform.SetLocation((FVector)TempVector)
22 Цикл — for (int32 i = 0; i < 3; ++i)
24   Вызывает InSourceChannels[InOutStartIndex++].Evaluate(InFrameTime, TempVector[i])
26 Объявляет — FRotator Rotator(TempVector.Y, TempVector.Z, TempVector.X);
27 Объявляет — FQuat Quat = Rotator.Quaternion();
28 Вызывает OutTransform.SetRotation(Quat)
30 Цикл — for (int32 i = 0; i < 3; ++i)
32   Вызывает InSourceChannels[InOutStartIndex++].Evaluate(InFrameTime, TempVector[i])
34 Вызывает OutTransform.SetScale3D((FVector)TempVector)
```

<a id="sym-75548"></a>

## LiveLinkTransformHandlerUtils::FillTransform

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkTransformHandler.cpp, строка 37 · function

```
void LiveLinkTransformHandlerUtils::FillTransform(int32 InKeyIndex,int32 & InOutStartIndex,const TArray<FMovieSceneFloatChannel> & InSourceChannels,FTransform & OutTransform)
```

AST · строки 37–63

```
39 Объявляет — FVector TempVector;
41 Цикл — for (int32 i = 0; i < 3; ++i)
43   Записывает в TempVector[i] значение InSourceChannels[InOutStartIndex].GetValues()[InKeyIndex].Value
44   Операция — ++InOutStartIndex
46 Вызывает OutTransform.SetLocation(TempVector)
48 Цикл — for (int32 i = 0; i < 3; ++i)
50   Записывает в TempVector[i] значение InSourceChannels[InOutStartIndex].GetValues()[InKeyIndex].Value
51   Операция — ++InOutStartIndex
53 Объявляет — FRotator Rotator(TempVector.Y, TempVector.Z, TempVector.X);
54 Объявляет — FQuat Quat = Rotator.Quaternion();
55 Вызывает OutTransform.SetRotation(Quat)
57 Цикл — for (int32 i = 0; i < 3; ++i)
59   Записывает в TempVector[i] значение InSourceChannels[InOutStartIndex].GetValues()[InKeyIndex].Value
60   Операция — ++InOutStartIndex
62 Вызывает OutTransform.SetScale3D(TempVector)
```

<a id="sym-75549"></a>

## FMovieSceneLiveLinkTransformHandler::InitializeFromExistingChannels

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkTransformHandler.cpp, строка 72 · function

```
void FMovieSceneLiveLinkTransformHandler::InitializeFromExistingChannels(const UScriptStruct & InStruct)
```

AST · строки 72–93

```
74 Вызывает check((PropertyStorage->FloatChannel.Num() % 9) == 0)
76 Записывает в ElementCount значение PropertyStorage->FloatChannel.Num() / 9
77 Вызывает check(ElementCount > 0)
79 Объявляет — FProperty* FoundProperty = PropertyBinding.GetProperty(InStruct);
80 Если (FoundProperty)
82   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(FoundProperty))
84     Объявляет — FStructProperty* ArrayStructProperty = CastFieldChecked<FStructProperty>(ArrayProperty->Inner);
85     Вызывает check(ArrayStructProperty->Struct->GetFName() == NAME_Transform)
87   Иначе
89     Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(FoundProperty);
90     Вызывает check(StructProperty->Struct->GetFName() == NAME_Transform)
```

<a id="sym-75550"></a>

## FMovieSceneLiveLinkTransformHandler::FillFrame

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkTransformHandler.cpp, строка 95 · function

```
void FMovieSceneLiveLinkTransformHandler::FillFrame(int32 InKeyIndex,const FLiveLinkWorldTime & InWorldTime,const TOptional<FQualifiedFrameTime> & InTimecodeTime,const UScriptStruct & InStruct,FLiveLinkBaseFrameData * OutFrame)
```

AST · строки 95–104

```
97 Объявляет — int32 ChannelIndex = 0;
98 Цикл — for (int32 i = 0; i < ElementCount; ++i)
100   Объявляет — FTransform BuiltTransform;
101   Вызывает LiveLinkTransformHandlerUtils::FillTransform(InKeyIndex, ChannelIndex, PropertyStorage->FloatChannel, BuiltTransform)
102   Вызывает PropertyBinding.SetCurrentValueAt<FTransform>(i, InStruct, OutFrame, BuiltTransform)
```

<a id="sym-75551"></a>

## FMovieSceneLiveLinkTransformHandler::FillFrameInterpolated

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkTransformHandler.cpp, строка 106 · function

```
void FMovieSceneLiveLinkTransformHandler::FillFrameInterpolated(const FFrameTime & InFrameTime,const FLiveLinkWorldTime & InWorldTime,const TOptional<FQualifiedFrameTime> & InTimecodeTime,const UScriptStruct & InStruct,FLiveLinkBaseFrameData * OutFrame)
```

AST · строки 106–115

```
108 Объявляет — int32 ChannelIndex = 0;
109 Цикл — for (int32 i = 0; i < ElementCount; ++i)
111   Объявляет — FTransform BuiltTransform;
112   Вызывает LiveLinkTransformHandlerUtils::FillTransformInterpolated(InFrameTime, ChannelIndex, PropertyStorage->FloatChannel, BuiltTransform)
113   Вызывает PropertyBinding.SetCurrentValueAt<FTransform>(i, InStruct, OutFrame, BuiltTransform)
```

<a id="sym-75552"></a>

## FMovieSceneLiveLinkTransformHandler::CreateChannels

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkTransformHandler.cpp, строка 117 · function

```
void FMovieSceneLiveLinkTransformHandler::CreateChannels(const UScriptStruct & InStruct,int32 InElementCount)
```

AST · строки 117–136

```
119 Объявляет — FProperty* Property = PropertyBinding.GetProperty(InStruct);
120 Вызывает check(InElementCount > 0)
122 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
124   Объявляет — FStructProperty* ArrayInnerProperty = CastFieldChecked<FStructProperty>(ArrayProperty->Inner);
125   Вызывает check(ArrayInnerProperty->Struct->GetFName() == NAME_Transform)
127 Иначе
129   Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(Property);
130   Вызывает check(StructProperty->Struct->GetFName() == NAME_Transform)
133 Записывает в ElementCount значение InElementCount
134 Вызывает PropertyStorage->FloatChannel.SetNum(ElementCount * 9)
135 Вызывает BufferedTransformsPerElement.SetNum(ElementCount)
```

<a id="sym-75553"></a>

## FMovieSceneLiveLinkTransformHandler::RecordFrame

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkTransformHandler.cpp, строка 138 · function

```
void FMovieSceneLiveLinkTransformHandler::RecordFrame(const FFrameNumber & InFrameNumber,const UScriptStruct & InStruct,const FLiveLinkBaseFrameData * InFrameData)
```

AST · строки 138–148

```
140 Если (InFrameData != nullptr)
142   Цикл — for (int32 i = 0; i < ElementCount; ++i)
144     Объявляет — FTransform NewValue = PropertyBinding.GetCurrentValueAt<FTransform>(i, InStruct, InFrameData);
145     Вызывает BufferedTransformsPerElement[i].Add(NewValue, InFrameNumber)
```

<a id="sym-75554"></a>

## FMovieSceneLiveLinkTransformHandler::Finalize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Private/MovieScene/MovieSceneLiveLinkTransformHandler.cpp, строка 150 · function

```
void FMovieSceneLiveLinkTransformHandler::Finalize(bool bInReduceKeys,const FKeyDataOptimizationParams & InOptimizationParams)
```

AST · строки 150–189

```
152 Объявляет — FScopedSlowTask SlowTask((float)ElementCount + 1.0f, NSLOCTEXT("TakeRecorderLiveLink", "ProcessingTransforms", "Processing Transforms"));
154 Объявляет — int32 FloatChannelIndex = 0;
155 Перебор — for (FLiveLinkTransformKeys& BufferedTransforms : BufferedTransformsPerElement)
157   Вызывает check(BufferedTransforms.Times.Num() == BufferedTransforms.LocationX.Num())
158   Вызывает check(BufferedTransforms.Times.Num() == BufferedTransforms.LocationY.Num())
159   Вызывает check(BufferedTransforms.Times.Num() == BufferedTransforms.LocationZ.Num())
160   Вызывает check(BufferedTransforms.Times.Num() == BufferedTransforms.RotationX.Num())
161   Вызывает check(BufferedTransforms.Times.Num() == BufferedTransforms.RotationY.Num())
162   Вызывает check(BufferedTransforms.Times.Num() == BufferedTransforms.RotationZ.Num())
163   Вызывает check(BufferedTransforms.Times.Num() == BufferedTransforms.ScaleX.Num())
164   Вызывает check(BufferedTransforms.Times.Num() == BufferedTransforms.ScaleY.Num())
165   Вызывает check(BufferedTransforms.Times.Num() == BufferedTransforms.ScaleZ.Num())
167   Вызывает SlowTask.EnterProgressFrame()
169   Вызывает BufferedTransforms.AppendToFloatChannelsAndReset(FloatChannelIndex, PropertyStorage->FloatChannel)
170   Обновляет FloatChannelIndex операцией += с 9
173 Вызывает SlowTask.EnterProgressFrame()
175 Если (bInReduceKeys)
177   Перебор — for (FMovieSceneFloatChannel& Channel : PropertyStorage->FloatChannel)
179     Вызывает Channel.Optimize(InOptimizationParams)
182 Иначе
184   Перебор — for (FMovieSceneFloatChannel& Channel : PropertyStorage->FloatChannel)
186     Вызывает Channel.AutoSetTangents()
```

<a id="sym-75555"></a>

## IMovieSceneLiveLinkPropertyHandler::~IMovieSceneLiveLinkPropertyHandler

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/IMovieSceneLiveLinkPropertyHandler.h, строка 31 · prototype

```
IMovieSceneLiveLinkPropertyHandler::~IMovieSceneLiveLinkPropertyHandler()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-75556"></a>

## IMovieSceneLiveLinkPropertyHandler::CreateChannels

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/IMovieSceneLiveLinkPropertyHandler.h, строка 34 · prototype

```
void IMovieSceneLiveLinkPropertyHandler::CreateChannels(const UScriptStruct & InStruct,int32 InElementCount)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-75557"></a>

## IMovieSceneLiveLinkPropertyHandler::RecordFrame

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/IMovieSceneLiveLinkPropertyHandler.h, строка 35 · prototype

```
void IMovieSceneLiveLinkPropertyHandler::RecordFrame(const FFrameNumber & InFrameNumber,const UScriptStruct & InStruct,const FLiveLinkBaseFrameData * InFrameData)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-75558"></a>

## IMovieSceneLiveLinkPropertyHandler::Finalize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/IMovieSceneLiveLinkPropertyHandler.h, строка 36 · prototype

```
void IMovieSceneLiveLinkPropertyHandler::Finalize(bool bInReduceKeys,const FKeyDataOptimizationParams & InOptimizationParams)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-75559"></a>

## IMovieSceneLiveLinkPropertyHandler::InitializeFromExistingChannels

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/IMovieSceneLiveLinkPropertyHandler.h, строка 39 · prototype

```
void IMovieSceneLiveLinkPropertyHandler::InitializeFromExistingChannels(const UScriptStruct & InStruct)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-75560"></a>

## IMovieSceneLiveLinkPropertyHandler::FillFrame

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/IMovieSceneLiveLinkPropertyHandler.h, строка 40 · prototype

```
void IMovieSceneLiveLinkPropertyHandler::FillFrame(int32 InKeyIndex,const FLiveLinkWorldTime & InWorldTime,const TOptional<FQualifiedFrameTime> & InTimecodeTime,const UScriptStruct & InStruct,FLiveLinkBaseFrameData * OutFrame)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-75561"></a>

## IMovieSceneLiveLinkPropertyHandler::FillFrameInterpolated

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/IMovieSceneLiveLinkPropertyHandler.h, строка 41 · prototype

```
void IMovieSceneLiveLinkPropertyHandler::FillFrameInterpolated(const FFrameTime & InFrameTime,const FLiveLinkWorldTime & InWorldTime,const TOptional<FQualifiedFrameTime> & InTimecodeTime,const UScriptStruct & InStruct,FLiveLinkBaseFrameData * OutFrame)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-75562"></a>

## FLiveLinkTransformKeys::GetNormalizedRotation

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkBufferData.h, строка 17 · function

```
FVector FLiveLinkTransformKeys::GetNormalizedRotation(float X,float Y,float Z)
```

AST · строки 17–22

```
19 Объявляет — const FQuat Quat(FRotator(Y, Z, X));
20 Объявляет — const FVector Rot = Quat.Euler();
21 Возвращает Rot
```

<a id="sym-75563"></a>

## FLiveLinkTransformKeys::FixEulerFlips

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkBufferData.h, строка 24 · function

```
void FLiveLinkTransformKeys::FixEulerFlips(int32 StartIndex,TArray<FMovieSceneFloatChannel> & FloatChannels)
```

AST · строки 24–59

```
26 Объявляет — TArrayView<const FMovieSceneFloatValue> XRotChannel = FloatChannels[StartIndex].GetValues();
27 Объявляет — TArrayView<const FMovieSceneFloatValue> YRotChannel = FloatChannels[StartIndex].GetValues();
28 Объявляет — TArrayView<const FMovieSceneFloatValue> ZRotChannel = FloatChannels[StartIndex].GetValues();
29 Если (XRotChannel.Num() > 0)
31   Объявляет — int32 LastOne = XRotChannel.Num() - 1;
32   Объявляет — FVector Rotation = GetNormalizedRotation(RotationX[0].Value, RotationY[0].Value, RotationZ[0].Value);
33   Записывает в RotationX[0].Value значение Rotation.X
34   Записывает в RotationY[0].Value значение Rotation.Y
35   Записывает в RotationZ[0].Value значение Rotation.Z
37   Вызывает FMath::WindRelativeAnglesDegrees(XRotChannel[LastOne].Value, RotationX[0].Value)
38   Вызывает FMath::WindRelativeAnglesDegrees(YRotChannel[LastOne].Value, RotationY[0].Value)
39   Вызывает FMath::WindRelativeAnglesDegrees(ZRotChannel[LastOne].Value, RotationZ[0].Value)
41 Иначе
43   Объявляет — FVector Rotation = GetNormalizedRotation(RotationX[0].Value, RotationY[0].Value, RotationZ[0].Value);
44   Записывает в RotationX[0].Value значение Rotation.X
45   Записывает в RotationY[0].Value значение Rotation.Y
46   Записывает в RotationZ[0].Value значение Rotation.Z
48 Объявляет — int32 TotalCount = Times.Num();
49 Цикл — for (int32 RotIndex = 0; RotIndex < TotalCount - 1; RotIndex++)
51   Объявляет — FVector Rotation = GetNormalizedRotation(RotationX[RotIndex + 1].Value, RotationY[RotIndex + 1].Value, RotationZ[RotIndex + 1].Value);
52   Записывает в RotationX[RotIndex + 1].Value значение Rotation.X
53   Записывает в RotationY[RotIndex + 1].Value значение Rotation.Y
54   Записывает в RotationZ[RotIndex + 1].Value значение Rotation.Z
55   Вызывает FMath::WindRelativeAnglesDegrees(RotationX[RotIndex].Value, RotationX[RotIndex + 1].Value)
56   Вызывает FMath::WindRelativeAnglesDegrees(RotationY[RotIndex].Value, RotationY[RotIndex + 1].Value)
57   Вызывает FMath::WindRelativeAnglesDegrees(RotationZ[RotIndex].Value, RotationZ[RotIndex + 1].Value)
```

<a id="sym-75564"></a>

## FLiveLinkTransformKeys::Add

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkBufferData.h, строка 61 · function

```
void FLiveLinkTransformKeys::Add(const FTransform & InTransform,FFrameNumber InKeyTime)
```

AST · строки 61–65

```
63 Вызывает Times.Add(InKeyTime)
64 Вызывает Add(InTransform)
```

<a id="sym-75565"></a>

## FLiveLinkTransformKeys::Add

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkBufferData.h, строка 67 · function

```
void FLiveLinkTransformKeys::Add(const FTransform & InTransform)
```

AST · строки 67–103

```
69 Объявляет — FMovieSceneFloatValue NewValue(InTransform.GetTranslation().X);
70 Записывает в NewValue.InterpMode значение RCIM_Cubic
71 Вызывает LocationX.Add(NewValue)
72 Записывает в NewValue значение FMovieSceneFloatValue(InTransform.GetTranslation().Y)
73 Записывает в NewValue.InterpMode значение RCIM_Cubic
74 Вызывает LocationY.Add(NewValue)
75 Записывает в NewValue значение FMovieSceneFloatValue(InTransform.GetTranslation().Z)
76 Записывает в NewValue.InterpMode значение RCIM_Cubic
77 Вызывает LocationZ.Add(NewValue)
79 Объявляет — FRotator WoundRotation = InTransform.Rotator();
80 Записывает в NewValue значение FMovieSceneFloatValue(WoundRotation.Roll)
81 Записывает в NewValue.InterpMode значение RCIM_Cubic
82 Вызывает RotationX.Add(NewValue)
84 Записывает в NewValue значение FMovieSceneFloatValue(WoundRotation.Pitch)
85 Записывает в NewValue.InterpMode значение RCIM_Cubic
86 Вызывает RotationY.Add(NewValue)
88 Записывает в NewValue значение FMovieSceneFloatValue(WoundRotation.Yaw)
89 Записывает в NewValue.InterpMode значение RCIM_Cubic
90 Вызывает RotationZ.Add(NewValue)
92 Записывает в NewValue значение FMovieSceneFloatValue(InTransform.GetScale3D().X)
93 Записывает в NewValue.InterpMode значение RCIM_Cubic
94 Вызывает ScaleX.Add(NewValue)
96 Записывает в NewValue значение FMovieSceneFloatValue(InTransform.GetScale3D().Y)
97 Записывает в NewValue.InterpMode значение RCIM_Cubic
98 Вызывает ScaleY.Add(NewValue)
100 Записывает в NewValue значение FMovieSceneFloatValue(InTransform.GetScale3D().Z)
101 Записывает в NewValue.InterpMode значение RCIM_Cubic
102 Вызывает ScaleZ.Add(NewValue)
```

<a id="sym-75566"></a>

## FLiveLinkTransformKeys::AppendToFloatChannelsAndReset

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkBufferData.h, строка 108 · function

```
void FLiveLinkTransformKeys::AppendToFloatChannelsAndReset(int32 StartIndex,TArray<FMovieSceneFloatChannel> & FloatChannels)
```

AST · строки 108–137

```
110 Если (Times.Num() > 0)
112   Вызывает FloatChannels[StartIndex++].AddKeys(Times, LocationX)
113   Вызывает LocationX.Reset()
114   Вызывает FloatChannels[StartIndex++].AddKeys(Times, LocationY)
115   Вызывает LocationY.Reset()
116   Вызывает FloatChannels[StartIndex++].AddKeys(Times, LocationZ)
117   Вызывает LocationZ.Reset()
119   Вызывает FixEulerFlips(StartIndex, FloatChannels)
121   Вызывает FloatChannels[StartIndex++].AddKeys(Times, RotationX)
122   Вызывает RotationX.Reset()
123   Вызывает FloatChannels[StartIndex++].AddKeys(Times, RotationY)
124   Вызывает RotationY.Reset()
125   Вызывает FloatChannels[StartIndex++].AddKeys(Times, RotationZ)
126   Вызывает RotationZ.Reset()
128   Вызывает FloatChannels[StartIndex++].AddKeys(Times, ScaleX)
129   Вызывает ScaleX.Reset()
130   Вызывает FloatChannels[StartIndex++].AddKeys(Times, ScaleY)
131   Вызывает ScaleY.Reset()
132   Вызывает FloatChannels[StartIndex++].AddKeys(Times, ScaleZ)
133   Вызывает ScaleZ.Reset()
135   Вызывает Times.Reset()
```

<a id="sym-75567"></a>

## FMovieSceneLiveLinkEnumHandler::FMovieSceneLiveLinkEnumHandler

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkEnumHandler.h, строка 18 · function

```
FMovieSceneLiveLinkEnumHandler::FMovieSceneLiveLinkEnumHandler(const FLiveLinkStructPropertyBindings & InBinding,FLiveLinkPropertyData * PropertyStorage)
```

AST · строки 18–23

```
19 Инициализирует — : PropertyStorage(PropertyStorage) , PropertyBinding(InBinding) , ElementCount(0)
22 Пустое тело функции.
```

<a id="sym-75568"></a>

## FMovieSceneLiveLinkEnumHandler::~FMovieSceneLiveLinkEnumHandler

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkEnumHandler.h, строка 25 · prototype

```
FMovieSceneLiveLinkEnumHandler::~FMovieSceneLiveLinkEnumHandler()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-75569"></a>

## FMovieSceneLiveLinkEnumHandler::CreateChannels

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkEnumHandler.h, строка 29 · prototype

```
void FMovieSceneLiveLinkEnumHandler::CreateChannels(const UScriptStruct & InStruct,int32 InElementCount)
```

[Разбор связанной реализации](symbols-0076.md#sym-75365)

<a id="sym-75570"></a>

## FMovieSceneLiveLinkEnumHandler::RecordFrame

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkEnumHandler.h, строка 30 · prototype

```
void FMovieSceneLiveLinkEnumHandler::RecordFrame(const FFrameNumber & InFrameNumber,const UScriptStruct & InStruct,const FLiveLinkBaseFrameData * InFrameData)
```

[Разбор связанной реализации](symbols-0076.md#sym-75366)

<a id="sym-75571"></a>

## FMovieSceneLiveLinkEnumHandler::Finalize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkEnumHandler.h, строка 31 · prototype

```
void FMovieSceneLiveLinkEnumHandler::Finalize(bool bInReduceKeys,const FKeyDataOptimizationParams & InOptimizationParams)
```

[Разбор связанной реализации](symbols-0076.md#sym-75367)

<a id="sym-75572"></a>

## FMovieSceneLiveLinkEnumHandler::InitializeFromExistingChannels

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkEnumHandler.h, строка 34 · prototype

```
void FMovieSceneLiveLinkEnumHandler::InitializeFromExistingChannels(const UScriptStruct & InStruct)
```

[Разбор связанной реализации](symbols-0076.md#sym-75368)

<a id="sym-75573"></a>

## FMovieSceneLiveLinkEnumHandler::FillFrame

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkEnumHandler.h, строка 35 · prototype

```
void FMovieSceneLiveLinkEnumHandler::FillFrame(int32 InKeyIndex,const FLiveLinkWorldTime & InWorldTime,const TOptional<FQualifiedFrameTime> & InTimecodeTime,const UScriptStruct & InStruct,FLiveLinkBaseFrameData * OutFrame)
```

[Разбор связанной реализации](symbols-0076.md#sym-75369)

<a id="sym-75574"></a>

## FMovieSceneLiveLinkEnumHandler::FillFrameInterpolated

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkEnumHandler.h, строка 36 · prototype

```
void FMovieSceneLiveLinkEnumHandler::FillFrameInterpolated(const FFrameTime & InFrameTime,const FLiveLinkWorldTime & InWorldTime,const TOptional<FQualifiedFrameTime> & InTimecodeTime,const UScriptStruct & InStruct,FLiveLinkBaseFrameData * OutFrame)
```

[Разбор связанной реализации](symbols-0076.md#sym-75370)

<a id="sym-75575"></a>

## FMovieSceneLiveLinkEnumHandler::GetChannelValue

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkEnumHandler.h, строка 39 · prototype

```
int64 FMovieSceneLiveLinkEnumHandler::GetChannelValue(int32 InKeyIndex,int32 InChannelIndex)
```

[Разбор связанной реализации](symbols-0076.md#sym-75371)

<a id="sym-75576"></a>

## FMovieSceneLiveLinkEnumHandler::GetChannelValueInterpolated

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkEnumHandler.h, строка 40 · prototype

```
int64 FMovieSceneLiveLinkEnumHandler::GetChannelValueInterpolated(const FFrameTime & InFrameTime,int32 InChannelIndex)
```

[Разбор связанной реализации](symbols-0076.md#sym-75372)

<a id="sym-75577"></a>

## FMovieSceneLiveLinkPropertyHandler::FMovieSceneLiveLinkPropertyHandler

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkPropertyHandler.h, строка 19 · function

```
FMovieSceneLiveLinkPropertyHandler::FMovieSceneLiveLinkPropertyHandler(const FLiveLinkStructPropertyBindings & InBinding,FLiveLinkPropertyData * InOutPropertyStorage)
```

AST · строки 19–25

```
20 Инициализирует — : PropertyStorage(InOutPropertyStorage) , PropertyBinding(InBinding) , ElementCount(0)
24 Записывает в PropertyStorage->PropertyName значение InBinding.GetPropertyName()
```

<a id="sym-75578"></a>

## FMovieSceneLiveLinkPropertyHandler::~FMovieSceneLiveLinkPropertyHandler

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkPropertyHandler.h, строка 27 · prototype

```
FMovieSceneLiveLinkPropertyHandler::~FMovieSceneLiveLinkPropertyHandler()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-75579"></a>

## FMovieSceneLiveLinkPropertyHandler::CreateChannels

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkPropertyHandler.h, строка 31 · prototype

```
void FMovieSceneLiveLinkPropertyHandler::CreateChannels(const UScriptStruct & InStruct,int32 InElementCount)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0076.md#sym-75377) · [вариант 2](symbols-0076.md#sym-75382) · [вариант 3](symbols-0076.md#sym-75387) · [вариант 4](symbols-0076.md#sym-75392) · [вариант 5](symbols-0076.md#sym-75397) · [вариант 6](symbols-0076.md#sym-75402) · [вариант 7](symbols-0076.md#sym-75407)

<a id="sym-75580"></a>

## FMovieSceneLiveLinkPropertyHandler::RecordFrame

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkPropertyHandler.h, строка 32 · function

```
void FMovieSceneLiveLinkPropertyHandler::RecordFrame(const FFrameNumber & InFrameNumber,const UScriptStruct & InStruct,const FLiveLinkBaseFrameData * InFrameData)
```

AST · строки 32–46

```
34 Если (InFrameData != nullptr)
36   Цикл — for (int32 i = 0; i < ElementCount; ++i)
38     Объявляет — PropertyType NewValue = PropertyBinding.GetCurrentValueAt<PropertyType>(i, InStruct, InFrameData);
40     Объявляет — FLiveLinkPropertyKey<PropertyType> Key;
41     Записывает в Key.Time значение InFrameNumber
42     Записывает в Key.Value значение NewValue
43     Вызывает Keys[i].Add(Key)
```

<a id="sym-75581"></a>

## FMovieSceneLiveLinkPropertyHandler::Finalize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkPropertyHandler.h, строка 48 · prototype

```
void FMovieSceneLiveLinkPropertyHandler::Finalize(bool bInReduceKeys,const FKeyDataOptimizationParams & InOptimizationParams)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0076.md#sym-75379) · [вариант 2](symbols-0076.md#sym-75384) · [вариант 3](symbols-0076.md#sym-75389) · [вариант 4](symbols-0076.md#sym-75394) · [вариант 5](symbols-0076.md#sym-75399) · [вариант 6](symbols-0076.md#sym-75404) · [вариант 7](symbols-0076.md#sym-75409)

<a id="sym-75582"></a>

## FMovieSceneLiveLinkPropertyHandler::InitializeFromExistingChannels

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkPropertyHandler.h, строка 50 · prototype

```
void FMovieSceneLiveLinkPropertyHandler::InitializeFromExistingChannels(const UScriptStruct & InStruct)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0076.md#sym-75378) · [вариант 2](symbols-0076.md#sym-75383) · [вариант 3](symbols-0076.md#sym-75388) · [вариант 4](symbols-0076.md#sym-75393) · [вариант 5](symbols-0076.md#sym-75398) · [вариант 6](symbols-0076.md#sym-75403) · [вариант 7](symbols-0076.md#sym-75408)

<a id="sym-75583"></a>

## FMovieSceneLiveLinkPropertyHandler::FillFrame

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkPropertyHandler.h, строка 51 · function

```
void FMovieSceneLiveLinkPropertyHandler::FillFrame(int32 InKeyIndex,const FLiveLinkWorldTime & InWorldTime,const TOptional<FQualifiedFrameTime> & InTimecodeTime,const UScriptStruct & InStruct,FLiveLinkBaseFrameData * OutFrame)
```

AST · строки 51–58

```
53 Цикл — for (int32 i = 0; i < ElementCount; ++i)
55   Объявляет — const PropertyType Value = GetChannelValue(InKeyIndex, i);
56   Вызывает PropertyBinding.SetCurrentValueAt<PropertyType>(i, InStruct, OutFrame, Value)
```

<a id="sym-75584"></a>

## FMovieSceneLiveLinkPropertyHandler::FillFrameInterpolated

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkPropertyHandler.h, строка 60 · function

```
void FMovieSceneLiveLinkPropertyHandler::FillFrameInterpolated(const FFrameTime & InFrameTime,const FLiveLinkWorldTime & InWorldTime,const TOptional<FQualifiedFrameTime> & InTimecodeTime,const UScriptStruct & InStruct,FLiveLinkBaseFrameData * OutFrame)
```

AST · строки 60–67

```
62 Цикл — for (int32 i = 0; i < ElementCount; ++i)
64   Объявляет — const PropertyType Value = GetChannelValueInterpolated(InFrameTime, i);
65   Вызывает PropertyBinding.SetCurrentValueAt<PropertyType>(i, InStruct, OutFrame, Value)
```

<a id="sym-75585"></a>

## FMovieSceneLiveLinkPropertyHandler::GetChannelValue

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkPropertyHandler.h, строка 70 · prototype

```
PropertyType FMovieSceneLiveLinkPropertyHandler::GetChannelValue(int32 InKeyIndex,int32 InChannelIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-75586"></a>

## FMovieSceneLiveLinkPropertyHandler::GetChannelValueInterpolated

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkPropertyHandler.h, строка 71 · prototype

```
PropertyType FMovieSceneLiveLinkPropertyHandler::GetChannelValueInterpolated(const FFrameTime & InFrameTime,int32 InChannelIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-75587"></a>

## UMovieSceneLiveLinkSection::UMovieSceneLiveLinkSection

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSection.h, строка 33 · prototype

```
UE_API UMovieSceneLiveLinkSection::UMovieSceneLiveLinkSection(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0076.md#sym-75413)

<a id="sym-75588"></a>

## UMovieSceneLiveLinkSection::Initialize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSection.h, строка 35 · prototype

```
UE_API void UMovieSceneLiveLinkSection::Initialize(const FLiveLinkSubjectPreset & SubjectPreset,const TSharedPtr<FLiveLinkStaticDataStruct> & InStaticData)
```

[Разбор связанной реализации](symbols-0076.md#sym-75419)

<a id="sym-75589"></a>

## UMovieSceneLiveLinkSection::SetSubjectName

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSection.h, строка 36 · function

```
void UMovieSceneLiveLinkSection::SetSubjectName(const FName & InSubjectName)
```

Выполняет присваивание SubjectPreset.Key.SubjectName из InSubjectName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в SubjectPreset.Key.SubjectName значение InSubjectName
```

<a id="sym-75590"></a>

## UMovieSceneLiveLinkSection::CreateChannelProxy

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSection.h, строка 43 · prototype

```
UE_API int32 UMovieSceneLiveLinkSection::CreateChannelProxy()
```

[Разбор связанной реализации](symbols-0076.md#sym-75417)

Комментарий исходника

```
Called when first created. Creates the channels required to represent this section
```

<a id="sym-75591"></a>

## UMovieSceneLiveLinkSection::UpdateChannelProxy

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSection.h, строка 48 · prototype

```
UE_API void UMovieSceneLiveLinkSection::UpdateChannelProxy()
```

[Разбор связанной реализации](symbols-0076.md#sym-75418)

Комментарий исходника

```
Called during loading.
```

<a id="sym-75592"></a>

## UMovieSceneLiveLinkSection::SetMask

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSection.h, строка 50 · prototype

```
UE_API void UMovieSceneLiveLinkSection::SetMask(const TArray<bool> & InChannelMask)
```

[Разбор связанной реализации](symbols-0076.md#sym-75414)

<a id="sym-75593"></a>

## UMovieSceneLiveLinkSection::RecordFrame

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSection.h, строка 52 · prototype

```
UE_API void UMovieSceneLiveLinkSection::RecordFrame(FFrameNumber InFrameNumber,const FLiveLinkFrameDataStruct & InFrameData)
```

[Разбор связанной реализации](symbols-0076.md#sym-75415)

<a id="sym-75594"></a>

## UMovieSceneLiveLinkSection::FinalizeSection

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSection.h, строка 53 · prototype

```
UE_API void UMovieSceneLiveLinkSection::FinalizeSection(bool bReduceKeys,const FKeyDataOptimizationParams & OptimizationParams)
```

[Разбор связанной реализации](symbols-0076.md#sym-75416)

<a id="sym-75595"></a>

## UMovieSceneLiveLinkSection::GetMovieSectionForRole

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSection.h, строка 56 · prototype

```
UE_API TArray<TSubclassOf<UMovieSceneLiveLinkSection>> UMovieSceneLiveLinkSection::GetMovieSectionForRole(const TSubclassOf<ULiveLinkRole> & RoleToSupport)
```

[Разбор связанной реализации](symbols-0076.md#sym-75428)

<a id="sym-75596"></a>

## UMovieSceneLiveLinkSection::CreateSectionTemplate

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSection.h, строка 58 · prototype

```
UE_API FMovieSceneEvalTemplatePtr UMovieSceneLiveLinkSection::CreateSectionTemplate(const UMovieScenePropertyTrack & InTrack) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75429)

<a id="sym-75597"></a>

## UMovieSceneLiveLinkSection::Serialize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSection.h, строка 62 · prototype

```
UE_API void UMovieSceneLiveLinkSection::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0076.md#sym-75421)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-75598"></a>

## UMovieSceneLiveLinkSection::PostEditImport

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSection.h, строка 63 · prototype

```
UE_API void UMovieSceneLiveLinkSection::PostEditImport()
```

[Разбор связанной реализации](symbols-0076.md#sym-75422)

<a id="sym-75599"></a>

## UMovieSceneLiveLinkSection::PostLoad

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSection.h, строка 64 · prototype

```
UE_API void UMovieSceneLiveLinkSection::PostLoad()
```

[Разбор связанной реализации](symbols-0076.md#sym-75423)

<a id="sym-75600"></a>

## UMovieSceneLiveLinkSection::Modify

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSection.h, строка 67 · prototype

```
UE_API bool UMovieSceneLiveLinkSection::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0076.md#sym-75424)

<a id="sym-75601"></a>

## UMovieSceneLiveLinkSection::PostEditChangeProperty

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSection.h, строка 68 · prototype

```
UE_API void UMovieSceneLiveLinkSection::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0076.md#sym-75425)

<a id="sym-75602"></a>

## UMovieSceneLiveLinkSection::ExportCustomProperties

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSection.h, строка 69 · prototype

```
UE_API void UMovieSceneLiveLinkSection::ExportCustomProperties(FOutputDevice & Out,uint32 Indent)
```

[Разбор связанной реализации](symbols-0076.md#sym-75426)

<a id="sym-75603"></a>

## UMovieSceneLiveLinkSection::ImportCustomProperties

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSection.h, строка 70 · prototype

```
UE_API void UMovieSceneLiveLinkSection::ImportCustomProperties(const TCHAR * SourceText,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0076.md#sym-75427)

<a id="sym-75604"></a>

## UMovieSceneLiveLinkSection::GetChannelCount

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSection.h, строка 76 · prototype

```
UE_API int32 UMovieSceneLiveLinkSection::GetChannelCount() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75420)

<a id="sym-75605"></a>

## UMovieSceneLiveLinkSection::ConvertPreRoleData

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSection.h, строка 79 · prototype

```
UE_API void UMovieSceneLiveLinkSection::ConvertPreRoleData()
```

[Разбор связанной реализации](symbols-0076.md#sym-75430)

<a id="sym-75606"></a>

## LiveLinkPropertiesUtils::CreatePropertyHandler

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructProperties.h, строка 18 · prototype

```
TSharedPtr<IMovieSceneLiveLinkPropertyHandler> LiveLinkPropertiesUtils::CreatePropertyHandler(const UScriptStruct & InStruct,FLiveLinkPropertyData * InPropertyData)
```

[Разбор связанной реализации](symbols-0076.md#sym-75498)

<a id="sym-75607"></a>

## FLiveLinkPropertyData::FLiveLinkPropertyData

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructProperties.h, строка 27 · prototype

```
FLiveLinkPropertyData::FLiveLinkPropertyData()
```

[Разбор связанной реализации](symbols-0076.md#sym-75495)

<a id="sym-75608"></a>

## FLiveLinkPropertyData::~FLiveLinkPropertyData

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructProperties.h, строка 28 · prototype

```
FLiveLinkPropertyData::~FLiveLinkPropertyData()
```

[Разбор связанной реализации](symbols-0076.md#sym-75496)

<a id="sym-75609"></a>

## FLiveLinkPropertyData::GetChannelCount

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructProperties.h, строка 48 · function

```
int32 FLiveLinkPropertyData::GetChannelCount() const
```

AST · строки 48–51

```
50 Возвращает FloatChannel.Num() + StringChannel.Num() + IntegerChannel.Num() + BoolChannel.Num() + ByteChannel.Num()
```

<a id="sym-75610"></a>

## FLiveLinkSubSectionData::Serialize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructProperties.h, строка 64 · prototype

```
bool FLiveLinkSubSectionData::Serialize(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0076.md#sym-75499)

Комментарий исходника

```
Custom serializer that compresses property data before serializing it when doing persistent serialization.
```

<a id="sym-75611"></a>

## FLiveLinkStructPropertyBindings::FLiveLinkStructPropertyBindings

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 18 · prototype

```
UE_API FLiveLinkStructPropertyBindings::FLiveLinkStructPropertyBindings(FName InPropertyName,const FString & InPropertyPath)
```

[Разбор связанной реализации](symbols-0076.md#sym-75500)

<a id="sym-75612"></a>

## FLiveLinkStructPropertyBindings::CacheBinding

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 25 · prototype

```
UE_API void FLiveLinkStructPropertyBindings::CacheBinding(const UScriptStruct & InStruct)
```

[Разбор связанной реализации](symbols-0076.md#sym-75501)

Комментарий исходника

```
Rebuilds the property mappings for a specific UStruct, and adds them to the cache

@param InContainer The type to cache property for
```

<a id="sym-75613"></a>

## FLiveLinkStructPropertyBindings::GetProperty

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 33 · prototype

```
UE_API FProperty * FLiveLinkStructPropertyBindings::GetProperty(const UScriptStruct & InStruct) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75502)

Комментарий исходника

```
Gets the FProperty that is bound to the container

@param InContainer	The Struct that owns the property
@return				The property on the Struct if it exists
```

<a id="sym-75614"></a>

## FLiveLinkStructPropertyBindings::GetCurrentValue

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 44 · function

```
ValueType FLiveLinkStructPropertyBindings::GetCurrentValue(const UScriptStruct & InStruct,const void * InSourceAddress)
```

AST · строки 44–47

```
46 Возвращает GetCurrentValueAt<ValueType>(0, InStruct, InSourceAddress)
```

<a id="sym-75615"></a>

## FLiveLinkStructPropertyBindings::GetCurrentValueAt

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 58 · function

```
ValueType FLiveLinkStructPropertyBindings::GetCurrentValueAt(int32 InIndex,const UScriptStruct & InStruct,const void * InSourceAddress)
```

AST · строки 58–80

```
60 Объявляет — FPropertyWrapper FoundProperty = FindOrAdd(InStruct);
62 Если (FProperty* Property = FoundProperty.GetProperty())
64   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
66     Объявляет — const ValueType* BaseAddr = FoundProperty.GetPropertyAddress<ValueType>(InSourceAddress, 0);
67     Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, BaseAddr);
68     Вызывает ArrayHelper.ExpandForIndex(InIndex)
69     Объявляет — const ValueType* ValuePtr = reinterpret_cast<const ValueType*>(ArrayHelper.GetRawPtr(InIndex));
70     Возвращает ValuePtr ? *ValuePtr : ValueType()
72   Иначе
74     Вызывает checkSlow(InIndex >= 0 && InIndex < Property->ArrayDim)
75     Объявляет — const ValueType* BaseAddr = FoundProperty.GetPropertyAddress<ValueType>(InSourceAddress, InIndex);
76     Возвращает BaseAddr ? *BaseAddr : ValueType()
79 Возвращает ValueType()
```

<a id="sym-75616"></a>

## FLiveLinkStructPropertyBindings::GetCurrentValueForEnum

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 90 · function

```
int64 FLiveLinkStructPropertyBindings::GetCurrentValueForEnum(const UScriptStruct & InStruct,const void * InSourceAddress)
```

Возвращает результат GetCurrentValueForEnumAt с аргументами 0, InStruct, InSourceAddress. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает GetCurrentValueForEnumAt(0, InStruct, InSourceAddress)
```

<a id="sym-75617"></a>

## FLiveLinkStructPropertyBindings::GetCurrentValueForEnumAt

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 103 · prototype

```
UE_API int64 FLiveLinkStructPropertyBindings::GetCurrentValueForEnumAt(int32 InIndex,const UScriptStruct & InStruct,const void * InSourceAddress)
```

[Разбор связанной реализации](symbols-0076.md#sym-75503)

Комментарий исходника

```
Gets the current value of an enum property at desired index

@param InIndex	The index of the desired value in the ArrayProperty
@param InStruct	The struct to get the property from
@param InSourceAddress	The address of the instanced struct
@return ValueType	The current value
```

<a id="sym-75618"></a>

## FLiveLinkStructPropertyBindings::SetCurrentValue

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 115 · function

```
void FLiveLinkStructPropertyBindings::SetCurrentValue(const UScriptStruct & InStruct,void * InSourceAddress,typename TCallTraits<ValueType>::ParamType InValue)
```

AST · строки 115–118

```
117 Вызывает SetCurrentValueAt<ValueType>(0, InStruct, InSourceAddress, InValue)
```

<a id="sym-75619"></a>

## FLiveLinkStructPropertyBindings::SetCurrentValueAt

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 129 · function

```
void FLiveLinkStructPropertyBindings::SetCurrentValueAt(int32 InIndex,const UScriptStruct & InStruct,void * InSourceAddress,typename TCallTraits<ValueType>::ParamType InValue)
```

AST · строки 129–156

```
131 Объявляет — FPropertyWrapper FoundProperty = FindOrAdd(InStruct);
133 Если (FProperty* Property = FoundProperty.GetProperty())
135   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
137     Объявляет — ValueType* BaseAddr = FoundProperty.GetPropertyAddress<ValueType>(InSourceAddress, 0);
138     Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, BaseAddr);
139     Вызывает ArrayHelper.ExpandForIndex(InIndex)
140     Объявляет — ValueType* ValuePtr = reinterpret_cast<ValueType*>(ArrayHelper.GetRawPtr(InIndex));
141     Если (ValuePtr)
143       Записывает в *ValuePtr значение InValue
146   Иначе
148     Вызывает checkSlow(InIndex >= 0 && InIndex < Property->ArrayDim)
149     Объявляет — ValueType* BaseAddr = FoundProperty.GetPropertyAddress<ValueType>(InSourceAddress, InIndex);
150     Если (BaseAddr)
152       Записывает в *BaseAddr значение InValue
```

<a id="sym-75620"></a>

## FLiveLinkStructPropertyBindings::SetCurrentValueForEnum

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 166 · function

```
void FLiveLinkStructPropertyBindings::SetCurrentValueForEnum(const UScriptStruct & InStruct,void * InSourceAddress,int64 InValue)
```

Передаёт управление SetCurrentValueForEnumAt с аргументами 0, InStruct, InSourceAddress, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает SetCurrentValueForEnumAt(0, InStruct, InSourceAddress, InValue)
```

<a id="sym-75621"></a>

## FLiveLinkStructPropertyBindings::SetCurrentValueForEnumAt

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 179 · prototype

```
UE_API void FLiveLinkStructPropertyBindings::SetCurrentValueForEnumAt(int32 InIndex,const UScriptStruct & InStruct,void * InSourceAddress,int64 InValue)
```

[Разбор связанной реализации](symbols-0076.md#sym-75504)

Комментарий исходника

```
Sets the current value of an Enum property on an instance of a UStruct to a certain Index

@param InIndex, Index where to write the value
@param InStruct	The struct to set the property on
@param InSourceAddress	The address of the instanced struct
@param InValue   The value to set
```

<a id="sym-75622"></a>

## FLiveLinkStructPropertyBindings::GetPropertyPath

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 182 · function

```
const FString & FLiveLinkStructPropertyBindings::GetPropertyPath() const
```

Границы Ctags · строки 182–185

```
184 Возвращает PropertyPath
```

<a id="sym-75623"></a>

## FLiveLinkStructPropertyBindings::GetPropertyName

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 188 · function

```
const FName & FLiveLinkStructPropertyBindings::GetPropertyName() const
```

Границы Ctags · строки 188–191

```
190 Возвращает PropertyName
```

<a id="sym-75624"></a>

## FLiveLinkStructPropertyBindings::FPropertyNameKey::FPropertyNameKey

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 196 · function

```
FLiveLinkStructPropertyBindings::FPropertyNameKey::FPropertyNameKey(FName InStructName,FName InPropertyName)
```

AST · строки 196–198

```
197 Инициализирует — : StructName(InStructName), PropertyName(InPropertyName)
198 Пустое тело функции.
```

<a id="sym-75625"></a>

## FLiveLinkStructPropertyBindings::FPropertyNameKey::operator ==

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 200 · function

```
bool FLiveLinkStructPropertyBindings::FPropertyNameKey::operator ==(const FPropertyNameKey & Other) const
```

AST · строки 200–203

```
202 Возвращает (StructName == Other.StructName) && (PropertyName == Other.PropertyName)
```

<a id="sym-75626"></a>

## FLiveLinkStructPropertyBindings::GetTypeHash

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 205 · function

```
uint32 FLiveLinkStructPropertyBindings::GetTypeHash(const FPropertyNameKey & Key)
```

AST · строки 205–208

```
207 Возвращает HashCombine(GetTypeHash(Key.StructName), GetTypeHash(Key.PropertyName))
```

<a id="sym-75627"></a>

## FLiveLinkStructPropertyBindings::FPropertyWrapper::GetProperty

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 219 · function

```
FProperty * FLiveLinkStructPropertyBindings::FPropertyWrapper::GetProperty() const
```

Возвращает результат Property.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает Property.Get()
```

<a id="sym-75628"></a>

## FLiveLinkStructPropertyBindings::FPropertyWrapper::GetPropertyAddress

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 225 · function

```
ValueType * FLiveLinkStructPropertyBindings::FPropertyWrapper::GetPropertyAddress(void * BaseContainerAddress,int32 Index) const
```

AST · строки 225–230

```
227 Объявляет — FProperty* PropertyPtr = GetProperty();
228 Объявляет — const PTRINT NewAddress = (PTRINT)BaseContainerAddress + DeltaAddress;
229 Возвращает PropertyPtr ? PropertyPtr->ContainerPtrToValuePtr<ValueType>((void*)NewAddress, Index) : nullptr
```

<a id="sym-75629"></a>

## FLiveLinkStructPropertyBindings::FPropertyWrapper::GetPropertyAddress

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 233 · function

```
const ValueType * FLiveLinkStructPropertyBindings::FPropertyWrapper::GetPropertyAddress(const void * BaseContainerAddress,int32 Index) const
```

AST · строки 233–238

```
235 Объявляет — FProperty* PropertyPtr = GetProperty();
236 Объявляет — const PTRINT NewAddress = (PTRINT)BaseContainerAddress + DeltaAddress;
237 Возвращает PropertyPtr ? PropertyPtr->ContainerPtrToValuePtr<const ValueType>((void*)NewAddress, Index) : nullptr
```

<a id="sym-75630"></a>

## FLiveLinkStructPropertyBindings::FPropertyWrapper::FPropertyWrapper

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 240 · function

```
FLiveLinkStructPropertyBindings::FPropertyWrapper::FPropertyWrapper()
```

AST · строки 240–243

```
241 Инициализирует — : Property(nullptr) , DeltaAddress(0)
243 Пустое тело функции.
```

<a id="sym-75631"></a>

## FLiveLinkStructPropertyBindings::FindPropertyRecursive

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 246 · prototype

```
UE_API FPropertyWrapper FLiveLinkStructPropertyBindings::FindPropertyRecursive(const UScriptStruct * InStruct,TArray<FString> & InPropertyNames,uint32 Index,void * ContainerAddress,int32 PreviousDelta)
```

[Разбор связанной реализации](symbols-0076.md#sym-75509)

<a id="sym-75632"></a>

## FLiveLinkStructPropertyBindings::FindProperty

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 247 · prototype

```
UE_API FPropertyWrapper FLiveLinkStructPropertyBindings::FindProperty(const UScriptStruct & InStruct,const FString & InPropertyName)
```

[Разбор связанной реализации](symbols-0076.md#sym-75510)

<a id="sym-75633"></a>

## FLiveLinkStructPropertyBindings::FindOrAdd

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 250 · function

```
FPropertyWrapper FLiveLinkStructPropertyBindings::FindOrAdd(const UScriptStruct & InStruct)
```

AST · строки 250–262

```
252 Объявляет — FPropertyNameKey Key(InStruct.GetFName(), PropertyName);
254 Объявляет — const FPropertyWrapper* PropertyWrapper = PropertyCache.Find(Key);
255 Если (PropertyWrapper)
257   Возвращает *PropertyWrapper
260 Вызывает CacheBinding(InStruct)
261 Возвращает PropertyCache.FindRef(Key)
```

<a id="sym-75634"></a>

## FLiveLinkStructPropertyBindings::GetCurrentValue

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 278 · prototype

```
bool FLiveLinkStructPropertyBindings::GetCurrentValue(const UScriptStruct & InStruct,const void * InSourceAddress)
```

[Разбор связанной реализации](symbols-0076.md#sym-75505)

Комментарий исходника

```
Explicit specializations for bools
```

<a id="sym-75635"></a>

## FLiveLinkStructPropertyBindings::SetCurrentValue

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 282 · prototype

```
void FLiveLinkStructPropertyBindings::SetCurrentValue(const UScriptStruct & InStruct,void * InSourceAddress,TCallTraits<bool>::ParamType InValue)
```

[Разбор связанной реализации](symbols-0076.md#sym-75507)

<a id="sym-75636"></a>

## FLiveLinkStructPropertyBindings::GetCurrentValueAt

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 285 · prototype

```
bool FLiveLinkStructPropertyBindings::GetCurrentValueAt(int32 InIndex,const UScriptStruct & InStruct,const void * InSourceAddress)
```

[Разбор связанной реализации](symbols-0076.md#sym-75506)

<a id="sym-75637"></a>

## FLiveLinkStructPropertyBindings::SetCurrentValueAt

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkStructPropertyBindings.h, строка 286 · prototype

```
void FLiveLinkStructPropertyBindings::SetCurrentValueAt(int32 InIndex,const UScriptStruct & InStruct,void * InSourceAddress,TCallTraits<bool>::ParamType InValue)
```

[Разбор связанной реализации](symbols-0076.md#sym-75508)

<a id="sym-75638"></a>

## MovieSceneLiveLinkSectionUtils::CreateChannelEditor

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSection.h, строка 27 · function

```
void MovieSceneLiveLinkSectionUtils::CreateChannelEditor(const FText & InDisplayName,ChannelType & InChannel,int32 InChannelIndex,ExtendedEditorDataType && InExtendedEditorDataType,TArray<bool> & OutChannelMask,FMovieSceneChannelProxyData & OutChannelData)
```

AST · строки 27–34

```
29 Объявляет — FMovieSceneChannelMetaData ChannelEditorData(FName(*(InDisplayName.ToString())), InDisplayName);
30 Записывает в ChannelEditorData.SortOrder значение InChannelIndex
31 Записывает в ChannelEditorData.bCanCollapseToTrack значение false
32 Записывает в ChannelEditorData.bEnabled значение OutChannelMask[InChannelIndex]
33 Вызывает OutChannelData.Add(InChannel, ChannelEditorData, InExtendedEditorDataType)
```

<a id="sym-75639"></a>

## UMovieSceneLiveLinkSubSection::UMovieSceneLiveLinkSubSection

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSection.h, строка 49 · prototype

```
UE_API UMovieSceneLiveLinkSubSection::UMovieSceneLiveLinkSubSection(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0076.md#sym-75511)

<a id="sym-75640"></a>

## UMovieSceneLiveLinkSubSection::Initialize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSection.h, строка 58 · prototype

```
UE_API void UMovieSceneLiveLinkSubSection::Initialize(TSubclassOf<ULiveLinkRole> InSubjectRole,const TSharedPtr<FLiveLinkStaticDataStruct> & InStaticData)
```

[Разбор связанной реализации](symbols-0076.md#sym-75512)

Комментарий исходника

```
Called when creating the section for the first time. Will setup the subject role and the static data
Should create the channels associated with the subsection
```

<a id="sym-75641"></a>

## UMovieSceneLiveLinkSubSection::CreateChannelProxy

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSection.h, строка 63 · function

```
int32 UMovieSceneLiveLinkSubSection::CreateChannelProxy(int32 InChannelIndex,TArray<bool> & OutChannelMask,FMovieSceneChannelProxyData & OutChannelData)
```

AST · строки 63–63

```
63 Возвращает 0
```

<a id="sym-75642"></a>

## UMovieSceneLiveLinkSubSection::RecordFrame

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSection.h, строка 68 · function

```
void UMovieSceneLiveLinkSubSection::RecordFrame(FFrameNumber InFrameNumber,const FLiveLinkFrameDataStruct & InFrameData)
```

Границы Ctags · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-75643"></a>

## UMovieSceneLiveLinkSubSection::FinalizeSection

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSection.h, строка 73 · function

```
void UMovieSceneLiveLinkSubSection::FinalizeSection(bool bReduceKeys,const FKeyDataOptimizationParams & OptimizationParams)
```

Границы Ctags · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-75644"></a>

## UMovieSceneLiveLinkSubSection::GetChannelCount

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSection.h, строка 78 · prototype

```
UE_API int32 UMovieSceneLiveLinkSubSection::GetChannelCount() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75513)

Комментарий исходника

```
Gets the number of channels associated with this sub section
```

<a id="sym-75645"></a>

## UMovieSceneLiveLinkSubSection::IsRoleSupported

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSection.h, строка 83 · function

```
bool UMovieSceneLiveLinkSubSection::IsRoleSupported(const TSubclassOf<ULiveLinkRole> & RoleToSupport) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–83

```
83 Возвращает false
```

<a id="sym-75646"></a>

## UMovieSceneLiveLinkSubSection::GetLiveLinkSubSectionForRole

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSection.h, строка 84 · prototype

```
UE_API TArray<TSubclassOf<UMovieSceneLiveLinkSubSection>> UMovieSceneLiveLinkSubSection::GetLiveLinkSubSectionForRole(const TSubclassOf<ULiveLinkRole> & RoleToSupport)
```

[Разбор связанной реализации](symbols-0076.md#sym-75514)

<a id="sym-75647"></a>

## UMovieSceneLiveLinkSubSection::SetStaticData

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSection.h, строка 86 · prototype

```
UE_API void UMovieSceneLiveLinkSubSection::SetStaticData(const TSharedPtr<FLiveLinkStaticDataStruct> & InStaticData)
```

[Разбор связанной реализации](symbols-0076.md#sym-75515)

<a id="sym-75648"></a>

## UMovieSceneLiveLinkSubSection::GetPropertyData

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSection.h, строка 88 · prototype

```
UE_API FLiveLinkPropertyData * UMovieSceneLiveLinkSubSection::GetPropertyData(int32 InPropertyIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-75649"></a>

## UMovieSceneLiveLinkSubSection::PostLoad

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSection.h, строка 92 · prototype

```
UE_API void UMovieSceneLiveLinkSubSection::PostLoad()
```

[Разбор связанной реализации](symbols-0076.md#sym-75516)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-75650"></a>

## UMovieSceneLiveLinkSubSectionAnimation::UMovieSceneLiveLinkSubSectionAnimation

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSectionAnimation.h, строка 25 · prototype

```
UE_API UMovieSceneLiveLinkSubSectionAnimation::UMovieSceneLiveLinkSubSectionAnimation(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0076.md#sym-75517)

<a id="sym-75651"></a>

## UMovieSceneLiveLinkSubSectionAnimation::Initialize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSectionAnimation.h, строка 27 · prototype

```
UE_API void UMovieSceneLiveLinkSubSectionAnimation::Initialize(TSubclassOf<ULiveLinkRole> InSubjectRole,const TSharedPtr<FLiveLinkStaticDataStruct> & InStaticData)
```

[Разбор связанной реализации](symbols-0076.md#sym-75518)

<a id="sym-75652"></a>

## UMovieSceneLiveLinkSubSectionAnimation::CreateChannelProxy

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSectionAnimation.h, строка 28 · prototype

```
UE_API int32 UMovieSceneLiveLinkSubSectionAnimation::CreateChannelProxy(int32 InChannelIndex,TArray<bool> & OutChannelMask,FMovieSceneChannelProxyData & OutChannelData)
```

[Разбор связанной реализации](symbols-0076.md#sym-75519)

<a id="sym-75653"></a>

## UMovieSceneLiveLinkSubSectionAnimation::RecordFrame

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSectionAnimation.h, строка 29 · prototype

```
UE_API void UMovieSceneLiveLinkSubSectionAnimation::RecordFrame(FFrameNumber InFrameNumber,const FLiveLinkFrameDataStruct & InFrameData)
```

[Разбор связанной реализации](symbols-0076.md#sym-75521)

<a id="sym-75654"></a>

## UMovieSceneLiveLinkSubSectionAnimation::FinalizeSection

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSectionAnimation.h, строка 30 · prototype

```
UE_API void UMovieSceneLiveLinkSubSectionAnimation::FinalizeSection(bool bReduceKeys,const FKeyDataOptimizationParams & OptimizationParams)
```

[Разбор связанной реализации](symbols-0076.md#sym-75522)

<a id="sym-75655"></a>

## UMovieSceneLiveLinkSubSectionAnimation::IsRoleSupported

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSectionAnimation.h, строка 34 · prototype

```
UE_API bool UMovieSceneLiveLinkSubSectionAnimation::IsRoleSupported(const TSubclassOf<ULiveLinkRole> & RoleToSupport) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75523)

<a id="sym-75656"></a>

## UMovieSceneLiveLinkSubSectionAnimation::CreatePropertiesChannel

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSectionAnimation.h, строка 37 · prototype

```
void UMovieSceneLiveLinkSubSectionAnimation::CreatePropertiesChannel()
```

[Разбор связанной реализации](symbols-0076.md#sym-75520)

<a id="sym-75657"></a>

## UMovieSceneLiveLinkSubSectionBasicRole::UMovieSceneLiveLinkSubSectionBasicRole

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSectionBasicRole.h, строка 23 · prototype

```
UE_API UMovieSceneLiveLinkSubSectionBasicRole::UMovieSceneLiveLinkSubSectionBasicRole(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0076.md#sym-75524)

<a id="sym-75658"></a>

## UMovieSceneLiveLinkSubSectionBasicRole::Initialize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSectionBasicRole.h, строка 25 · prototype

```
UE_API void UMovieSceneLiveLinkSubSectionBasicRole::Initialize(TSubclassOf<ULiveLinkRole> InSubjectRole,const TSharedPtr<FLiveLinkStaticDataStruct> & InStaticData)
```

[Разбор связанной реализации](symbols-0076.md#sym-75525)

<a id="sym-75659"></a>

## UMovieSceneLiveLinkSubSectionBasicRole::CreateChannelProxy

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSectionBasicRole.h, строка 26 · prototype

```
UE_API int32 UMovieSceneLiveLinkSubSectionBasicRole::CreateChannelProxy(int32 InChannelIndex,TArray<bool> & OutChannelMask,FMovieSceneChannelProxyData & OutChannelData)
```

[Разбор связанной реализации](symbols-0076.md#sym-75526)

<a id="sym-75660"></a>

## UMovieSceneLiveLinkSubSectionBasicRole::RecordFrame

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSectionBasicRole.h, строка 27 · prototype

```
UE_API void UMovieSceneLiveLinkSubSectionBasicRole::RecordFrame(FFrameNumber InFrameNumber,const FLiveLinkFrameDataStruct & InFrameData)
```

[Разбор связанной реализации](symbols-0076.md#sym-75528)

<a id="sym-75661"></a>

## UMovieSceneLiveLinkSubSectionBasicRole::FinalizeSection

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSectionBasicRole.h, строка 28 · prototype

```
UE_API void UMovieSceneLiveLinkSubSectionBasicRole::FinalizeSection(bool bReduceKeys,const FKeyDataOptimizationParams & OptimizationParams)
```

[Разбор связанной реализации](symbols-0076.md#sym-75529)

<a id="sym-75662"></a>

## UMovieSceneLiveLinkSubSectionBasicRole::IsRoleSupported

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSectionBasicRole.h, строка 32 · prototype

```
UE_API bool UMovieSceneLiveLinkSubSectionBasicRole::IsRoleSupported(const TSubclassOf<ULiveLinkRole> & RoleToSupport) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75530)

<a id="sym-75663"></a>

## UMovieSceneLiveLinkSubSectionBasicRole::CreatePropertiesChannel

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSectionBasicRole.h, строка 35 · prototype

```
void UMovieSceneLiveLinkSubSectionBasicRole::CreatePropertiesChannel()
```

[Разбор связанной реализации](symbols-0076.md#sym-75527)

<a id="sym-75664"></a>

## UMovieSceneLiveLinkSubSectionProperties::UMovieSceneLiveLinkSubSectionProperties

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSectionProperties.h, строка 23 · prototype

```
UE_API UMovieSceneLiveLinkSubSectionProperties::UMovieSceneLiveLinkSubSectionProperties(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0076.md#sym-75531)

<a id="sym-75665"></a>

## UMovieSceneLiveLinkSubSectionProperties::Initialize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSectionProperties.h, строка 25 · prototype

```
UE_API void UMovieSceneLiveLinkSubSectionProperties::Initialize(TSubclassOf<ULiveLinkRole> InSubjectRole,const TSharedPtr<FLiveLinkStaticDataStruct> & InStaticData)
```

[Разбор связанной реализации](symbols-0076.md#sym-75532)

<a id="sym-75666"></a>

## UMovieSceneLiveLinkSubSectionProperties::CreateChannelProxy

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSectionProperties.h, строка 26 · prototype

```
UE_API int32 UMovieSceneLiveLinkSubSectionProperties::CreateChannelProxy(int32 InChannelIndex,TArray<bool> & OutChannelMask,FMovieSceneChannelProxyData & OutChannelData)
```

[Разбор связанной реализации](symbols-0076.md#sym-75533)

<a id="sym-75667"></a>

## UMovieSceneLiveLinkSubSectionProperties::RecordFrame

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSectionProperties.h, строка 27 · prototype

```
UE_API void UMovieSceneLiveLinkSubSectionProperties::RecordFrame(FFrameNumber InFrameNumber,const FLiveLinkFrameDataStruct & InFrameData)
```

[Разбор связанной реализации](symbols-0076.md#sym-75536)

<a id="sym-75668"></a>

## UMovieSceneLiveLinkSubSectionProperties::FinalizeSection

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSectionProperties.h, строка 28 · prototype

```
UE_API void UMovieSceneLiveLinkSubSectionProperties::FinalizeSection(bool bReduceKeys,const FKeyDataOptimizationParams & OptimizationParams)
```

[Разбор связанной реализации](symbols-0076.md#sym-75537)

<a id="sym-75669"></a>

## UMovieSceneLiveLinkSubSectionProperties::IsRoleSupported

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSectionProperties.h, строка 32 · prototype

```
UE_API bool UMovieSceneLiveLinkSubSectionProperties::IsRoleSupported(const TSubclassOf<ULiveLinkRole> & RoleToSupport) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75540)

<a id="sym-75670"></a>

## UMovieSceneLiveLinkSubSectionProperties::CreatePropertyList

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSectionProperties.h, строка 37 · prototype

```
void UMovieSceneLiveLinkSubSectionProperties::CreatePropertyList(UScriptStruct * InScriptStruct,bool bCheckInterpFlag,const FString & InOwner)
```

[Разбор связанной реализации](symbols-0076.md#sym-75534)

<a id="sym-75671"></a>

## UMovieSceneLiveLinkSubSectionProperties::CreatePropertiesChannel

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSectionProperties.h, строка 38 · prototype

```
void UMovieSceneLiveLinkSubSectionProperties::CreatePropertiesChannel(UScriptStruct * InScriptStruct)
```

[Разбор связанной реализации](symbols-0076.md#sym-75535)

<a id="sym-75672"></a>

## UMovieSceneLiveLinkSubSectionProperties::IsPropertyTypeSupported

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSectionProperties.h, строка 39 · prototype

```
bool UMovieSceneLiveLinkSubSectionProperties::IsPropertyTypeSupported(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75538)

<a id="sym-75673"></a>

## UMovieSceneLiveLinkSubSectionProperties::CreateChannelProxyInternal

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkSubSectionProperties.h, строка 40 · prototype

```
int32 UMovieSceneLiveLinkSubSectionProperties::CreateChannelProxyInternal(FProperty * InPropertyPtr,FLiveLinkPropertyData & OutPropertyData,int32 InPropertyIndex,int32 GlobalIndex,TArray<bool> & OutChannelMask,FMovieSceneChannelProxyData & OutChannelData,const FText & InPropertyName)
```

[Разбор связанной реализации](symbols-0076.md#sym-75539)

<a id="sym-75674"></a>

## UMovieSceneLiveLinkTrack::UMovieSceneLiveLinkTrack

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkTrack.h, строка 21 · prototype

```
UMovieSceneLiveLinkTrack::UMovieSceneLiveLinkTrack(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0076.md#sym-75541)

<a id="sym-75675"></a>

## UMovieSceneLiveLinkTrack::SetTrackRole

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkTrack.h, строка 23 · function

```
void UMovieSceneLiveLinkTrack::SetTrackRole(const TSubclassOf<ULiveLinkRole> & InTrackRole)
```

Выполняет присваивание TrackRole из InTrackRole. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–23

```
23 Записывает в TrackRole значение InTrackRole
```

<a id="sym-75676"></a>

## UMovieSceneLiveLinkTrack::GetTrackRole

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkTrack.h, строка 24 · function

```
TSubclassOf<ULiveLinkRole> UMovieSceneLiveLinkTrack::GetTrackRole() const
```

AST · строки 24–24

```
24 Возвращает TrackRole
```

<a id="sym-75677"></a>

## UMovieSceneLiveLinkTrack::SupportsType

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkTrack.h, строка 27 · prototype

```
bool UMovieSceneLiveLinkTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75542)

Комментарий исходника

```
UMovieSceneTrack interface
```

<a id="sym-75678"></a>

## UMovieSceneLiveLinkTrack::CreateNewSection

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkTrack.h, строка 28 · prototype

```
UMovieSceneSection * UMovieSceneLiveLinkTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0076.md#sym-75543)

<a id="sym-75679"></a>

## UMovieSceneLiveLinkTrack::CreateTemplateForSection

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkTrack.h, строка 29 · prototype

```
FMovieSceneEvalTemplatePtr UMovieSceneLiveLinkTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75544)

<a id="sym-75680"></a>

## UMovieSceneLiveLinkTrack::PostCompile

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkTrack.h, строка 30 · prototype

```
void UMovieSceneLiveLinkTrack::PostCompile(FMovieSceneEvaluationTrack & Track,const FMovieSceneTrackCompilerArgs & Args) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75545)

<a id="sym-75681"></a>

## UMovieSceneLiveLinkTrack::CanRename

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkTrack.h, строка 33 · function

```
bool UMovieSceneLiveLinkTrack::CanRename() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-75682"></a>

## UMovieSceneLiveLinkTrack::SetDisplayName

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkTrack.h, строка 35 · prototype

```
void UMovieSceneLiveLinkTrack::SetDisplayName(const FText & NewDisplayName)
```

[Разбор связанной реализации](symbols-0076.md#sym-75546)

<a id="sym-75683"></a>

## FMovieSceneLiveLinkTransformHandler::FMovieSceneLiveLinkTransformHandler

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkTransformHandler.h, строка 19 · function

```
FMovieSceneLiveLinkTransformHandler::FMovieSceneLiveLinkTransformHandler(const FLiveLinkStructPropertyBindings & InBinding,FLiveLinkPropertyData * PropertyStorage)
```

AST · строки 19–24

```
20 Инициализирует — : PropertyStorage(PropertyStorage) , PropertyBinding(InBinding) , ElementCount(0)
23 Пустое тело функции.
```

<a id="sym-75684"></a>

## FMovieSceneLiveLinkTransformHandler::~FMovieSceneLiveLinkTransformHandler

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkTransformHandler.h, строка 26 · prototype

```
FMovieSceneLiveLinkTransformHandler::~FMovieSceneLiveLinkTransformHandler()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-75685"></a>

## FMovieSceneLiveLinkTransformHandler::CreateChannels

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkTransformHandler.h, строка 30 · prototype

```
void FMovieSceneLiveLinkTransformHandler::CreateChannels(const UScriptStruct & InStruct,int32 InElementCount)
```

[Разбор связанной реализации](symbols-0076.md#sym-75552)

<a id="sym-75686"></a>

## FMovieSceneLiveLinkTransformHandler::RecordFrame

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkTransformHandler.h, строка 31 · prototype

```
void FMovieSceneLiveLinkTransformHandler::RecordFrame(const FFrameNumber & InFrameNumber,const UScriptStruct & InStruct,const FLiveLinkBaseFrameData * InFrameData)
```

[Разбор связанной реализации](symbols-0076.md#sym-75553)

<a id="sym-75687"></a>

## FMovieSceneLiveLinkTransformHandler::Finalize

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkTransformHandler.h, строка 32 · prototype

```
void FMovieSceneLiveLinkTransformHandler::Finalize(bool bInReduceKeys,const FKeyDataOptimizationParams & InOptimizationParams)
```

[Разбор связанной реализации](symbols-0076.md#sym-75554)

<a id="sym-75688"></a>

## FMovieSceneLiveLinkTransformHandler::InitializeFromExistingChannels

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkTransformHandler.h, строка 34 · prototype

```
void FMovieSceneLiveLinkTransformHandler::InitializeFromExistingChannels(const UScriptStruct & InStruct)
```

[Разбор связанной реализации](symbols-0076.md#sym-75549)

<a id="sym-75689"></a>

## FMovieSceneLiveLinkTransformHandler::FillFrame

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkTransformHandler.h, строка 35 · prototype

```
void FMovieSceneLiveLinkTransformHandler::FillFrame(int32 InKeyIndex,const FLiveLinkWorldTime & InWorldTime,const TOptional<FQualifiedFrameTime> & InTimecodeTime,const UScriptStruct & InStruct,FLiveLinkBaseFrameData * OutFrame)
```

[Разбор связанной реализации](symbols-0076.md#sym-75550)

<a id="sym-75690"></a>

## FMovieSceneLiveLinkTransformHandler::FillFrameInterpolated

Plugins/Animation/LiveLink/Source/LiveLinkMovieScene/Public/MovieScene/MovieSceneLiveLinkTransformHandler.h, строка 36 · prototype

```
void FMovieSceneLiveLinkTransformHandler::FillFrameInterpolated(const FFrameTime & InFrameTime,const FLiveLinkWorldTime & InWorldTime,const TOptional<FQualifiedFrameTime> & InTimecodeTime,const UScriptStruct & InStruct,FLiveLinkBaseFrameData * OutFrame)
```

[Разбор связанной реализации](symbols-0076.md#sym-75551)

<a id="sym-75691"></a>

## LiveLinkMultiUserUtils::HandleTransactionFiltering

Plugins/Animation/LiveLink/Source/LiveLinkMultiUser/Private/LiveLinkMultiUserModule.cpp, строка 13 · function

```
ETransactionFilterResult LiveLinkMultiUserUtils::HandleTransactionFiltering(const FConcertTransactionFilterArgs & FilterArgs)
```

AST · строки 13–19

```
15 Объявляет — const UObject* ObjectToFilter = FilterArgs.ObjectToFilter;
16 Возвращает ObjectToFilter && ObjectToFilter->IsA<ULiveLinkControllerBase>() ? ETransactionFilterResult::IncludeObject : ETransactionFilterResult::UseDefault
```

<a id="sym-75692"></a>

## FLiveLinkMultiUserModule::StartupModule

Plugins/Animation/LiveLink/Source/LiveLinkMultiUser/Private/LiveLinkMultiUserModule.cpp, строка 22 · function

```
void FLiveLinkMultiUserModule::StartupModule()
```

AST · строки 22–29

```
24 Если (IConcertSyncClientModule::IsAvailable())
26   Объявляет — IConcertClientTransactionBridge& TransactionBridge = IConcertSyncClientModule::Get().GetTransactionBridge();
27   Вызывает TransactionBridge.RegisterTransactionFilter( TEXT("LiveLinkTransactionFilter"), FOnFilterTransactionDelegate::CreateStatic(&LiveLinkMultiUserUtils::HandleTransactionFiltering))
```

<a id="sym-75693"></a>

## FLiveLinkMultiUserModule::ShutdownModule

Plugins/Animation/LiveLink/Source/LiveLinkMultiUser/Private/LiveLinkMultiUserModule.cpp, строка 31 · function

```
void FLiveLinkMultiUserModule::ShutdownModule()
```

AST · строки 31–38

```
33 Если (IConcertSyncClientModule::IsAvailable())
35   Объявляет — IConcertClientTransactionBridge& TransactionBridge = IConcertSyncClientModule::Get().GetTransactionBridge();
36   Вызывает TransactionBridge.UnregisterTransactionFilter( TEXT("LiveLinkTransactionFilter"))
```

<a id="sym-75694"></a>

## IMPLEMENT_MODULE

Plugins/Animation/LiveLink/Source/LiveLinkMultiUser/Private/LiveLinkMultiUserModule.cpp, строка 40 · prototype

```
IMPLEMENT_MODULE(FLiveLinkMultiUserModule,LiveLinkMultiUser)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-75695"></a>

## FLiveLinkMultiUserModule::StartupModule

Plugins/Animation/LiveLink/Source/LiveLinkMultiUser/Private/LiveLinkMultiUserModule.h, строка 15 · prototype

```
void FLiveLinkMultiUserModule::StartupModule()
```

[Разбор связанной реализации](symbols-0076.md#sym-75692)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-75696"></a>

## FLiveLinkMultiUserModule::ShutdownModule

Plugins/Animation/LiveLink/Source/LiveLinkMultiUser/Private/LiveLinkMultiUserModule.h, строка 16 · prototype

```
void FLiveLinkMultiUserModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0076.md#sym-75693)

<a id="sym-75697"></a>

## LLM_DEFINE_TAG

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/LiveLinkSequencerModule.cpp, строка 20 · prototype

```
LLM_DEFINE_TAG(LiveLink_LiveLinkSequencer)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-75698"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/LiveLinkSequencerModule.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(LogLiveLinkSequencer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-75699"></a>

## LiveLinkSequencerModuleUtils::InPluginContent

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/LiveLinkSequencerModule.cpp, строка 38 · function

```
FString LiveLinkSequencerModuleUtils::InPluginContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 38–42

```
40 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("LiveLink"))->GetContentDir();
41 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-75700"></a>

## FLiveLinkSequencerModule::GetStyleSet

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/LiveLinkSequencerModule.cpp, строка 53 · function

```
TSharedPtr<class ISlateStyle> FLiveLinkSequencerModule::GetStyleSet()
```

AST · строки 53–53

```
53 Возвращает StyleSet
```

<a id="sym-75701"></a>

## FLiveLinkSequencerModule::StartupModule

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/LiveLinkSequencerModule.cpp, строка 57 · function

```
void FLiveLinkSequencerModule::StartupModule()
```

AST · строки 57–86

```
59 Вызывает LLM_SCOPE_BYTAG(LiveLink_LiveLinkSequencer)
61 Объявляет — static FName LiveLinkSequencerStyle(TEXT("LiveLinkSequencerStyle"));
62 Записывает в StyleSet значение MakeShared<FSlateStyleSet>(LiveLinkSequencerStyle)
64 Если (FModuleManager::Get().IsModuleLoaded(TakeRecorderModuleName))
66   Вызывает RegisterTakeRecorderSourceMenuExtender()
69 Записывает в ModulesChangedHandle значение FModuleManager::Get().OnModulesChanged().AddRaw(this, &FLiveLinkSequencerModule::ModulesChangesCallback)
71 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
72 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
74 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
75 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
77 Вызывает StyleSet->Set("ClassIcon.TakeRecorderLiveLinkSource", new IMAGE_PLUGIN_BRUSH(TEXT("TakeRecorderLiveLinkSource_16x"), Icon16x16))
78 Вызывает StyleSet->Set("ClassThumbnail.TakeRecorderLiveLinkSource", new IMAGE_PLUGIN_BRUSH(TEXT("TakeRecorderLiveLinkSource_64x"), Icon64x64))
80 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
82 Объявляет — ISequencerModule& SequencerModule = FModuleManager::LoadModuleChecked<ISequencerModule>("Sequencer");
83 Записывает в CreateLiveLinkPropertyTrackEditorHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateStatic(&FLiveLinkPropertyTrackEditor::CreateTrackEditor))
85 Вызывает IModularFeatures::Get().RegisterModularFeature(MovieSceneTrackRecorderFactoryName, &LiveLinkControllerMapTrackRecorderFactory)
```

<a id="sym-75702"></a>

## FLiveLinkSequencerModule::ModulesChangesCallback

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/LiveLinkSequencerModule.cpp, строка 88 · function

```
void FLiveLinkSequencerModule::ModulesChangesCallback(FName ModuleName,EModuleChangeReason ReasonForChange)
```

AST · строки 88–94

```
90 Если (ReasonForChange == EModuleChangeReason::ModuleLoaded && ModuleName == TakeRecorderModuleName)
92   Вызывает RegisterTakeRecorderSourceMenuExtender()
```

<a id="sym-75703"></a>

## FLiveLinkSequencerModule::ShutdownModule

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/LiveLinkSequencerModule.cpp, строка 96 · function

```
void FLiveLinkSequencerModule::ShutdownModule()
```

AST · строки 96–111

```
98 Вызывает LLM_SCOPE_BYTAG(LiveLink_LiveLinkSequencer)
100 Вызывает UnregisterTakeRecorderSourceMenuExtender()
102 Вызывает FModuleManager::Get().OnModulesChanged().Remove(ModulesChangedHandle)
104 Объявляет — ISequencerModule* SequencerModule = FModuleManager::GetModulePtr<ISequencerModule>("Sequencer");
105 Если (SequencerModule != nullptr)
107   Вызывает SequencerModule->UnRegisterTrackEditor(CreateLiveLinkPropertyTrackEditorHandle)
110 Вызывает IModularFeatures::Get().UnregisterModularFeature(MovieSceneTrackRecorderFactoryName, &LiveLinkControllerMapTrackRecorderFactory)
```

<a id="sym-75704"></a>

## FLiveLinkSequencerModule::SupportsDynamicReloading

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/LiveLinkSequencerModule.cpp, строка 113 · function

```
bool FLiveLinkSequencerModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 113–116

```
115 Возвращает false
```

<a id="sym-75705"></a>

## FLiveLinkSequencerModule::RegisterTakeRecorderSourceMenuExtender

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/LiveLinkSequencerModule.cpp, строка 120 · function

```
void FLiveLinkSequencerModule::RegisterTakeRecorderSourceMenuExtender()
```

AST · строки 120–127

```
122 Если (FModuleManager::Get().IsModuleLoaded(TakeRecorderModuleName))
124   Объявляет — ITakeRecorderModule& TakeRecorderModule = FModuleManager::Get().LoadModuleChecked<ITakeRecorderModule>("TakeRecorder");
125   Записывает в SourcesMenuExtension значение TakeRecorderModule.RegisterSourcesMenuExtension(FOnExtendSourcesMenu::CreateStatic(ExtendSourcesMenu))
```

<a id="sym-75706"></a>

## FLiveLinkSequencerModule::UnregisterTakeRecorderSourceMenuExtender

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/LiveLinkSequencerModule.cpp, строка 129 · function

```
void FLiveLinkSequencerModule::UnregisterTakeRecorderSourceMenuExtender()
```

AST · строки 129–135

```
131 Если (ITakeRecorderModule* TakeRecorderModule = FModuleManager::Get().GetModulePtr<ITakeRecorderModule>("TakeRecorder"))
133   Вызывает TakeRecorderModule->UnregisterSourcesMenuExtension(SourcesMenuExtension)
```

<a id="sym-75707"></a>

## FLiveLinkSequencerModule::ExtendSourcesMenu

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/LiveLinkSequencerModule.cpp, строка 137 · function

```
void FLiveLinkSequencerModule::ExtendSourcesMenu(TSharedRef<FExtender> Extender,UTakeRecorderSources * Sources)
```

AST · строки 137–140

```
139 Вызывает Extender->AddMenuExtension("Sources", EExtensionHook::Before, nullptr, FMenuExtensionDelegate::CreateStatic(PopulateSourcesMenu, Sources))
```

<a id="sym-75708"></a>

## FLiveLinkSequencerModule::PopulateSourcesMenu

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/LiveLinkSequencerModule.cpp, строка 142 · function

```
void FLiveLinkSequencerModule::PopulateSourcesMenu(FMenuBuilder & MenuBuilder,UTakeRecorderSources * Sources)
```

AST · строки 142–154

```
144 Объявляет — FName ExtensionName = "LiveLinkSourceSubMenu";
146 Вызывает MenuBuilder.AddSubMenu( NSLOCTEXT("TakeRecorderSources", "LiveLinkList_Label", "From LiveLink"), NSLOCTEXT("TakeRecorderSources", "LiveLinkList_Tip", "Add a new recording source from a Live Link Subject"), FNewMenuDelegate::CreateStatic(PopulateLiveLinkSubMenu, Sources), FUIAction(), ExtensionName, EUserInterfaceActionType::Button )
```

<a id="sym-75709"></a>

## FLiveLinkSequencerModule::PopulateLiveLinkSubMenu

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/LiveLinkSequencerModule.cpp, строка 156 · function

```
void FLiveLinkSequencerModule::PopulateLiveLinkSubMenu(FMenuBuilder & MenuBuilder,UTakeRecorderSources * Sources)
```

AST · строки 156–178

```
158 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
159 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
161   Объявляет — ILiveLinkClient* LiveLinkClient = &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
163   Объявляет — const bool bIncludeDisabledSubjects = false;
164   Объявляет — const bool bIncludeVirtualSubjects = true;
165   Объявляет — TArray<FLiveLinkSubjectKey> Subjects = LiveLinkClient->GetSubjects(bIncludeDisabledSubjects, bIncludeVirtualSubjects);
166   Перебор — for (const FLiveLinkSubjectKey& SubjectKey : Subjects)
168     Вызывает MenuBuilder.AddMenuEntry(FText::FromName(SubjectKey.SubjectName) , FText() , FSlateIcon() , FExecuteAction::CreateLambda([Sources, SubjectKey] { AddLiveLinkSource(Sources, SubjectKey.SubjectName); }) )
```

<a id="sym-75710"></a>

## FLiveLinkSequencerModule::PopulateLiveLinkSubMenu::__anonf41f99140102

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/LiveLinkSequencerModule.cpp, строка 172 · function

```
FLiveLinkSequencerModule::PopulateLiveLinkSubMenu::__anonf41f99140102
```

Лямбда AST · строки 172–174

```
171 Захват лямбды — [Sources, SubjectKey]
173 Вызывает AddLiveLinkSource(Sources, SubjectKey.SubjectName)
```

<a id="sym-75711"></a>

## FLiveLinkSequencerModule::AddLiveLinkSource

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/LiveLinkSequencerModule.cpp, строка 180 · function

```
void FLiveLinkSequencerModule::AddLiveLinkSource(UTakeRecorderSources * Sources,const FName & SubjectName)
```

AST · строки 180–188

```
182 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddLiveLinkSource","Add Live Link Source"));
184 Вызывает Sources->Modify()
186 Объявляет — UTakeRecorderLiveLinkSource* NewSource = Sources->AddSource<UTakeRecorderLiveLinkSource>();
187 Записывает в NewSource->SubjectName значение SubjectName
```

<a id="sym-75712"></a>

## IMPLEMENT_MODULE

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/LiveLinkSequencerModule.cpp, строка 199 · prototype

```
IMPLEMENT_MODULE(FLiveLinkSequencerModule,LiveLinkSequencer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-75713"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/LiveLinkSequencerPrivate.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLiveLinkSequencer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-75714"></a>

## ULiveLinkSequencerSettings::GetCategoryName

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/LiveLinkSequencerSettings.cpp, строка 7 · function

```
FName ULiveLinkSequencerSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает TEXT("Plugins")
```

<a id="sym-75715"></a>

## ULiveLinkSequencerSettings::GetSectionText

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/LiveLinkSequencerSettings.cpp, строка 13 · function

```
FText ULiveLinkSequencerSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "LiveLinkSequenceEditorSettings", "LiveLinkSequenceEditorSettingsSection", "Live Link Sequence Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает NSLOCTEXT("LiveLinkSequenceEditorSettings", "LiveLinkSequenceEditorSettingsSection", "Live Link Sequence Editor")
```

<a id="sym-75716"></a>

## ULiveLinkSequencerSettings::GetSectionName

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/LiveLinkSequencerSettings.cpp, строка 18 · function

```
FName ULiveLinkSequencerSettings::GetSectionName() const
```

Возвращает результат TEXT с аргументами "Live Link Sequence Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает TEXT("Live Link Sequence Editor")
```

<a id="sym-75717"></a>

## FLiveLinkSection::FLiveLinkSection

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.cpp, строка 25 · function

```
FLiveLinkSection::FLiveLinkSection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 25–28

```
26 Инициализирует — : FSequencerSection(InSection), WeakSequencer(InSequencer)
27 Пустое тело функции.
```

<a id="sym-75718"></a>

## FLiveLinkSection::BuildSectionContextMenu

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.cpp, строка 32 · prototype

```
void FLiveLinkSection::BuildSectionContextMenu(FMenuBuilder & MenuBuilder,const FGuid & InObjectBinding)
```

[Разбор связанной реализации](symbols-0076.md#sym-75720)

<a id="sym-75719"></a>

## FLiveLinkSection::RequestDeleteKeyArea

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.cpp, строка 33 · prototype

```
bool FLiveLinkSection::RequestDeleteKeyArea(const TArray<FName> & KeyAreaNamePath)
```

[Разбор связанной реализации](symbols-0076.md#sym-75725)

<a id="sym-75720"></a>

## FLiveLinkSection::BuildSectionContextMenu

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.cpp, строка 44 · function

```
void FLiveLinkSection::BuildSectionContextMenu(FMenuBuilder & MenuBuilder,const FGuid & InObjectBinding)
```

AST · строки 44–124

```
46 Объявляет — auto MakeUIAction = [this](int32 Index) { return FUIAction( FExecuteAction::CreateLambda([this, Index] { const TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin(); if (!SequencerPtr.IsValid()) { return; } UMovieSceneLiveLinkSection* LiveLinkSection = CastChecked<UMovieSceneLiveLinkSection>(WeakSection.Get()); FScopedTransaction Transaction(LOCTEXT("SetLiveLinkActiveChannelsTransaction", "Set Live LinkActive Channels")); LiveLinkSection->Modify(); TArray<bool> ChannelMask = LiveLinkSection->ChannelMask; ChannelMask[Index] = !ChannelMask[Index]; LiveLinkSection->SetMask(ChannelMask); SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this, Index] { UMovieSceneLiveLinkSection* LiveLinkSection = CastChecked<UMovieSceneLiveLinkSection>(WeakSection.Get()); TArray<bool> ChannelMask = LiveLinkSection->ChannelMask; if (ChannelMask[Index]) { return ECheckBoxState::Checked; } else { return ECheckBoxState::Unchecked; } }) ); };
85 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("LiveLinkChannelsText", "Active Live Link Channels"))
87 Объявляет — UMovieSceneLiveLinkSection* LiveLinkSection = CastChecked<UMovieSceneLiveLinkSection>(WeakSection.Get());
89 Объявляет — TArray<FMovieSceneChannelMetaData> AllMetaData;
90 Перебор — for (const FMovieSceneChannelEntry& Entry : LiveLinkSection->GetChannelProxy().GetAllEntries())
92   Объявляет — TArrayView<const FMovieSceneChannelMetaData> EntryMetaData = Entry.GetMetaData();
93   Вызывает AllMetaData.Reserve(AllMetaData.Num() + EntryMetaData.Num())
94   Перебор — for (const FMovieSceneChannelMetaData& MetaData : EntryMetaData)
96     Вызывает AllMetaData.Add(MetaData)
101 Объявляет — auto SortPredicate = [](FMovieSceneChannelMetaData& A, FMovieSceneChannelMetaData& B) { if (A.SortOrder == B.SortOrder) { return A.Name.Compare(B.Name) < 0; } return A.SortOrder < B.SortOrder; };
110 Вызывает Algo::Sort(AllMetaData, SortPredicate)
112 Цикл — for (int32 Index = 0; Index < AllMetaData.Num(); ++Index)
114   Объявляет — const FText Name = FText::FromName(AllMetaData[Index].Name);
115   Объявляет — const FText Text = FText::Format(LOCTEXT("LiveLinkChannelEnable", "{0}"), Name);
116   Объявляет — const FText TooltipText = FText::Format(LOCTEXT("LiveLinkChannelEnableTooltip", "Toggle {0}"), Name);
118   Вызывает MenuBuilder.AddMenuEntry( Text, TooltipText, FSlateIcon(), MakeUIAction(Index), NAME_None, EUserInterfaceActionType::ToggleButton)
123 Вызывает MenuBuilder.EndSection()
```

<a id="sym-75721"></a>

## FLiveLinkSection::BuildSectionContextMenu::__anon3f4e37be0102

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.cpp, строка 47 · function

```
FLiveLinkSection::BuildSectionContextMenu::__anon3f4e37be0102(int32 Index)
```

Лямбда AST · строки 47–83

```
46 Захват лямбды — [this]
48 Возвращает FUIAction( FExecuteAction::CreateLambda([this, Index] { const TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin(); if (!SequencerPtr.IsValid()) { return; } UMovieSceneLiveLinkSection* LiveLinkSection = CastChecked<UMovieSceneLiveLinkSection>(WeakSection.Get()); FScopedTransaction Transaction(LOCTEXT("SetLiveLinkActiveChannelsTransaction", "Set Live LinkActive Channels")); LiveLinkSection->Modify(); TArray<bool> ChannelMask = LiveLinkSection->ChannelMask; ChannelMask[Index] = !ChannelMask[Index]; LiveLinkSection->SetMask(ChannelMask); SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this, Index] { UMovieSceneLiveLinkSection* LiveLinkSection = CastChecked<UMovieSceneLiveLinkSection>(WeakSection.Get()); TArray<bool> ChannelMask = LiveLinkSection->ChannelMask; if (ChannelMask[Index]) { return ECheckBoxState::Checked; } else { return ECheckBoxState::Unchecked; } }) )
```

<a id="sym-75722"></a>

## FLiveLinkSection::BuildSectionContextMenu::__anon3f4e37be0102::__anon3f4e37be0202

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.cpp, строка 50 · function

```
FLiveLinkSection::BuildSectionContextMenu::__anon3f4e37be0102::__anon3f4e37be0202
```

Лямбда AST · строки 50–66

```
49 Захват лямбды — [this, Index]
51 Объявляет — const TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin();
52 Если (!SequencerPtr.IsValid())
54   Завершает вызов без значения
57 Объявляет — UMovieSceneLiveLinkSection* LiveLinkSection = CastChecked<UMovieSceneLiveLinkSection>(WeakSection.Get());
59 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetLiveLinkActiveChannelsTransaction", "Set Live LinkActive Channels"));
60 Вызывает LiveLinkSection->Modify()
61 Объявляет — TArray<bool> ChannelMask = LiveLinkSection->ChannelMask;
62 Записывает в ChannelMask[Index] значение !ChannelMask[Index]
63 Вызывает LiveLinkSection->SetMask(ChannelMask)
65 Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-75723"></a>

## FLiveLinkSection::BuildSectionContextMenu::__anon3f4e37be0102::__anon3f4e37be0302

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.cpp, строка 69 · function

```
FLiveLinkSection::BuildSectionContextMenu::__anon3f4e37be0102::__anon3f4e37be0302
```

Лямбда AST · строки 69–81

```
68 Захват лямбды — [this, Index]
70 Объявляет — UMovieSceneLiveLinkSection* LiveLinkSection = CastChecked<UMovieSceneLiveLinkSection>(WeakSection.Get());
72 Объявляет — TArray<bool> ChannelMask = LiveLinkSection->ChannelMask;
73 Если (ChannelMask[Index])
75   Возвращает ECheckBoxState::Checked
77 Иначе
79   Возвращает ECheckBoxState::Unchecked
```

<a id="sym-75724"></a>

## FLiveLinkSection::BuildSectionContextMenu::__anon3f4e37be0402

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.cpp, строка 102 · function

```
FLiveLinkSection::BuildSectionContextMenu::__anon3f4e37be0402(FMovieSceneChannelMetaData& A, FMovieSceneChannelMetaData& B)
```

Лямбда AST · строки 102–108

```
101 Захват лямбды — []
103 Если (A.SortOrder == B.SortOrder)
105   Возвращает A.Name.Compare(B.Name) < 0
107 Возвращает A.SortOrder < B.SortOrder
```

<a id="sym-75725"></a>

## FLiveLinkSection::RequestDeleteKeyArea

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.cpp, строка 126 · function

```
bool FLiveLinkSection::RequestDeleteKeyArea(const TArray<FName> & KeyAreaNamePaths)
```

AST · строки 126–176

```
128 Если (KeyAreaNamePaths.Num() > 0)
130   Объявляет — UMovieSceneLiveLinkSection* LiveLinkSection = CastChecked<UMovieSceneLiveLinkSection>(WeakSection.Get());
131   Объявляет — TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin();
132   Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteLiveLinkChannel", "Delete Live Link channel"));
133   Если (LiveLinkSection->TryModify())
136     Объявляет — TArray<FMovieSceneChannelMetaData> AllMetaData;
137     Перебор — for (const FMovieSceneChannelEntry& Entry : LiveLinkSection->GetChannelProxy().GetAllEntries())
139       Объявляет — TArrayView<const FMovieSceneChannelMetaData> EntryMetaData = Entry.GetMetaData();
140       Вызывает AllMetaData.Reserve(AllMetaData.Num() + EntryMetaData.Num())
141       Перебор — for (const FMovieSceneChannelMetaData& MetaData : EntryMetaData)
143         Вызывает AllMetaData.Add(MetaData)
148     Объявляет — auto SortPredicate = [](FMovieSceneChannelMetaData& A, FMovieSceneChannelMetaData& B) { if (A.SortOrder == B.SortOrder) { return A.Name.Compare(B.Name) < 0; } return A.SortOrder < B.SortOrder; };
157     Вызывает Algo::Sort(AllMetaData, SortPredicate)
160     Объявляет — TArray<bool> ChannelMask = LiveLinkSection->ChannelMask;
161     Перебор — for (FName KeyAreaName : KeyAreaNamePaths)
163       Объявляет — const int32 ChannelIndex = AllMetaData.IndexOfByPredicate([KeyAreaName](const FMovieSceneChannelMetaData& Other) { return Other.Name == KeyAreaName; });
164       Если (ChannelIndex != INDEX_NONE && LiveLinkSection->ChannelMask.IsValidIndex(ChannelIndex))
166         Записывает в ChannelMask[ChannelIndex] значение false
170     Вызывает LiveLinkSection->SetMask(ChannelMask)
171     Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
172     Возвращает true
175 Возвращает false
```

<a id="sym-75726"></a>

## FLiveLinkSection::RequestDeleteKeyArea::__anon3f4e37be0502

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.cpp, строка 149 · function

```
FLiveLinkSection::RequestDeleteKeyArea::__anon3f4e37be0502(FMovieSceneChannelMetaData& A, FMovieSceneChannelMetaData& B)
```

Лямбда AST · строки 149–155

```
148 Захват лямбды — []
150 Если (A.SortOrder == B.SortOrder)
152   Возвращает A.Name.Compare(B.Name) < 0
154 Возвращает A.SortOrder < B.SortOrder
```

<a id="sym-75727"></a>

## FLiveLinkSection::RequestDeleteKeyArea::__anon3f4e37be0602

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.cpp, строка 163 · function

```
FLiveLinkSection::RequestDeleteKeyArea::__anon3f4e37be0602(const FMovieSceneChannelMetaData& Other)
```

Лямбда AST · строки 163–163

```
163 Захват лямбды — [KeyAreaName]
163 Возвращает Other.Name == KeyAreaName
```

<a id="sym-75728"></a>

## FLiveLinkPropertyTrackEditor::CreateTrackEditor

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.cpp, строка 183 · function

```
TSharedRef<ISequencerTrackEditor> FLiveLinkPropertyTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 183–186

```
185 Возвращает MakeShareable(new FLiveLinkPropertyTrackEditor(InSequencer))
```

<a id="sym-75729"></a>

## FLiveLinkPropertyTrackEditor::GetDisplayName

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.cpp, строка 188 · function

```
FText FLiveLinkPropertyTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "LiveLinkPropertyTrackEditor_DisplayName", "Live Link". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает LOCTEXT("LiveLinkPropertyTrackEditor_DisplayName", "Live Link")
```

<a id="sym-75730"></a>

## FLiveLinkPropertyTrackEditor::BuildTrackContextMenu

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.cpp, строка 193 · function

```
void FLiveLinkPropertyTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

AST · строки 193–196

```
194 Пустое тело функции.
```

<a id="sym-75731"></a>

## FLiveLinkPropertyTrackEditor::BuildAddTrackMenu

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.cpp, строка 201 · function

```
void FLiveLinkPropertyTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 201–212

```
203 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddLiveLinkTrack", "Live Link Track"), LOCTEXT("AddLiveLinkTrackTooltip", "Adds a new track that exposes Live Link Sources."), FSlateIconFinder::FindIconForClass(ULiveLinkComponent::StaticClass()), FUIAction( FExecuteAction::CreateRaw(this, &FLiveLinkPropertyTrackEditor::HandleAddLiveLinkTrackMenuEntryExecute), FCanExecuteAction::CreateRaw(this, &FLiveLinkPropertyTrackEditor::HandleAddLiveLinkTrackMenuEntryCanExecute) ) )
```

<a id="sym-75732"></a>

## FLiveLinkPropertyTrackEditor::MakeSectionInterface

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.cpp, строка 214 · function

```
TSharedRef<ISequencerSection> FLiveLinkPropertyTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 214–218

```
216 Вызывает check(SupportsType(SectionObject.GetOuter()->GetClass()))
217 Возвращает MakeShared<FLiveLinkSection>(SectionObject, GetSequencer())
```

<a id="sym-75733"></a>

## FLiveLinkPropertyTrackEditor::SupportsSequence

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.cpp, строка 220 · function

```
bool FLiveLinkPropertyTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 220–230

```
222 Объявляет — ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UMovieSceneLiveLinkTrack::StaticClass()) : ETrackSupport::Default;
224 Если (TrackSupported == ETrackSupport::NotSupported)
226   Возвращает false
229 Возвращает (InSequence && InSequence->IsA(ULevelSequence::StaticClass())) || TrackSupported == ETrackSupport::Supported
```

<a id="sym-75734"></a>

## FLiveLinkPropertyTrackEditor::SupportsType

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.cpp, строка 232 · function

```
bool FLiveLinkPropertyTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 232–235

```
234 Возвращает (Type == UMovieSceneLiveLinkTrack::StaticClass())
```

<a id="sym-75735"></a>

## FLiveLinkPropertyTrackEditor::GetIconBrush

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.cpp, строка 237 · function

```
const FSlateBrush * FLiveLinkPropertyTrackEditor::GetIconBrush() const
```

AST · строки 237–240

```
239 Возвращает FSlateIconFinder::FindIconForClass(ULiveLinkComponent::StaticClass()).GetIcon()
```

<a id="sym-75736"></a>

## FLiveLinkPropertyTrackEditor::HandleAddLiveLinkTrackMenuEntryExecute

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.cpp, строка 246 · function

```
void FLiveLinkPropertyTrackEditor::HandleAddLiveLinkTrackMenuEntryExecute()
```

AST · строки 246–274

```
248 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
249 Если (FocusedMovieScene == nullptr)
251   Завершает вызов без значения
254 Если (FocusedMovieScene->IsReadOnly())
256   Завершает вызов без значения
259 Объявляет — UMovieSceneTrack* Track = FocusedMovieScene->FindTrack<UMovieSceneLiveLinkTrack>();
260 Если (!Track)
262   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("Sequencer", "AddLiveLinkTrack_Transaction", "Add Live Link Track"));
263   Вызывает FocusedMovieScene->Modify()
264   Объявляет — UMovieSceneLiveLinkTrack* NewTrack = FocusedMovieScene->AddTrack<UMovieSceneLiveLinkTrack>();
265   Вызывает ensure(NewTrack)
267   Вызывает NewTrack->SetDisplayName(LOCTEXT("LiveLinkTrackName", "Live Link"))
269   Если (GetSequencer().IsValid())
271     Вызывает GetSequencer()->OnAddTrack(NewTrack, FGuid())
```

<a id="sym-75737"></a>

## FLiveLinkPropertyTrackEditor::HandleAddLiveLinkTrackMenuEntryCanExecute

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.cpp, строка 276 · function

```
bool FLiveLinkPropertyTrackEditor::HandleAddLiveLinkTrackMenuEntryCanExecute() const
```

AST · строки 276–280

```
278 Объявляет — UMovieScene* FocusedMovieScene = GetFocusedMovieScene();
279 Возвращает ((FocusedMovieScene != nullptr) && (FocusedMovieScene->FindTrack<UMovieSceneLiveLinkTrack>() == nullptr))
```

<a id="sym-75738"></a>

## FLiveLinkPropertyTrackEditor::FLiveLinkPropertyTrackEditor

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.h, строка 16 · function

```
FLiveLinkPropertyTrackEditor::FLiveLinkPropertyTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 16–19

```
17 Инициализирует — : FKeyframeTrackEditor<UMovieSceneLiveLinkTrack>(InSequencer)
18 Пустое тело функции.
```

<a id="sym-75739"></a>

## FLiveLinkPropertyTrackEditor::CreateTrackEditor

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.h, строка 27 · prototype

```
TSharedRef<ISequencerTrackEditor> FLiveLinkPropertyTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-0076.md#sym-75728)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer

@param OwningSequencer The sequencer instance to be used by this tool
@return The new instance of this class
```

<a id="sym-75740"></a>

## FLiveLinkPropertyTrackEditor::GetDisplayName

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.h, строка 32 · prototype

```
FText FLiveLinkPropertyTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75729)

Комментарий исходника

```
ISequencerTrackEditor interface
```

<a id="sym-75741"></a>

## FLiveLinkPropertyTrackEditor::MakeSectionInterface

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.h, строка 34 · prototype

```
TSharedRef<ISequencerSection> FLiveLinkPropertyTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0076.md#sym-75732)

<a id="sym-75742"></a>

## FLiveLinkPropertyTrackEditor::BuildAddTrackMenu

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.h, строка 36 · prototype

```
void FLiveLinkPropertyTrackEditor::BuildAddTrackMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0076.md#sym-75731)

<a id="sym-75743"></a>

## FLiveLinkPropertyTrackEditor::SupportsSequence

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.h, строка 37 · prototype

```
bool FLiveLinkPropertyTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75733)

<a id="sym-75744"></a>

## FLiveLinkPropertyTrackEditor::SupportsType

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.h, строка 38 · prototype

```
bool FLiveLinkPropertyTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75734)

<a id="sym-75745"></a>

## FLiveLinkPropertyTrackEditor::BuildTrackContextMenu

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.h, строка 39 · prototype

```
void FLiveLinkPropertyTrackEditor::BuildTrackContextMenu(FMenuBuilder & MenuBuilder,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0076.md#sym-75730)

<a id="sym-75746"></a>

## FLiveLinkPropertyTrackEditor::GetIconBrush

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.h, строка 40 · prototype

```
const FSlateBrush * FLiveLinkPropertyTrackEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75735)

<a id="sym-75747"></a>

## FLiveLinkPropertyTrackEditor::HandleAddLiveLinkTrackMenuEntryExecute

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.h, строка 45 · prototype

```
void FLiveLinkPropertyTrackEditor::HandleAddLiveLinkTrackMenuEntryExecute()
```

[Разбор связанной реализации](symbols-0076.md#sym-75736)

Комментарий исходника

```
Callback for executing the "Add Live Link" menu entry.
```

<a id="sym-75748"></a>

## FLiveLinkPropertyTrackEditor::HandleAddLiveLinkTrackMenuEntryCanExecute

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/Sequencer/LiveLinkPropertyTrackEditor.h, строка 46 · prototype

```
bool FLiveLinkPropertyTrackEditor::HandleAddLiveLinkTrackMenuEntryCanExecute() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75737)

<a id="sym-75749"></a>

## FMovieSceneLiveLinkControllerMapTrackRecorderFactory::CanRecordProperty

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/SequencerRecorderSections/MovieSceneLiveLinkControllerMapTrackRecorder.cpp, строка 14 · function

```
bool FMovieSceneLiveLinkControllerMapTrackRecorderFactory::CanRecordProperty(UObject * InObjectToRecord,class FProperty * InPropertyToRecord) const
```

AST · строки 14–22

```
17 Если ((InObjectToRecord->GetClass() == ULiveLinkComponentController::StaticClass()) && (InPropertyToRecord->GetFName() == GET_MEMBER_NAME_CHECKED(ULiveLinkComponentController, ControllerMap)))
19   Возвращает true
21 Возвращает false
```

<a id="sym-75750"></a>

## FMovieSceneLiveLinkControllerMapTrackRecorderFactory::CreateTrackRecorderForObject

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/SequencerRecorderSections/MovieSceneLiveLinkControllerMapTrackRecorder.cpp, строка 24 · function

```
UMovieSceneTrackRecorder * FMovieSceneLiveLinkControllerMapTrackRecorderFactory::CreateTrackRecorderForObject() const
```

AST · строки 24–27

```
26 Возвращает NewObject<UMovieSceneLiveLinkControllerMapTrackRecorder>()
```

<a id="sym-75751"></a>

## UMovieSceneLiveLinkControllerMapTrackRecorder::GetRecorderClassForLiveLinkController

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/SequencerRecorderSections/MovieSceneLiveLinkControllerMapTrackRecorder.cpp, строка 29 · function

```
TSubclassOf<UMovieSceneLiveLinkControllerTrackRecorder> UMovieSceneLiveLinkControllerMapTrackRecorder::GetRecorderClassForLiveLinkController(const TSubclassOf<ULiveLinkControllerBase> ControllerClass)
```

AST · строки 29–56

```
32 Объявляет — const TSubclassOf<UMovieSceneLiveLinkControllerTrackRecorder>* DefaultTrackRecorderClass = GetDefault<ULiveLinkSequencerSettings>()->DefaultTrackRecordersForController.Find(ControllerClass);
33 Если (DefaultTrackRecorderClass != nullptr && DefaultTrackRecorderClass->Get() != nullptr)
36   Если ((*DefaultTrackRecorderClass)->GetDefaultObject<UMovieSceneLiveLinkControllerTrackRecorder>()->IsLiveLinkControllerSupported(ControllerClass))
38     Возвращает *DefaultTrackRecorderClass
43 Цикл — for (TObjectIterator<UClass> Itt; Itt; ++Itt)
45   Если (Itt->IsChildOf(UMovieSceneLiveLinkControllerTrackRecorder::StaticClass()) && !Itt->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated))
47     Если (Itt->GetDefaultObject<UMovieSceneLiveLinkControllerTrackRecorder>()->IsLiveLinkControllerSupported(ControllerClass))
49       Возвращает TSubclassOf<UMovieSceneLiveLinkControllerTrackRecorder>(*Itt)
55 Возвращает nullptr
```

<a id="sym-75752"></a>

## UMovieSceneLiveLinkControllerMapTrackRecorder::CreateTrackImpl

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/SequencerRecorderSections/MovieSceneLiveLinkControllerMapTrackRecorder.cpp, строка 58 · function

```
void UMovieSceneLiveLinkControllerMapTrackRecorder::CreateTrackImpl()
```

AST · строки 58–82

```
61 Если (ULiveLinkComponentController* LiveLinkComponent = Cast<ULiveLinkComponentController>(ObjectToRecord.Get()))
63   Перебор — for (TPair<TSubclassOf<ULiveLinkRole>, TObjectPtr<ULiveLinkControllerBase>>& ControllerPair : LiveLinkComponent->ControllerMap)
65     Если (ULiveLinkControllerBase* Controller = ControllerPair.Value)
68       Объявляет — TSubclassOf<UMovieSceneLiveLinkControllerTrackRecorder> TrackRecorderClass = GetRecorderClassForLiveLinkController(Controller->GetClass());
70       Если (TrackRecorderClass)
72         Объявляет — const EObjectFlags RecorderObjectFlags = GetMaskedFlags(RF_Public | RF_Transactional);
73         Объявляет — UMovieSceneLiveLinkControllerTrackRecorder* NewTrackRecorder = NewObject<UMovieSceneLiveLinkControllerTrackRecorder>(this, TrackRecorderClass, NAME_None, RecorderObjectFlags);
74         Вызывает NewTrackRecorder->SetLiveLinkController(Controller)
75         Вызывает NewTrackRecorder->CreateTrack(OwningTakeRecorderSource, ObjectToRecord.Get(), MovieScene.Get(), Settings.Get(), ObjectGuid)
77         Вызывает ControllerRecorders.Add(NewTrackRecorder)
```

<a id="sym-75753"></a>

## UMovieSceneLiveLinkControllerMapTrackRecorder::SetSectionStartTimecodeImpl

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/SequencerRecorderSections/MovieSceneLiveLinkControllerMapTrackRecorder.cpp, строка 84 · function

```
void UMovieSceneLiveLinkControllerMapTrackRecorder::SetSectionStartTimecodeImpl(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame)
```

AST · строки 84–90

```
86 Перебор — for (UMovieSceneLiveLinkControllerTrackRecorder* ControllerRecorder : ControllerRecorders)
88   Вызывает ControllerRecorder->SetSectionStartTimecode(InSectionStartTimecode, InSectionFirstFrame)
```

<a id="sym-75754"></a>

## UMovieSceneLiveLinkControllerMapTrackRecorder::RecordSampleImpl

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/SequencerRecorderSections/MovieSceneLiveLinkControllerMapTrackRecorder.cpp, строка 92 · function

```
void UMovieSceneLiveLinkControllerMapTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentTime)
```

AST · строки 92–98

```
94 Перебор — for (UMovieSceneLiveLinkControllerTrackRecorder* ControllerRecorder : ControllerRecorders)
96   Вызывает ControllerRecorder->RecordSample(CurrentTime)
```

<a id="sym-75755"></a>

## UMovieSceneLiveLinkControllerMapTrackRecorder::StopRecordingImpl

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/SequencerRecorderSections/MovieSceneLiveLinkControllerMapTrackRecorder.cpp, строка 100 · function

```
void UMovieSceneLiveLinkControllerMapTrackRecorder::StopRecordingImpl()
```

AST · строки 100–106

```
102 Перебор — for (UMovieSceneLiveLinkControllerTrackRecorder* ControllerRecorder : ControllerRecorders)
104   Вызывает ControllerRecorder->StopRecording()
```

<a id="sym-75756"></a>

## UMovieSceneLiveLinkControllerMapTrackRecorder::FinalizeTrackImpl

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/SequencerRecorderSections/MovieSceneLiveLinkControllerMapTrackRecorder.cpp, строка 108 · function

```
void UMovieSceneLiveLinkControllerMapTrackRecorder::FinalizeTrackImpl()
```

AST · строки 108–114

```
110 Перебор — for (UMovieSceneLiveLinkControllerTrackRecorder* ControllerRecorder : ControllerRecorders)
112   Вызывает ControllerRecorder->FinalizeTrack()
```

<a id="sym-75757"></a>

## AlwaysRecordLiveLinkTimecodeSinkFunction

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/SequencerRecorderSections/MovieSceneLiveLinkTrackRecorder.cpp, строка 31 · function

```
void AlwaysRecordLiveLinkTimecodeSinkFunction()
```

AST · строки 31–41

```
33 Объявляет — static int32 CachedAlwaysRecordLiveLinkTimecode = 0;
34 Объявляет — int32 AlwaysRecordLiveLinkTimecode = CVarSequencerAlwaysUseRecordLiveLinkTimecode.GetValueOnGameThread();
36 Если (AlwaysRecordLiveLinkTimecode != CachedAlwaysRecordLiveLinkTimecode)
38   Записывает в CachedAlwaysRecordLiveLinkTimecode значение AlwaysRecordLiveLinkTimecode
39   Вызывает UE_LOGF(LogLiveLinkSequencer, Warning, "Sequencer.AlwaysRecordLiveLinkTimecode is no longer in use, please set the Always Use Timecode value on the Live Link Source.")
```

<a id="sym-75758"></a>

## CVarAlwaysRecoredLiveLinkSink

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/SequencerRecorderSections/MovieSceneLiveLinkTrackRecorder.cpp, строка 43 · prototype

```
FAutoConsoleVariableSink CVarAlwaysRecoredLiveLinkSink(FConsoleCommandDelegate::CreateStatic (& AlwaysRecordLiveLinkTimecodeSinkFunction))
```

Реализация для этой записи пока не установлена.

<a id="sym-75759"></a>

## UMovieSceneLiveLinkTrackRecorder::CreateTrack

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/SequencerRecorderSections/MovieSceneLiveLinkTrackRecorder.cpp, строка 45 · function

```
void UMovieSceneLiveLinkTrackRecorder::CreateTrack(UMovieScene * InMovieScene,const FName & InSubjectName,bool bInSaveSubjectSettings,bool bInAlwaysUseTimecode,bool bInDiscardSamplesBeforeStart,UMovieSceneTrackRecorderSettings * InSettingsObject)
```

AST · строки 45–55

```
47 Записывает в MovieScene значение InMovieScene
48 Записывает в SubjectName значение InSubjectName
49 Записывает в bSaveSubjectSettings значение bInSaveSubjectSettings
50 Записывает в bUseSourceTimecode значение bInAlwaysUseTimecode
51 Записывает в bDiscardSamplesBeforeStart значение bInDiscardSamplesBeforeStart
52 Записывает в bRecordTimecode значение GetDefault<UTakeRecorderProjectSettings>()->Settings.bRecordTimecode
54 Вызывает CreateTracks()
```

<a id="sym-75760"></a>

## UMovieSceneLiveLinkTrackRecorder::DoesLiveLinkTrackExist

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/SequencerRecorderSections/MovieSceneLiveLinkTrackRecorder.cpp, строка 57 · function

```
UMovieSceneLiveLinkTrack * UMovieSceneLiveLinkTrackRecorder::DoesLiveLinkTrackExist(const FName & TrackName,const TSubclassOf<ULiveLinkRole> & InTrackRole)
```

AST · строки 57–71

```
59 Перебор — for (UMovieSceneTrack* Track : MovieScene->GetTracks())
61   Если (Track->IsA(UMovieSceneLiveLinkTrack::StaticClass()))
63     Объявляет — UMovieSceneLiveLinkTrack* TestLiveLinkTrack = CastChecked<UMovieSceneLiveLinkTrack>(Track);
64     Если (TestLiveLinkTrack && TestLiveLinkTrack->GetPropertyName() == TrackName && TestLiveLinkTrack->GetTrackRole() == InTrackRole)
66       Возвращает TestLiveLinkTrack
70 Возвращает nullptr
```

<a id="sym-75761"></a>

## UMovieSceneLiveLinkTrackRecorder::CreateTracks

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/SequencerRecorderSections/MovieSceneLiveLinkTrackRecorder.cpp, строка 74 · function

```
void UMovieSceneLiveLinkTrackRecorder::CreateTracks()
```

AST · строки 74–174

```
76 Записывает в LiveLinkTrack значение nullptr
77 Вызывает MovieSceneSection.Reset()
79 Вызывает FramesToProcess.Empty()
80 Вызывает RecordedTimes.Empty()
82 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
83 Объявляет — ILiveLinkClient* LiveLinkClient = &ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
84 Объявляет — FText Error;
86 Если (LiveLinkClient == nullptr)
88   Вызывает UE_LOGF(LogLiveLinkSequencer, Warning, "Error: Could not create live link track. LiveLink module is not available.")
89   Завершает вызов без значения
92 Если (SubjectName == NAME_None)
94   Вызывает UE_LOGF(LogLiveLinkSequencer, Warning, "Error: Could not create live link track. Desired subject name is empty.")
95   Завершает вызов без значения
99 Объявляет — const bool bIncludeDisabledSubjects = false;
100 Объявляет — const bool bIncludeVirtualSubjects = true;
101 Объявляет — TArray<FLiveLinkSubjectKey> EnabledSubjects = LiveLinkClient->GetSubjects(bIncludeDisabledSubjects, bIncludeVirtualSubjects);
102 Объявляет — const FLiveLinkSubjectKey* DesiredSubjectKey = EnabledSubjects.FindByPredicate([this](const FLiveLinkSubjectKey& InOther) { return SubjectName == InOther.SubjectName; });
103 Если (DesiredSubjectKey == nullptr)
105   Вызывает UE_LOGF(LogLiveLinkSequencer, Warning, "Error: Could not create live link track. Could not find an enabled subject with subject name '%ls'.", *SubjectName.ToString())
106   Завершает вызов без значения
110 Записывает в bIsVirtualSubject значение LiveLinkClient->IsVirtualSubject(*DesiredSubjectKey)
112 Объявляет — TSharedPtr<FLiveLinkStaticDataStruct> StaticData = MakeShared<FLiveLinkStaticDataStruct>();
113 Объявляет — const bool bRegistered = LiveLinkClient->RegisterForSubjectFrames(SubjectName , FOnLiveLinkSubjectStaticDataAdded::FDelegate::CreateUObject(this, &UMovieSceneLiveLinkTrackRecorder::OnStaticDataReceived) , FOnLiveLinkSubjectFrameDataAdded::FDelegate::CreateUObject(this, &UMovieSceneLiveLinkTrackRecorder::OnFrameDataReceived) , OnStaticDataReceivedHandle , OnFrameDataReceivedHandle , SubjectRole , StaticData.Get());
121 Если (bRegistered && StaticData->IsValid())
123   Записывает в LiveLinkTrack значение DoesLiveLinkTrackExist(SubjectName, SubjectRole)
124   Если (!LiveLinkTrack.IsValid())
126     Записывает в LiveLinkTrack значение MovieScene->AddTrack<UMovieSceneLiveLinkTrack>()
127     Вызывает LiveLinkTrack->SetTrackRole(SubjectRole)
129   Иначе
131     Вызывает LiveLinkTrack->RemoveAllAnimationData()
134   Вызывает LiveLinkTrack->SetPropertyNameAndPath(SubjectName, SubjectName.ToString())
136   Записывает в MovieSceneSection значение Cast<UMovieSceneLiveLinkSection>(LiveLinkTrack->CreateNewSection())
137   Если (MovieSceneSection != nullptr)
139     Вызывает MovieSceneSection->SetIsActive(false)
140     Вызывает LiveLinkTrack->AddSection(*MovieSceneSection)
142     Объявляет — FLiveLinkSubjectPreset SubjectPreset;
143     Если (bSaveSubjectSettings)
145       Записывает в SubjectPreset значение LiveLinkClient->GetSubjectPreset(*DesiredSubjectKey, MovieSceneSection.Get())
149       Записывает в SubjectPreset.VirtualSubject значение nullptr
151     Иначе
154       Вызывает SubjectPreset.Key.Source.Invalidate()
155       Записывает в SubjectPreset.Key.SubjectName значение SubjectName
156       Записывает в SubjectPreset.Role значение SubjectRole
157       Записывает в SubjectPreset.bEnabled значение true
161     Вызывает MovieSceneSection->Initialize(SubjectPreset, StaticData)
163     Вызывает MovieSceneSection->CreateChannelProxy()
165   Иначе
167     Вызывает UE_LOGF(LogLiveLinkSequencer, Warning, "Error Creating LiveLink MovieScene Section for subject '%ls' with role '%ls", *SubjectName.ToString(), *SubjectRole->GetFName().ToString())
170 Иначе
172   Вызывает UE_LOGF(LogLiveLinkSequencer, Warning, "Error: Could not register to SubjectName '%ls' from LiveLink client.", *(SubjectName.ToString()))
```

<a id="sym-75762"></a>

## UMovieSceneLiveLinkTrackRecorder::CreateTracks::__anon74a051140102

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/SequencerRecorderSections/MovieSceneLiveLinkTrackRecorder.cpp, строка 102 · function

```
UMovieSceneLiveLinkTrackRecorder::CreateTracks::__anon74a051140102(const FLiveLinkSubjectKey& InOther)
```

Лямбда AST · строки 102–102

```
102 Захват лямбды — [this]
102 Возвращает SubjectName == InOther.SubjectName
```

<a id="sym-75763"></a>

## UMovieSceneLiveLinkTrackRecorder::SetSectionStartTimecodeImpl

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/SequencerRecorderSections/MovieSceneLiveLinkTrackRecorder.cpp, строка 176 · function

```
void UMovieSceneLiveLinkTrackRecorder::SetSectionStartTimecodeImpl(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame)
```

AST · строки 176–194

```
178 Объявляет — float Time = 0.0f;
179 Записывает в SecondsDiff значение FPlatformTime::Seconds() - Time
181 Если (MovieSceneSection.IsValid())
183   Записывает в MovieSceneSection->TimecodeSource значение FMovieSceneTimecodeSource(InSectionStartTimecode)
185   Объявляет — FTakeRecorderParameters Parameters;
186   Записывает в Parameters.User значение GetDefault<UTakeRecorderUserSettings>()->Settings
187   Записывает в Parameters.Project значение GetDefault<UTakeRecorderProjectSettings>()->Settings
189   Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
190   Объявляет — FFrameRate DisplayRate = MovieScene->GetDisplayRate();
192   Записывает в RecordStartFrame значение Parameters.Project.bStartAtCurrentTimecode ? FFrameRate::TransformTime(FFrameTime(InSectionStartTimecode.ToFrameNumber(DisplayRate)), DisplayRate, TickResolution).FloorToFrame() : MovieScene->GetPlaybackRange().GetLowerBoundValue()
```

<a id="sym-75764"></a>

## UMovieSceneLiveLinkTrackRecorder::StopRecordingImpl

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/SequencerRecorderSections/MovieSceneLiveLinkTrackRecorder.cpp, строка 196 · function

```
void UMovieSceneLiveLinkTrackRecorder::StopRecordingImpl()
```

AST · строки 196–204

```
198 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
199 Объявляет — ILiveLinkClient* LiveLinkClient = &ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
200 Если (LiveLinkClient && MovieSceneSection.IsValid())
202   Вызывает LiveLinkClient->UnregisterSubjectFramesHandle(SubjectName, OnStaticDataReceivedHandle, OnFrameDataReceivedHandle)
```

<a id="sym-75765"></a>

## UMovieSceneLiveLinkTrackRecorder::FinalizeTrackImpl

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/SequencerRecorderSections/MovieSceneLiveLinkTrackRecorder.cpp, строка 206 · function

```
void UMovieSceneLiveLinkTrackRecorder::FinalizeTrackImpl()
```

AST · строки 206–226

```
208 Если (MovieSceneSection.IsValid())
210   Объявляет — FTakeRecorderParameters Parameters;
211   Записывает в Parameters.User значение GetDefault<UTakeRecorderUserSettings>()->Settings
213   Объявляет — FKeyDataOptimizationParams Params;
214   Записывает в Params.bAutoSetInterpolation значение true
215   Записывает в Params.Tolerance значение Parameters.User.ReduceKeysTolerance
216   Вызывает MovieSceneSection->FinalizeSection(bReduceKeys, Params)
218   Объявляет — TOptional<TRange<FFrameNumber> > DefaultSectionLength = MovieSceneSection->GetAutoSizeRange();
219   Если (DefaultSectionLength.IsSet())
221     Вызывает MovieSceneSection->SetRange(DefaultSectionLength.GetValue())
224   Вызывает MovieSceneSection->SetIsActive(true)
```

<a id="sym-75766"></a>

## UMovieSceneLiveLinkTrackRecorder::ProcessRecordedTimes

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/SequencerRecorderSections/MovieSceneLiveLinkTrackRecorder.cpp, строка 228 · function

```
void UMovieSceneLiveLinkTrackRecorder::ProcessRecordedTimes(ULevelSequence * InLevelSequence)
```

AST · строки 228–243

```
230 Если (!MovieSceneSection.IsValid() || !bRecordTimecode)
232   Завершает вызов без значения
234 Вызывает check(InLevelSequence)
236 Объявляет — TOptional<TRange<FFrameNumber>> FrameRange = MovieSceneSection->GetRange();
237 Объявляет — UMovieSceneTakeTrack* TakeTrack = Cast<UMovieSceneTakeTrack>(MovieScene->FindTrack(UMovieSceneTakeTrack::StaticClass()));
238 Если (!TakeTrack)
240   Записывает в TakeTrack значение Cast<UMovieSceneTakeTrack>(MovieScene->AddTrack(UMovieSceneTakeTrack::StaticClass()))
242 Вызывает UE::TakesCore::ProcessRecordedTimes(InLevelSequence, TakeTrack, FrameRange, RecordedTimes)
```

<a id="sym-75767"></a>

## UMovieSceneLiveLinkTrackRecorder::RecordSampleImpl

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/SequencerRecorderSections/MovieSceneLiveLinkTrackRecorder.cpp, строка 245 · function

```
void UMovieSceneLiveLinkTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentTime)
```

AST · строки 245–330

```
247 Объявляет — FTakeRecorderParameters Parameters;
248 Записывает в Parameters.User значение GetDefault<UTakeRecorderUserSettings>()->Settings
249 Записывает в Parameters.Project значение GetDefault<UTakeRecorderProjectSettings>()->Settings
251 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
252 Объявляет — ILiveLinkClient* LiveLinkClient = &ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
253 Если (LiveLinkClient && MovieSceneSection.IsValid())
256   Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
257   Объявляет — const FFrameRate DisplayRate = MovieScene->GetDisplayRate();
258   Объявляет — const FFrameNumber CurrentFrame = CurrentTime.ConvertTo(TickResolution).FloorToFrame();
260   Объявляет — bool bSyncedOrForced = bUseSourceTimecode || LiveLinkClient->IsSubjectTimeSynchronized(SubjectName);
263   Если (bIsVirtualSubject)
265     Объявляет — FLiveLinkSubjectFrameData EvaluatedFrame;
266     Вызывает LiveLinkClient->EvaluateFrame_AnyThread(SubjectName, SubjectRole, EvaluatedFrame)
267     Вызывает FramesToProcess.Emplace(MoveTemp(EvaluatedFrame.FrameData))
270   Если (FramesToProcess.Num() > 0)
272     Объявляет — const TOptional<FQualifiedFrameTime> CurrentFrameTime = FApp::GetCurrentFrameTime();
273     Перебор — for (const FLiveLinkFrameDataStruct& Frame : FramesToProcess)
275       Объявляет — FFrameNumber FrameNumber;
276       Объявляет — FQualifiedFrameTime LiveLinkFrameTime;
277       Если (bSyncedOrForced && CurrentFrameTime.IsSet())
279         Записывает в LiveLinkFrameTime значение bUseSourceTimecode ? Frame.GetBaseData()->MetaData.SceneTime : *CurrentFrameTime
281         Если (!Parameters.Project.bStartAtCurrentTimecode)
286           Объявляет — const FQualifiedFrameTime TimeProviderStartFrameTime = FQualifiedFrameTime(MovieSceneSection->TimecodeSource.Timecode, CurrentFrameTime.GetValue().Rate);
287           Объявляет — const FFrameNumber FrameNumberStart = TimeProviderStartFrameTime.ConvertTo(LiveLinkFrameTime.Rate).FrameNumber;
288           Обновляет LiveLinkFrameTime.Time.FrameNumber операцией -= с FrameNumberStart
291         Объявляет — FFrameTime FrameTime = LiveLinkFrameTime.ConvertTo(TickResolution);
292         Записывает в FrameNumber значение FrameTime.FrameNumber
294         Вызывает UE_LOGF(LogLiveLinkSequencer, VeryVerbose, "LiveLinkFrameTime: [%ls] at %ls for subject '%ls'.", *(FTimecode::FromFrameTime(LiveLinkFrameTime.Time, LiveLinkFrameTime.Rate).ToString()), *(LiveLinkFrameTime.Rate.ToPrettyText().ToString()), *(SubjectName.ToString()))
299       Иначе
301         Объявляет — const double Second = Frame.GetBaseData()->WorldTime.GetOffsettedTime() - SecondsDiff;
302         Записывает в FrameNumber значение (Second * TickResolution).FloorToFrame()
303         Обновляет FrameNumber операцией += с RecordStartFrame
305         Записывает в LiveLinkFrameTime значение CurrentFrameTime ? *CurrentFrameTime : FQualifiedFrameTime(FrameNumber, CurrentFrameTime.IsSet() ? CurrentFrameTime->Rate : DisplayRate)
306         Вызывает UE_LOGF(LogLiveLinkSequencer, VeryVerbose, "LiveLinkFrameTime (Unsynced): %f, for subject '%ls'.", Frame.GetBaseData()->WorldTime.GetOffsettedTime(), *(SubjectName.ToString()))
310       Если (FrameNumber >= MovieSceneSection->GetInclusiveStartFrame() || !bDiscardSamplesBeforeStart)
312         Вызывает MovieSceneSection->RecordFrame(FrameNumber, Frame)
313         Вызывает RecordedTimes.Add(TPair<FQualifiedFrameTime, FQualifiedFrameTime>( FQualifiedFrameTime(FrameNumber, TickResolution), LiveLinkFrameTime))
317       Иначе
319         Вызывает UE_LOGF(LogLiveLinkSequencer, Warning, "Discarded buffered frame: [%ls] outside of start frame: [%ls] for subject '%ls'.", *(FTimecode::FromFrameTime(ConvertFrameTime(FrameNumber, TickResolution, DisplayRate), DisplayRate).ToString()), *(FTimecode::FromFrameTime(ConvertFrameTime(MovieSceneSection->GetInclusiveStartFrame(), TickResolution, DisplayRate), DisplayRate)).ToString(), *(SubjectName.ToString()))
327     Вызывает FramesToProcess.Reset()
```

<a id="sym-75768"></a>

## UMovieSceneLiveLinkTrackRecorder::AddContentsToFolder

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/SequencerRecorderSections/MovieSceneLiveLinkTrackRecorder.cpp, строка 332 · function

```
void UMovieSceneLiveLinkTrackRecorder::AddContentsToFolder(UMovieSceneFolder * InFolder)
```

AST · строки 332–338

```
334 Если (LiveLinkTrack.IsValid())
336   Вызывает InFolder->AddChildTrack(LiveLinkTrack.Get())
```

<a id="sym-75769"></a>

## UMovieSceneLiveLinkTrackRecorder::OnStaticDataReceived

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/SequencerRecorderSections/MovieSceneLiveLinkTrackRecorder.cpp, строка 340 · function

```
void UMovieSceneLiveLinkTrackRecorder::OnStaticDataReceived(FLiveLinkSubjectKey InSubjectKey,TSubclassOf<ULiveLinkRole> InSubjectRole,const FLiveLinkStaticDataStruct & InStaticData)
```

AST · строки 340–343

```
342 Вызывает UE_LOGF(LogLiveLinkSequencer, Warning, "Static data changed for subject '%ls' while recording. This is not supported and could cause problems with associated frame data", *(SubjectName.ToString()))
```

<a id="sym-75770"></a>

## UMovieSceneLiveLinkTrackRecorder::OnFrameDataReceived

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/SequencerRecorderSections/MovieSceneLiveLinkTrackRecorder.cpp, строка 345 · function

```
void UMovieSceneLiveLinkTrackRecorder::OnFrameDataReceived(FLiveLinkSubjectKey InSubjectKey,TSubclassOf<ULiveLinkRole> InSubjectRole,const FLiveLinkFrameDataStruct & InFrameData)
```

AST · строки 345–368

```
347 Если (InSubjectKey.SubjectName.Name != SubjectName)
349   Вызывает UE_LOGF(LogLiveLinkSequencer, Warning, "Received frame for Subject '%ls' but was expecting subject '%ls'", *(InSubjectKey.SubjectName.Name.ToString()), *(SubjectName.ToString()))
350   Завершает вызов без значения
353 Если (InSubjectRole != SubjectRole)
355   Вызывает UE_LOGF(LogLiveLinkSequencer, Warning, "Received frame for Subject '%ls' for role '%ls' but was expecting role '%ls'" , *InSubjectKey.SubjectName.ToString() , *InSubjectRole.GetDefaultObject()->GetDisplayName().ToString() , *SubjectRole.GetDefaultObject()->GetDisplayName().ToString())
360   Завершает вызов без значения
364 Объявляет — FLiveLinkFrameDataStruct CopiedFrame;
365 Вызывает CopiedFrame.InitializeWith(InFrameData)
367 Вызывает FramesToProcess.Emplace(MoveTemp(CopiedFrame))
```

<a id="sym-75771"></a>

## UMovieSceneLiveLinkTrackRecorder::LoadRecordedFile

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/SequencerRecorderSections/MovieSceneLiveLinkTrackRecorder.cpp, строка 370 · function

```
bool UMovieSceneLiveLinkTrackRecorder::LoadRecordedFile(const FString & FileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

AST · строки 370–374

```
372 Вызывает UE_LOGF(LogLiveLinkSequencer, Warning, "Loading recorded file for live link tracks is not supported.")
373 Возвращает false
```

<a id="sym-75772"></a>

## UTakeRecorderLiveLinkSource::UTakeRecorderLiveLinkSource

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.cpp, строка 11 · function

```
UTakeRecorderLiveLinkSource::UTakeRecorderLiveLinkSource(const FObjectInitializer & ObjInit)
```

AST · строки 11–20

```
12 Инициализирует — : Super(ObjInit) , bReduceKeys(false) , SubjectName(NAME_None) , bSaveSubjectSettings(true) , bUseSourceTimecode(false) , bDiscardSamplesBeforeStart(true)
19 Записывает в TrackTint значение FColor(74, 108, 164)
```

<a id="sym-75773"></a>

## UTakeRecorderLiveLinkSource::PreRecording

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.cpp, строка 22 · function

```
TArray<UTakeRecorderSource * > UTakeRecorderLiveLinkSource::PreRecording(ULevelSequence * InSequence,FMovieSceneSequenceID InSequenceID,ULevelSequence * InRootSequence,FManifestSerializer * InManifestSerializer)
```

AST · строки 22–29

```
24 Объявляет — UMovieScene* MovieScene = InSequence->GetMovieScene();
25 Записывает в TrackRecorder значение NewObject<UMovieSceneLiveLinkTrackRecorder>()
26 Вызывает TrackRecorder->CreateTrack(MovieScene, SubjectName, bSaveSubjectSettings, bUseSourceTimecode, bDiscardSamplesBeforeStart, nullptr)
28 Возвращает TArray<UTakeRecorderSource*>()
```

<a id="sym-75774"></a>

## UTakeRecorderLiveLinkSource::StartRecording

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.cpp, строка 31 · function

```
void UTakeRecorderLiveLinkSource::StartRecording(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame,class ULevelSequence * InSequence)
```

AST · строки 31–38

```
33 Если (TrackRecorder)
35   Вызывает TrackRecorder->SetReduceKeys(bReduceKeys)
36   Вызывает TrackRecorder->SetSectionStartTimecode(InSectionStartTimecode, InSectionFirstFrame)
```

<a id="sym-75775"></a>

## UTakeRecorderLiveLinkSource::TickRecording

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.cpp, строка 40 · function

```
void UTakeRecorderLiveLinkSource::TickRecording(const FQualifiedFrameTime & CurrentSequenceTime)
```

AST · строки 40–46

```
42 Если (TrackRecorder)
44   Вызывает TrackRecorder->RecordSample(CurrentSequenceTime)
```

<a id="sym-75776"></a>

## UTakeRecorderLiveLinkSource::StopRecording

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.cpp, строка 48 · function

```
void UTakeRecorderLiveLinkSource::StopRecording(class ULevelSequence * InSequence)
```

AST · строки 48–54

```
50 Если (TrackRecorder)
52   Вызывает TrackRecorder->StopRecording()
```

<a id="sym-75777"></a>

## UTakeRecorderLiveLinkSource::PostRecording

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.cpp, строка 56 · function

```
TArray<UTakeRecorderSource * > UTakeRecorderLiveLinkSource::PostRecording(class ULevelSequence * InSequence,class ULevelSequence * InRootSequence,const bool bCancelled)
```

AST · строки 56–69

```
58 Если (TrackRecorder)
60   Вызывает TrackRecorder->FinalizeTrack()
61   Если (!bCancelled)
63     Вызывает TrackRecorder->ProcessRecordedTimes(InSequence)
67 Записывает в TrackRecorder значение nullptr
68 Возвращает TArray<UTakeRecorderSource*>()
```

<a id="sym-75778"></a>

## UTakeRecorderLiveLinkSource::GetDisplayTextImpl

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.cpp, строка 71 · function

```
FText UTakeRecorderLiveLinkSource::GetDisplayTextImpl() const
```

Возвращает результат FText::FromName с аргументами SubjectName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает FText::FromName(SubjectName)
```

<a id="sym-75779"></a>

## UTakeRecorderLiveLinkSource::GetAddSourceDisplayTextImpl

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.cpp, строка 76 · function

```
FText UTakeRecorderLiveLinkSource::GetAddSourceDisplayTextImpl() const
```

Возвращает результат NSLOCTEXT с аргументами "UTakeRecorderLiveLinkSource", "TakeRecorderDisplayName", "Live Link". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает NSLOCTEXT("UTakeRecorderLiveLinkSource", "TakeRecorderDisplayName", "Live Link")
```

<a id="sym-75780"></a>

## UTakeRecorderLiveLinkSource::AddContentsToFolder

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.cpp, строка 81 · function

```
void UTakeRecorderLiveLinkSource::AddContentsToFolder(UMovieSceneFolder * InFolder)
```

Передаёт управление TrackRecorder->AddContentsToFolder с аргументами InFolder. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает TrackRecorder->AddContentsToFolder(InFolder)
```

<a id="sym-75781"></a>

## UTakeRecorderLiveLinkSource::CanAddSource

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.cpp, строка 86 · function

```
bool UTakeRecorderLiveLinkSource::CanAddSource(UTakeRecorderSources * InSources) const
```

AST · строки 86–102

```
88 Перебор — for (UTakeRecorderSource* Source : InSources->GetSources())
90   Если (Source->IsA<UTakeRecorderLiveLinkSource>() )
92     Если (UTakeRecorderLiveLinkSource* OtherSource = Cast<UTakeRecorderLiveLinkSource>(Source) )
94       Если (OtherSource->SubjectName == SubjectName)
96         Возвращает false
101 Возвращает true
```

<a id="sym-75782"></a>

## UTakeRecorderLiveLinkSource::GetSubsceneTrackName

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.cpp, строка 104 · function

```
FString UTakeRecorderLiveLinkSource::GetSubsceneTrackName(ULevelSequence * InSequence) const
```

AST · строки 104–116

```
106 Если (UTakeMetaData* TakeMetaData = InSequence->FindMetaData<UTakeMetaData>())
108   Возвращает FString::Printf(TEXT("%s_%s"), *SubjectName.ToString(), *TakeMetaData->GenerateAssetPath("{slate}"))
110 Иначе
110   Если (SubjectName != NAME_None)
112     Возвращает SubjectName.ToString()
115 Возвращает TEXT("LiveLink")
```

<a id="sym-75783"></a>

## UTakeRecorderLiveLinkSource::GetSubsceneAssetName

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.cpp, строка 118 · function

```
FString UTakeRecorderLiveLinkSource::GetSubsceneAssetName(ULevelSequence * InSequence) const
```

AST · строки 118–130

```
120 Если (UTakeMetaData* TakeMetaData = InSequence->FindMetaData<UTakeMetaData>())
122   Возвращает FString::Printf(TEXT("%s_%s"), *SubjectName.ToString(), *TakeMetaData->GenerateAssetPath("{slate}_{take}"))
124 Иначе
124   Если (SubjectName != NAME_None)
126     Возвращает SubjectName.ToString()
129 Возвращает TEXT("LiveLink")
```

<a id="sym-75784"></a>

## FLiveLinkSubjectProperty::FLiveLinkSubjectProperty

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.h, строка 15 · function

```
FLiveLinkSubjectProperty::FLiveLinkSubjectProperty()
```

AST · строки 15–19

```
16 Инициализирует — : SubjectName(NAME_None) , bEnabled(true)
18 Пустое тело функции.
```

<a id="sym-75785"></a>

## FLiveLinkSubjectProperty::FLiveLinkSubjectProperty

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.h, строка 21 · function

```
FLiveLinkSubjectProperty::FLiveLinkSubjectProperty(const FName & InName,const bool bInEnabled)
```

AST · строки 21–25

```
23 Записывает в SubjectName значение InName
24 Записывает в bEnabled значение bInEnabled
```

<a id="sym-75786"></a>

## UTakeRecorderLiveLinkSource::UTakeRecorderLiveLinkSource

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.h, строка 54 · prototype

```
UTakeRecorderLiveLinkSource::UTakeRecorderLiveLinkSource(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0076.md#sym-75772)

<a id="sym-75787"></a>

## UTakeRecorderLiveLinkSource::PreRecording

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.h, строка 88 · prototype

```
TArray<UTakeRecorderSource * > UTakeRecorderLiveLinkSource::PreRecording(ULevelSequence * InSequence,FMovieSceneSequenceID InSequenceID,ULevelSequence * InRootSequence,FManifestSerializer * InManifestSerializer)
```

[Разбор связанной реализации](symbols-0076.md#sym-75773)

Комментарий исходника

```
UTakeRecorderSource
```

<a id="sym-75788"></a>

## UTakeRecorderLiveLinkSource::StartRecording

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.h, строка 89 · prototype

```
void UTakeRecorderLiveLinkSource::StartRecording(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame,class ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-0076.md#sym-75774)

<a id="sym-75789"></a>

## UTakeRecorderLiveLinkSource::TickRecording

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.h, строка 90 · prototype

```
void UTakeRecorderLiveLinkSource::TickRecording(const FQualifiedFrameTime & CurrentSequenceTime)
```

[Разбор связанной реализации](symbols-0076.md#sym-75775)

<a id="sym-75790"></a>

## UTakeRecorderLiveLinkSource::StopRecording

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.h, строка 91 · prototype

```
void UTakeRecorderLiveLinkSource::StopRecording(class ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-0076.md#sym-75776)

<a id="sym-75791"></a>

## UTakeRecorderLiveLinkSource::PostRecording

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.h, строка 92 · prototype

```
TArray<UTakeRecorderSource * > UTakeRecorderLiveLinkSource::PostRecording(class ULevelSequence * InSequence,class ULevelSequence * InRootSequence,const bool bCancelled)
```

[Разбор связанной реализации](symbols-0076.md#sym-75777)

<a id="sym-75792"></a>

## UTakeRecorderLiveLinkSource::GetDisplayTextImpl

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.h, строка 94 · prototype

```
FText UTakeRecorderLiveLinkSource::GetDisplayTextImpl() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75778)

<a id="sym-75793"></a>

## UTakeRecorderLiveLinkSource::AddContentsToFolder

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.h, строка 95 · prototype

```
void UTakeRecorderLiveLinkSource::AddContentsToFolder(class UMovieSceneFolder * InFolder)
```

[Разбор связанной реализации](symbols-0076.md#sym-75780)

<a id="sym-75794"></a>

## UTakeRecorderLiveLinkSource::CanAddSource

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.h, строка 96 · prototype

```
bool UTakeRecorderLiveLinkSource::CanAddSource(UTakeRecorderSources * InSources) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75781)

<a id="sym-75795"></a>

## UTakeRecorderLiveLinkSource::SupportsSubscenes

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.h, строка 97 · function

```
bool UTakeRecorderLiveLinkSource::SupportsSubscenes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 97–97

```
97 Возвращает true
```

<a id="sym-75796"></a>

## UTakeRecorderLiveLinkSource::GetSubsceneTrackName

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.h, строка 98 · prototype

```
FString UTakeRecorderLiveLinkSource::GetSubsceneTrackName(ULevelSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75782)

<a id="sym-75797"></a>

## UTakeRecorderLiveLinkSource::GetSubsceneAssetName

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.h, строка 99 · prototype

```
FString UTakeRecorderLiveLinkSource::GetSubsceneAssetName(ULevelSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75783)

<a id="sym-75798"></a>

## UTakeRecorderLiveLinkSource::GetAddSourceDisplayTextImpl

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Private/TakeRecorderSource/TakeRecorderLiveLinkSource.h, строка 100 · prototype

```
FText UTakeRecorderLiveLinkSource::GetAddSourceDisplayTextImpl() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75779)

<a id="sym-75799"></a>

## ULiveLinkSequencerSettings::GetCategoryName

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/LiveLinkSequencerSettings.h, строка 27 · prototype

```
UE_API FName ULiveLinkSequencerSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75714)

Комментарий исходника

```
~ Begin UDeveloperSettings interface
```

<a id="sym-75800"></a>

## ULiveLinkSequencerSettings::GetSectionText

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/LiveLinkSequencerSettings.h, строка 29 · prototype

```
UE_API FText ULiveLinkSequencerSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75715)

<a id="sym-75801"></a>

## ULiveLinkSequencerSettings::GetSectionName

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/LiveLinkSequencerSettings.h, строка 30 · prototype

```
UE_API FName ULiveLinkSequencerSettings::GetSectionName() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75716)

<a id="sym-75802"></a>

## FMovieSceneLiveLinkControllerMapTrackRecorderFactory::~FMovieSceneLiveLinkControllerMapTrackRecorderFactory

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkControllerMapTrackRecorder.h, строка 20 · prototype

```
FMovieSceneLiveLinkControllerMapTrackRecorderFactory::~FMovieSceneLiveLinkControllerMapTrackRecorderFactory()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-75803"></a>

## FMovieSceneLiveLinkControllerMapTrackRecorderFactory::CanRecordObject

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkControllerMapTrackRecorder.h, строка 23 · function

```
bool FMovieSceneLiveLinkControllerMapTrackRecorderFactory::CanRecordObject(class UObject * InObjectToRecord) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-75804"></a>

## FMovieSceneLiveLinkControllerMapTrackRecorderFactory::CanRecordProperty

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkControllerMapTrackRecorder.h, строка 24 · prototype

```
UE_API bool FMovieSceneLiveLinkControllerMapTrackRecorderFactory::CanRecordProperty(class UObject * InObjectToRecord,class FProperty * InPropertyToRecord) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75749)

<a id="sym-75805"></a>

## FMovieSceneLiveLinkControllerMapTrackRecorderFactory::CreateTrackRecorderForObject

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkControllerMapTrackRecorder.h, строка 26 · prototype

```
UE_API UMovieSceneTrackRecorder * FMovieSceneLiveLinkControllerMapTrackRecorderFactory::CreateTrackRecorderForObject() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75750)

<a id="sym-75806"></a>

## FMovieSceneLiveLinkControllerMapTrackRecorderFactory::CreateTrackRecorderForProperty

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkControllerMapTrackRecorder.h, строка 27 · function

```
UMovieSceneTrackRecorder * FMovieSceneLiveLinkControllerMapTrackRecorderFactory::CreateTrackRecorderForProperty(UObject * InObjectToRecord,const FName & InPropertyToRecord) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 27–27

```
27 Возвращает nullptr
```

<a id="sym-75807"></a>

## FMovieSceneLiveLinkControllerMapTrackRecorderFactory::GetDisplayName

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkControllerMapTrackRecorder.h, строка 29 · function

```
FText FMovieSceneLiveLinkControllerMapTrackRecorderFactory::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieSceneLiveLinkControllerTrackRecorderFactory", "DisplayName", "LiveLink ControllerMap Track Recorder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает NSLOCTEXT("MovieSceneLiveLinkControllerTrackRecorderFactory", "DisplayName", "LiveLink ControllerMap Track Recorder")
```

<a id="sym-75808"></a>

## UMovieSceneLiveLinkControllerMapTrackRecorder::~UMovieSceneLiveLinkControllerMapTrackRecorder

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkControllerMapTrackRecorder.h, строка 39 · prototype

```
UMovieSceneLiveLinkControllerMapTrackRecorder::~UMovieSceneLiveLinkControllerMapTrackRecorder()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-75809"></a>

## UMovieSceneLiveLinkControllerMapTrackRecorder::CreateTrackImpl

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkControllerMapTrackRecorder.h, строка 42 · prototype

```
UE_API void UMovieSceneLiveLinkControllerMapTrackRecorder::CreateTrackImpl()
```

[Разбор связанной реализации](symbols-0076.md#sym-75752)

Комментарий исходника

```
~ Begin UMovieSceneTrackRecorder Interface
```

<a id="sym-75810"></a>

## UMovieSceneLiveLinkControllerMapTrackRecorder::SetSectionStartTimecodeImpl

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkControllerMapTrackRecorder.h, строка 43 · prototype

```
UE_API void UMovieSceneLiveLinkControllerMapTrackRecorder::SetSectionStartTimecodeImpl(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame)
```

[Разбор связанной реализации](symbols-0076.md#sym-75753)

<a id="sym-75811"></a>

## UMovieSceneLiveLinkControllerMapTrackRecorder::RecordSampleImpl

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkControllerMapTrackRecorder.h, строка 44 · prototype

```
UE_API void UMovieSceneLiveLinkControllerMapTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentTime)
```

[Разбор связанной реализации](symbols-0076.md#sym-75754)

<a id="sym-75812"></a>

## UMovieSceneLiveLinkControllerMapTrackRecorder::StopRecordingImpl

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkControllerMapTrackRecorder.h, строка 45 · prototype

```
UE_API void UMovieSceneLiveLinkControllerMapTrackRecorder::StopRecordingImpl()
```

[Разбор связанной реализации](symbols-0076.md#sym-75755)

<a id="sym-75813"></a>

## UMovieSceneLiveLinkControllerMapTrackRecorder::FinalizeTrackImpl

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkControllerMapTrackRecorder.h, строка 46 · prototype

```
UE_API void UMovieSceneLiveLinkControllerMapTrackRecorder::FinalizeTrackImpl()
```

[Разбор связанной реализации](symbols-0076.md#sym-75756)

<a id="sym-75814"></a>

## UMovieSceneLiveLinkControllerMapTrackRecorder::GetRecorderClassForLiveLinkController

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkControllerMapTrackRecorder.h, строка 51 · prototype

```
UE_API TSubclassOf<UMovieSceneLiveLinkControllerTrackRecorder> UMovieSceneLiveLinkControllerMapTrackRecorder::GetRecorderClassForLiveLinkController(const TSubclassOf<ULiveLinkControllerBase> ControllerClass)
```

[Разбор связанной реализации](symbols-0076.md#sym-75751)

Комментарий исходника

```
Return the desired track recorder class that supports the input LiveLink controller class
```

<a id="sym-75815"></a>

## UMovieSceneLiveLinkControllerTrackRecorder::IsLiveLinkControllerSupported

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkControllerTrackRecorder.h, строка 19 · prototype

```
bool UMovieSceneLiveLinkControllerTrackRecorder::IsLiveLinkControllerSupported(const TSubclassOf<ULiveLinkControllerBase> & ControllerToSupport) const
```

Явное объявление · строки 19–19

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-75816"></a>

## UMovieSceneLiveLinkControllerTrackRecorder::SetLiveLinkController

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkControllerTrackRecorder.h, строка 22 · function

```
void UMovieSceneLiveLinkControllerTrackRecorder::SetLiveLinkController(ULiveLinkControllerBase * InLiveLinkController)
```

Выполняет присваивание LiveLinkControllerToRecord из InLiveLinkController. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–22

```
22 Записывает в LiveLinkControllerToRecord значение InLiveLinkController
```

<a id="sym-75817"></a>

## UMovieSceneLiveLinkTrackRecorder::~UMovieSceneLiveLinkTrackRecorder

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkTrackRecorder.h, строка 31 · prototype

```
UMovieSceneLiveLinkTrackRecorder::~UMovieSceneLiveLinkTrackRecorder()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-75818"></a>

## UMovieSceneLiveLinkTrackRecorder::RecordSampleImpl

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkTrackRecorder.h, строка 34 · prototype

```
UE_API void UMovieSceneLiveLinkTrackRecorder::RecordSampleImpl(const FQualifiedFrameTime & CurrentTime)
```

[Разбор связанной реализации](symbols-0076.md#sym-75767)

Комментарий исходника

```
UMovieSceneTrackRecorder Interface
```

<a id="sym-75819"></a>

## UMovieSceneLiveLinkTrackRecorder::FinalizeTrackImpl

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkTrackRecorder.h, строка 35 · prototype

```
UE_API void UMovieSceneLiveLinkTrackRecorder::FinalizeTrackImpl()
```

[Разбор связанной реализации](symbols-0076.md#sym-75765)

<a id="sym-75820"></a>

## UMovieSceneLiveLinkTrackRecorder::SetSectionStartTimecodeImpl

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkTrackRecorder.h, строка 36 · prototype

```
UE_API void UMovieSceneLiveLinkTrackRecorder::SetSectionStartTimecodeImpl(const FTimecode & InSectionStartTimecode,const FFrameNumber & InSectionFirstFrame)
```

[Разбор связанной реализации](symbols-0076.md#sym-75763)

<a id="sym-75821"></a>

## UMovieSceneLiveLinkTrackRecorder::GetMovieSceneSection

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkTrackRecorder.h, строка 37 · function

```
UMovieSceneSection * UMovieSceneLiveLinkTrackRecorder::GetMovieSceneSection() const
```

AST · строки 37–37

```
37 Возвращает Cast<UMovieSceneSection>(MovieSceneSection.Get())
```

<a id="sym-75822"></a>

## UMovieSceneLiveLinkTrackRecorder::StopRecordingImpl

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkTrackRecorder.h, строка 38 · prototype

```
UE_API void UMovieSceneLiveLinkTrackRecorder::StopRecordingImpl()
```

[Разбор связанной реализации](symbols-0076.md#sym-75764)

<a id="sym-75823"></a>

## UMovieSceneLiveLinkTrackRecorder::SetSavedRecordingDirectory

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkTrackRecorder.h, строка 39 · function

```
void UMovieSceneLiveLinkTrackRecorder::SetSavedRecordingDirectory(const FString & InDirectory)
```

Выполняет присваивание Directory из InDirectory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–42

```
41 Записывает в Directory значение InDirectory
```

<a id="sym-75824"></a>

## UMovieSceneLiveLinkTrackRecorder::LoadRecordedFile

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkTrackRecorder.h, строка 43 · prototype

```
UE_API bool UMovieSceneLiveLinkTrackRecorder::LoadRecordedFile(const FString & InFileName,UMovieScene * InMovieScene,TMap<FGuid,AActor * > & ActorGuidToActorMap,TFunction<void ()> InCompletionCallback)
```

[Разбор связанной реализации](symbols-0076.md#sym-75771)

<a id="sym-75825"></a>

## UMovieSceneLiveLinkTrackRecorder::CreateTrack

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkTrackRecorder.h, строка 48 · prototype

```
UE_API void UMovieSceneLiveLinkTrackRecorder::CreateTrack(UMovieScene * InMovieScene,const FName & InSubjectName,bool bInSaveSubjectSettings,bool bInAlwaysUseTimecode,bool bDiscardSamplesBeforeStart,UMovieSceneTrackRecorderSettings * InSettingsObject)
```

[Разбор связанной реализации](symbols-0076.md#sym-75759)

Комментарий исходника

```
we don't call UMovieSceneTrackRecorder::CreateTrack or CreateTrackImpl since that expects an  ObjectToRecord and a GUID which isn't needed.
```

<a id="sym-75826"></a>

## UMovieSceneLiveLinkTrackRecorder::AddContentsToFolder

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkTrackRecorder.h, строка 49 · prototype

```
UE_API void UMovieSceneLiveLinkTrackRecorder::AddContentsToFolder(UMovieSceneFolder * InFolder)
```

[Разбор связанной реализации](symbols-0076.md#sym-75768)

<a id="sym-75827"></a>

## UMovieSceneLiveLinkTrackRecorder::SetReduceKeys

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkTrackRecorder.h, строка 50 · function

```
void UMovieSceneLiveLinkTrackRecorder::SetReduceKeys(bool bInReduce)
```

Выполняет присваивание bReduceKeys из bInReduce. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в bReduceKeys значение bInReduce
```

<a id="sym-75828"></a>

## UMovieSceneLiveLinkTrackRecorder::ProcessRecordedTimes

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkTrackRecorder.h, строка 53 · prototype

```
UE_API void UMovieSceneLiveLinkTrackRecorder::ProcessRecordedTimes(ULevelSequence * InLevelSequence)
```

[Разбор связанной реализации](symbols-0076.md#sym-75766)

Комментарий исходника

```
Tell the recorder to write the take track using the recorded times.
```

<a id="sym-75829"></a>

## UMovieSceneLiveLinkTrackRecorder::DoesLiveLinkTrackExist

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkTrackRecorder.h, строка 56 · prototype

```
UE_API UMovieSceneLiveLinkTrack * UMovieSceneLiveLinkTrackRecorder::DoesLiveLinkTrackExist(const FName & TrackName,const TSubclassOf<ULiveLinkRole> & InTrackRole)
```

[Разбор связанной реализации](symbols-0076.md#sym-75760)

<a id="sym-75830"></a>

## UMovieSceneLiveLinkTrackRecorder::CreateTracks

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkTrackRecorder.h, строка 58 · prototype

```
UE_API void UMovieSceneLiveLinkTrackRecorder::CreateTracks()
```

[Разбор связанной реализации](symbols-0076.md#sym-75761)

<a id="sym-75831"></a>

## UMovieSceneLiveLinkTrackRecorder::OnStaticDataReceived

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkTrackRecorder.h, строка 60 · prototype

```
UE_API void UMovieSceneLiveLinkTrackRecorder::OnStaticDataReceived(FLiveLinkSubjectKey InSubjectKey,TSubclassOf<ULiveLinkRole> InSubjectRole,const FLiveLinkStaticDataStruct & InStaticData)
```

[Разбор связанной реализации](symbols-0076.md#sym-75769)

<a id="sym-75832"></a>

## UMovieSceneLiveLinkTrackRecorder::OnFrameDataReceived

Plugins/Animation/LiveLink/Source/LiveLinkSequencer/Public/MovieSceneLiveLinkTrackRecorder.h, строка 61 · prototype

```
UE_API void UMovieSceneLiveLinkTrackRecorder::OnFrameDataReceived(FLiveLinkSubjectKey InSubjectKey,TSubclassOf<ULiveLinkRole> InSubjectRole,const FLiveLinkFrameDataStruct & InFrameData)
```

[Разбор связанной реализации](symbols-0076.md#sym-75770)

<a id="sym-75833"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkCurveDebugPrivate.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLiveLinkCurveDebugUI,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-75834"></a>

## FLiveLinkCurveDebugUIModule::Exec

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkCurveDebugUIModule.cpp, строка 35 · function

```
bool FLiveLinkCurveDebugUIModule::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 35–93

```
37 Если (FParse::Command(&Cmd, TEXT("LiveLinkDebugger")))
39   Объявляет — FString ParsedCommand = FParse::Token(Cmd, 0);
41   Если (ParsedCommand.Equals(TEXT("Show"),ESearchCase::IgnoreCase))
43     Объявляет — FString ParsedSubjectName = FParse::Token(Cmd, 0);
45     Если (ParsedSubjectName.Equals(TEXT("Next"), ESearchCase::IgnoreCase))
47       Вызывает SwitchToNextLiveLinkSubject()
48       Вызывает Ar.Log(ELogVerbosity::Display, TEXT("Switching to using next available LiveLinkSubjectName!"))
50     Иначе
52       Вызывает DisplayLiveLinkCurveDebugUI(ParsedSubjectName)
54       Если (ParsedSubjectName.IsEmpty())
56         Вызывает Ar.Log(ELogVerbosity::Display, TEXT("Displaying LiveLinkDebugger. No LiveLinkSubject Name Supplied. Using First Available."))
58       Иначе
60         Вызывает Ar.Log(ELogVerbosity::Display, FString::Printf(TEXT("Displaying LiveLinkDebugger with SubjectName: %s"), *ParsedSubjectName))
64   Иначе
64     Если (ParsedCommand.Equals(TEXT("AddViewport"), ESearchCase::IgnoreCase))
66       Объявляет — FString NoSubjectName;
68       Записывает в bForceDisplayThroughViewport значение true
69       Вызывает DisplayLiveLinkCurveDebugUI(NoSubjectName)
70       Записывает в bForceDisplayThroughViewport значение false
72       Вызывает Ar.Log(ELogVerbosity::Display, TEXT("Forcing LiveLinkDebugger to Display Through Viewport"))
74     Иначе
74       Если (ParsedCommand.Equals(TEXT("Hide"),ESearchCase::IgnoreCase))
76         Вызывает HideLiveLinkCurveDebugUI()
77         Вызывает Ar.Log(ELogVerbosity::Display, TEXT("LiveLinkDebugger: Hiding Widget."))
79       Иначе
79         Если (ParsedCommand.Equals(TEXT("Next"), ESearchCase::IgnoreCase))
81           Вызывает SwitchToNextLiveLinkSubject()
82           Вызывает Ar.Log(ELogVerbosity::Display, TEXT("Switching to using next available LiveLinkSubjectName!"))
84         Иначе
86           Вызывает Ar.Log(ELogVerbosity::Display, TEXT("LiveLinkDebugger: Unrecognized command."))
89   Возвращает true
92 Возвращает false
```

<a id="sym-75835"></a>

## FLiveLinkCurveDebugUIModule::DisplayLiveLinkCurveDebugUI

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkCurveDebugUIModule.cpp, строка 95 · function

```
void FLiveLinkCurveDebugUIModule::DisplayLiveLinkCurveDebugUI(FString & LiveLinkSubjectName)
```

AST · строки 95–114

```
97 Вызывает UE_LOGF(LogLiveLinkCurveDebugUI, Display, "Displaying LiveLinkCurveDebugUI for %ls", *LiveLinkSubjectName)
100 Записывает в LiveLinkSubjectNameToTrack значение *LiveLinkSubjectName
102 Ветка препроцессора — #if LIVELINK_CURVE_DEBUG_UI_HAS_DESKTOP_PLATFORM
103   Если (bForceDisplayThroughViewport)
105     Вызывает DisplayThroughViewportAdd()
107   Иначе
109     Вызывает DisplayThroughTab()
111   Ветка препроцессора — #else
112     Вызывает DisplayThroughViewportAdd()
```

<a id="sym-75836"></a>

## FLiveLinkCurveDebugUIModule::HideLiveLinkCurveDebugUI

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkCurveDebugUIModule.cpp, строка 116 · function

```
void FLiveLinkCurveDebugUIModule::HideLiveLinkCurveDebugUI()
```

AST · строки 116–125

```
118 Вызывает UE_LOGF(LogLiveLinkCurveDebugUI, Display, "Attempting to remove LiveLinkCurveDebugUI from viewport.")
120 Если (LiveLinkUserWidget.IsValid())
122   Вызывает RemoveWidgetFromViewport()
123   Вызывает LiveLinkUserWidget.Reset()
```

<a id="sym-75837"></a>

## FLiveLinkCurveDebugUIModule::RegisterTabSpawner

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkCurveDebugUIModule.cpp, строка 127 · function

```
void FLiveLinkCurveDebugUIModule::RegisterTabSpawner()
```

AST · строки 127–146

```
129 Если (bHasRegisteredTabSpawners)
131   Вызывает UnregisterTabSpawner()
134 Объявляет — FTabSpawnerEntry& SpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner("LiveLinkCurveDebug", FOnSpawnTab::CreateRaw(this, &FLiveLinkCurveDebugUIModule::MakeLiveLinkCurveDebugTab)) .SetDisplayName(LOCTEXT("LiveLinkCurveDebugTitle", "Live Link Curve Debugger")) .SetTooltipText(LOCTEXT("LiveLinkCurveDebugTooltipText", "Open the Live Link Curve Debugger tab.")) .SetIcon(FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "WidgetReflector.TabIcon"));
139 Записывает в bHasRegisteredTabSpawners значение true
142 Ветка препроцессора — #if WITH_EDITOR
143   Объявляет — const IWorkspaceMenuStructure& MenuStructure = WorkspaceMenu::GetMenuStructure();
144   Вызывает SpawnerEntry.SetGroup(MenuStructure.GetDeveloperToolsDebugCategory())
```

<a id="sym-75838"></a>

## FLiveLinkCurveDebugUIModule::UnregisterTabSpawner

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkCurveDebugUIModule.cpp, строка 148 · function

```
void FLiveLinkCurveDebugUIModule::UnregisterTabSpawner()
```

AST · строки 148–152

```
150 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner("LiveLinkCurveDebug")
151 Записывает в bHasRegisteredTabSpawners значение false
```

<a id="sym-75839"></a>

## FLiveLinkCurveDebugUIModule::MakeLiveLinkCurveDebugTab

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkCurveDebugUIModule.cpp, строка 154 · function

```
TSharedRef<SDockTab> FLiveLinkCurveDebugUIModule::MakeLiveLinkCurveDebugTab(const FSpawnTabArgs & Args)
```

AST · строки 154–160

```
156 Объявляет — TSharedPtr<SDockTab> TabLiveLinkDebugUI = SNew(SLiveLinkCurveDebugUITab) .InitialLiveLinkSubjectName(*LiveLinkSubjectNameToTrack);
159 Возвращает TabLiveLinkDebugUI.ToSharedRef()
```

<a id="sym-75840"></a>

## FLiveLinkCurveDebugUIModule::StartupModule

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkCurveDebugUIModule.cpp, строка 162 · function

```
void FLiveLinkCurveDebugUIModule::StartupModule()
```

AST · строки 162–168

```
164 Записывает в bForceDisplayThroughViewport значение false
166 Записывает в bHasRegisteredTabSpawners значение false
167 Вызывает RegisterTabSpawner()
```

<a id="sym-75841"></a>

## FLiveLinkCurveDebugUIModule::ShutdownModule

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkCurveDebugUIModule.cpp, строка 170 · function

```
void FLiveLinkCurveDebugUIModule::ShutdownModule()
```

AST · строки 170–174

```
172 Вызывает HideLiveLinkCurveDebugUI()
173 Вызывает UnregisterTabSpawner()
```

<a id="sym-75842"></a>

## FLiveLinkCurveDebugUIModule::DisplayThroughTab

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkCurveDebugUIModule.cpp, строка 176 · function

```
void FLiveLinkCurveDebugUIModule::DisplayThroughTab()
```

AST · строки 176–180

```
178 Вызывает check(bHasRegisteredTabSpawners)
179 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId("LiveLinkCurveDebug"))
```

<a id="sym-75843"></a>

## FLiveLinkCurveDebugUIModule::CreateDebugWidget

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkCurveDebugUIModule.cpp, строка 182 · function

```
TSharedPtr<SLiveLinkCurveDebugUI> FLiveLinkCurveDebugUIModule::CreateDebugWidget()
```

AST · строки 182–188

```
184 Объявляет — float DPIScale = GetDPIScaleFromSettings();
186 Возвращает SNew(SLiveLinkCurveDebugUI) .DPIScale(DPIScale)
```

<a id="sym-75844"></a>

## FLiveLinkCurveDebugUIModule::GetDPIScaleFromSettings

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkCurveDebugUIModule.cpp, строка 190 · function

```
float FLiveLinkCurveDebugUIModule::GetDPIScaleFromSettings()
```

AST · строки 190–206

```
192 Объявляет — float ReturnedDPI = 1.0f;
195 Объявляет — const ULiveLinkDebuggerSettings* UISettings = GetDefault<ULiveLinkDebuggerSettings>(ULiveLinkDebuggerSettings::StaticClass());
196 Объявляет — const UGameViewportClient* GameViewport = GetGameViewportClientForDebugUIModule();
197 Если (GameViewport && UISettings)
199   Объявляет — FVector2D ViewportSize;
200   Вызывает GameViewport->GetViewportSize(ViewportSize)
202   Записывает в ReturnedDPI значение UISettings->GetDPIScaleBasedOnSize(FIntPoint(ViewportSize.X, ViewportSize.Y))
205 Возвращает ReturnedDPI
```

<a id="sym-75845"></a>

## FLiveLinkCurveDebugUIModule::DisplayThroughViewportAdd

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkCurveDebugUIModule.cpp, строка 208 · function

```
void FLiveLinkCurveDebugUIModule::DisplayThroughViewportAdd()
```

AST · строки 208–223

```
211 Вызывает HideLiveLinkCurveDebugUI()
213 Записывает в LiveLinkUserWidget значение CreateDebugWidget()
214 Если (LiveLinkUserWidget.IsValid())
216   Вызывает LiveLinkUserWidget->SetLiveLinkSubjectName(*LiveLinkSubjectNameToTrack)
218   Если (!AddWidgetToViewport())
220     Вызывает UE_LOGF(LogLiveLinkCurveDebugUI, Warning, "Unable to add LiveLinkCurveDebug User Widget to the viewport!")
```

<a id="sym-75846"></a>

## FLiveLinkCurveDebugUIModule::AddWidgetToViewport

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkCurveDebugUIModule.cpp, строка 225 · function

```
bool FLiveLinkCurveDebugUIModule::AddWidgetToViewport()
```

AST · строки 225–250

```
227 Объявляет — UGameViewportClient* GameViewport = GetGameViewportClientForDebugUIModule();
228 Если (GameViewport)
231   Объявляет — const int32 ZOrder = INDEX_NONE;
233   Объявляет — UWorld* World = GetWorldForDebugUIModule();
236   Если (World)
238     Объявляет — ULocalPlayer* LP = World->GetFirstLocalPlayerFromController();
239     Вызывает GameViewport->AddViewportWidgetForPlayer(LP, LiveLinkUserWidget.ToSharedRef(), ZOrder)
242   Иначе
244     Вызывает GameViewport->AddViewportWidgetContent(LiveLinkUserWidget.ToSharedRef(),ZOrder)
246   Возвращает true
249 Возвращает false
```

<a id="sym-75847"></a>

## FLiveLinkCurveDebugUIModule::RemoveWidgetFromViewport

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkCurveDebugUIModule.cpp, строка 252 · function

```
void FLiveLinkCurveDebugUIModule::RemoveWidgetFromViewport()
```

AST · строки 252–276

```
254 Если (LiveLinkUserWidget.IsValid())
256   Объявляет — UGameViewportClient* GameViewport = GetGameViewportClientForDebugUIModule();
257   Если (GameViewport)
259     Объявляет — UWorld* World = GetWorldForDebugUIModule();
261     Если (World)
263       Объявляет — ULocalPlayer* LP = World->GetFirstLocalPlayerFromController();
264       Вызывает GameViewport->RemoveViewportWidgetForPlayer(LP, LiveLinkUserWidget.ToSharedRef())
266       Вызывает UE_LOGF(LogLiveLinkCurveDebugUI, Display, "Successfully removed LiveLinkUserWidget from Player's Viewport!")
268     Иначе
270       Вызывает GameViewport->RemoveViewportWidgetContent(LiveLinkUserWidget.ToSharedRef())
272       Вызывает UE_LOGF(LogLiveLinkCurveDebugUI, Display, "Successfully removed LiveLinkUserWidget from Viewport! (No Player Supplied)")
```

<a id="sym-75848"></a>

## FLiveLinkCurveDebugUIModule::GetWorldForDebugUIModule

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkCurveDebugUIModule.cpp, строка 278 · function

```
UWorld * FLiveLinkCurveDebugUIModule::GetWorldForDebugUIModule()
```

AST · строки 278–297

```
280 Объявляет — UWorld* World = nullptr;
282 Ветка препроцессора — #if WITH_EDITOR
283   Объявляет — UEditorEngine* EEngine = Cast<UEditorEngine>(GEngine);
284   Если (GIsEditor && EEngine != nullptr)
287     Записывает в World значение EEngine->PlayWorld != nullptr ? ToRawPtr(EEngine->PlayWorld) : EEngine->GetEditorWorldContext().World()
291 Если (!GIsEditor && World == nullptr && GEngine != nullptr)
293   Записывает в World значение GEngine->GetWorld()
296 Возвращает World
```

<a id="sym-75849"></a>

## FLiveLinkCurveDebugUIModule::GetGameViewportClientForDebugUIModule

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkCurveDebugUIModule.cpp, строка 299 · function

```
UGameViewportClient * FLiveLinkCurveDebugUIModule::GetGameViewportClientForDebugUIModule()
```

AST · строки 299–314

```
301 Объявляет — UGameViewportClient* ReturnedViewport = nullptr;
303 Объявляет — UWorld* World = GetWorldForDebugUIModule();
304 Если (World)
306   Записывает в ReturnedViewport значение World->GetGameViewport()
308 Иначе
308   Если (GEngine)
310     Записывает в ReturnedViewport значение GEngine->GameViewport
313 Возвращает ReturnedViewport
```

<a id="sym-75850"></a>

## FLiveLinkCurveDebugUIModule::SwitchToNextLiveLinkSubject

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkCurveDebugUIModule.cpp, строка 316 · function

```
void FLiveLinkCurveDebugUIModule::SwitchToNextLiveLinkSubject()
```

AST · строки 316–322

```
318 Если (LiveLinkUserWidget.IsValid())
320   Вызывает LiveLinkUserWidget->ChangeToNextValidLiveLinkSubjectName()
```

<a id="sym-75851"></a>

## FLiveLinkCurveDebugUIModule::RegisterSettings

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkCurveDebugUIModule.cpp, строка 324 · function

```
void FLiveLinkCurveDebugUIModule::RegisterSettings()
```

AST · строки 324–335

```
326 Ветка препроцессора — #if WITH_EDITOR
327   Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
329     Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "LiveLinkCurveDebugger", LOCTEXT("RuntimeSettingsName", "Live Link Curve Debugger"), LOCTEXT("RuntimeSettingsDescription", "Configure the Live Link Curve Debugger Plugin"), GetMutableDefault<ULiveLinkDebuggerSettings>())
```

<a id="sym-75852"></a>

## FLiveLinkCurveDebugUIModule::UnRegisterSettings

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkCurveDebugUIModule.cpp, строка 337 · function

```
void FLiveLinkCurveDebugUIModule::UnRegisterSettings()
```

AST · строки 337–345

```
339 Ветка препроцессора — #if WITH_EDITOR
340   Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
342     Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "LiveLinkCurveDebugger")
```

<a id="sym-75853"></a>

## IMPLEMENT_MODULE

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkCurveDebugUIModule.cpp, строка 348 · prototype

```
IMPLEMENT_MODULE(FLiveLinkCurveDebugUIModule,LiveLinkCurveDebugUI)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-75854"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkCurveDebugUIModule.cpp, строка 349 · prototype

```
DEFINE_LOG_CATEGORY(LogLiveLinkCurveDebugUI)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-75855"></a>

## FLiveLinkDebugCurveNodeBase::FLiveLinkDebugCurveNodeBase

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkDebugCurveNodeBase.cpp, строка 7 · function

```
FLiveLinkDebugCurveNodeBase::FLiveLinkDebugCurveNodeBase(FName InCurveName,float InCurveValue)
```

AST · строки 7–10

```
8 Инициализирует — : CurveName(InCurveName) , CurveValue(InCurveValue)
10 Пустое тело функции.
```

<a id="sym-75856"></a>

## FLiveLinkDebugCurveNodeBase::GetCurveFillColor

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkDebugCurveNodeBase.cpp, строка 12 · function

```
FSlateColor FLiveLinkDebugCurveNodeBase::GetCurveFillColor() const
```

AST · строки 12–21

```
14 Объявляет — const ULiveLinkDebuggerSettings* UISettings = GetDefault<ULiveLinkDebuggerSettings>(ULiveLinkDebuggerSettings::StaticClass());
15 Если (UISettings)
17   Возвращает UISettings->GetBarColorForCurveValue(CurveValue)
20 Возвращает FSlateColor(FLinearColor::Red)
```

<a id="sym-75857"></a>

## PrintErrorToScreen

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkDebuggerBlueprintLibrary.cpp, строка 11 · function

```
void PrintErrorToScreen(const FString & ErrorMessage)
```

AST · строки 11–16

```
13 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
14   Вызывает GEngine->AddOnScreenDebugMessage(INDEX_NONE, 3600.0f, FColor(255, 48, 16), *ErrorMessage)
```

<a id="sym-75858"></a>

## GetLiveLinkDebugModule

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkDebuggerBlueprintLibrary.cpp, строка 18 · function

```
ILiveLinkCurveDebugUIModule * GetLiveLinkDebugModule()
```

AST · строки 18–29

```
20 Объявляет — static const FString NoValidARCurveDebugModule_Warning = FString(TEXT("No valid ILiveLinkCurveDebugUIModule module loaded!"));
22 Объявляет — ILiveLinkCurveDebugUIModule* CurveDebugModule = FModuleManager::LoadModulePtr<ILiveLinkCurveDebugUIModule>("LiveLinkCurveDebugUI");
23 Если (nullptr == CurveDebugModule)
25   Вызывает PrintErrorToScreen(NoValidARCurveDebugModule_Warning)
28 Возвращает CurveDebugModule
```

<a id="sym-75859"></a>

## ULiveLinkDebuggerBlueprintLibrary::DisplayLiveLinkDebugger

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkDebuggerBlueprintLibrary.cpp, строка 31 · function

```
void ULiveLinkDebuggerBlueprintLibrary::DisplayLiveLinkDebugger(FString SubjectName)
```

AST · строки 31–38

```
33 Объявляет — ILiveLinkCurveDebugUIModule* CurveDebugModule = GetLiveLinkDebugModule();
34 Если (nullptr != CurveDebugModule)
36   Вызывает CurveDebugModule->DisplayLiveLinkCurveDebugUI(SubjectName)
```

<a id="sym-75860"></a>

## ULiveLinkDebuggerBlueprintLibrary::HideLiveLinkDebugger

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkDebuggerBlueprintLibrary.cpp, строка 40 · function

```
void ULiveLinkDebuggerBlueprintLibrary::HideLiveLinkDebugger()
```

AST · строки 40–47

```
42 Объявляет — ILiveLinkCurveDebugUIModule* CurveDebugModule = GetLiveLinkDebugModule();
43 Если (nullptr != CurveDebugModule)
45   Вызывает CurveDebugModule->HideLiveLinkCurveDebugUI()
```

<a id="sym-75861"></a>

## ULiveLinkDebuggerSettings::ULiveLinkDebuggerSettings

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkDebuggerSettings.cpp, строка 5 · function

```
ULiveLinkDebuggerSettings::ULiveLinkDebuggerSettings()
```

AST · строки 5–10

```
6 Инициализирует — : MinBarColor(FLinearColor(.05f, 0, 0, 1)) , MaxBarColor(FLinearColor(1.f, 0, 0, 1)) , DPIScaleMultiplier(2.5f)
9 Пустое тело функции.
```

<a id="sym-75862"></a>

## ULiveLinkDebuggerSettings::GetDPIScaleBasedOnSize

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkDebuggerSettings.cpp, строка 14 · function

```
float ULiveLinkDebuggerSettings::GetDPIScaleBasedOnSize(FIntPoint Size) const
```

AST · строки 14–24

```
17 Объявляет — const float AuthoredSize = 1440;
20 Объявляет — float EvalFloat = (float)Size.Y;
23 Возвращает ((EvalFloat / AuthoredSize) * DPIScaleMultiplier)
```

<a id="sym-75863"></a>

## ULiveLinkDebuggerSettings::GetBarColorForCurveValue

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/LiveLinkDebuggerSettings.cpp, строка 26 · function

```
FSlateColor ULiveLinkDebuggerSettings::GetBarColorForCurveValue(float CurveValue) const
```

AST · строки 26–34

```
28 Объявляет — FLinearColor MinColor = MinBarColor.GetSpecifiedColor();
29 Объявляет — FLinearColor MaxColor = MaxBarColor.GetSpecifiedColor();
31 Объявляет — FLinearColor LerpedColor = FMath::Lerp(MinColor, MaxColor, CurveValue);
33 Возвращает FSlateColor(LerpedColor)
```

<a id="sym-75864"></a>

## SLiveLinkCurveDebugUI::Construct

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/SLiveLinkCurveDebugUI.cpp, строка 22 · function

```
void SLiveLinkCurveDebugUI::Construct(const FArguments & InArgs)
```

AST · строки 22–92

```
24 Записывает в this->UpdateRate значение InArgs._UpdateRate
25 Записывает в this->OnSubjectNameChanged значение InArgs._OnSubjectNameChanged
27 Записывает в CachedLiveLinkSubjectName значение InArgs._InitialLiveLinkSubjectName
30 Записывает в CachedLiveLinkClient значение nullptr
31 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
32 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
34   Записывает в CachedLiveLinkClient значение &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName)
35   Вызывает ensureAlwaysMsgf((nullptr != CachedLiveLinkClient), TEXT("No valid LiveLinkClient when trying to use a SLiveLinkCurveDebugUI! LiveLinkCurveDebugUI requires LiveLinkClient!"))
38 Объявляет — const EVisibility LiveLinkSubjectHeaderVis = InArgs._ShowLiveLinkSubjectNameHeader ? EVisibility::Visible : EVisibility::Collapsed;
40 Вызывает SUserWidget::Construct(SUserWidget::FArguments() [ SNew(SDPIScaler) .DPIScale(InArgs._DPIScale) [ SNew(SSafeZone) [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Fill) .AutoHeight() [ SNew(STextBlock) .Text(this, &SLiveLinkCurveDebugUI::GetLiveLinkSubjectNameHeader) .ColorAndOpacity(FLinearColor(.8f, .8f, .8f, 1.0f)) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 10)) .Visibility(LiveLinkSubjectHeaderVis) ] +SVerticalBox::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Fill) [ SNew(SBorder) [ SAssignNew(DebugListView, SListView<TSharedPtr<FLiveLinkDebugCurveNodeBase>>) .ListItemsSource(&CurveData) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SLiveLinkCurveDebugUI::GenerateListRow) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column(SLiveLinkCurveDebugUIListItem::NAME_CurveName) .DefaultLabel(LOCTEXT("CurveName","Curve Name")) .FillWidth(.15f) + SHeaderRow::Column(SLiveLinkCurveDebugUIListItem::NAME_CurveValue) .DefaultLabel(LOCTEXT("CurveValue", "Curve Value")) .FillWidth(.85f) ) ] ] ] ] ])
90 Вызывает UpdateCurveData()
91 Записывает в NextUpdateTime значение static_cast<double>(UpdateRate) + FSlateApplication::Get().GetCurrentTime()
```

<a id="sym-75865"></a>

## SLiveLinkCurveDebugUI::GenerateListRow

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/SLiveLinkCurveDebugUI.cpp, строка 94 · function

```
TSharedRef<ITableRow> SLiveLinkCurveDebugUI::GenerateListRow(TSharedPtr<FLiveLinkDebugCurveNodeBase> InItem,const TSharedRef<STableViewBase> & InOwningTable)
```

AST · строки 94–98

```
96 Возвращает SNew(SLiveLinkCurveDebugUIListItem, InOwningTable) .CurveInfo(InItem)
```

<a id="sym-75866"></a>

## SLiveLinkCurveDebugUI::Tick

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/SLiveLinkCurveDebugUI.cpp, строка 100 · function

```
void SLiveLinkCurveDebugUI::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 100–115

```
102 Если (DebugListView.IsValid())
104   Объявляет — const double CurrentTime = FSlateApplication::Get().GetCurrentTime();
105   Если (CurrentTime > NextUpdateTime)
107     Вызывает UpdateCurveData()
108     Записывает в NextUpdateTime значение static_cast<double>(UpdateRate) + CurrentTime
110     Вызывает DebugListView->RequestListRefresh()
114 Вызывает SUserWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-75867"></a>

## SLiveLinkCurveDebugUI::UpdateCurveData

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/SLiveLinkCurveDebugUI.cpp, строка 117 · function

```
void SLiveLinkCurveDebugUI::UpdateCurveData()
```

AST · строки 117–157

```
119 Вызывает CurveData.Reset()
122 Если (!CachedLiveLinkSubjectName.IsValid() || CachedLiveLinkSubjectName.IsNone())
124   Вызывает ChangeToNextValidLiveLinkSubjectName()
127 Если (ensureMsgf((nullptr!= CachedLiveLinkClient), TEXT("No valid LiveLinkClient! Can not update curve data for LiveLinkCurveDebugUI")))
129   Объявляет — bool bDataIsValid = false;
130   Объявляет — FLiveLinkSubjectFrameData SubjectData;
131   Если (CachedLiveLinkClient->EvaluateFrame_AnyThread(CachedLiveLinkSubjectName, ULiveLinkBasicRole::StaticClass(), SubjectData))
133     Объявляет — FLiveLinkBaseStaticData* StaticData = SubjectData.StaticData.Cast<FLiveLinkBaseStaticData>();
134     Объявляет — FLiveLinkBaseFrameData* FrameData = SubjectData.FrameData.Cast<FLiveLinkBaseFrameData>();
136     Если (StaticData && FrameData && StaticData->PropertyNames.Num() && FrameData->PropertyValues.Num() == StaticData->PropertyNames.Num())
138       Записывает в bDataIsValid значение true
140       Объявляет — int32 PropertyNum = StaticData->PropertyNames.Num();
141       Цикл — for (int CurveIndex = 0; CurveIndex < PropertyNum; ++CurveIndex)
143         Вызывает CurveData.Add(MakeShared<FLiveLinkDebugCurveNodeBase>(StaticData->PropertyNames[CurveIndex], FrameData->PropertyValues[CurveIndex]))
149   Если (!bDataIsValid)
151     Вызывает CurveData.Reset()
153     Объявляет — const FText NoCurvesText = LOCTEXT("NoCurvesForSubject", "No Curve Data");
154     Вызывает CurveData.Add(MakeShareable<FLiveLinkDebugCurveNodeBase>(new FLiveLinkDebugCurveNodeBase(*NoCurvesText.ToString(), 0.0f)))
```

<a id="sym-75868"></a>

## SLiveLinkCurveDebugUI::ChangeToNextValidLiveLinkSubjectName

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/SLiveLinkCurveDebugUI.cpp, строка 159 · function

```
void SLiveLinkCurveDebugUI::ChangeToNextValidLiveLinkSubjectName()
```

AST · строки 159–171

```
161 Если (nullptr != CachedLiveLinkClient)
163   Объявляет — TArray<FLiveLinkSubjectKey> ActiveSubjects = CachedLiveLinkClient->GetSubjects(false, true);
164   Объявляет — int32 FoundIndex = ActiveSubjects.IndexOfByPredicate([this](const FLiveLinkSubjectKey& Other) { return Other.SubjectName == CachedLiveLinkSubjectName; });
165   Объявляет — int32 NewIndex = ActiveSubjects.IsValidIndex(FoundIndex + 1) ? FoundIndex + 1 : 0;
166   Если (ActiveSubjects.IsValidIndex(NewIndex))
168     Вызывает SetLiveLinkSubjectName(ActiveSubjects[NewIndex].SubjectName)
```

<a id="sym-75869"></a>

## SLiveLinkCurveDebugUI::ChangeToNextValidLiveLinkSubjectName::__anon23421e890102

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/SLiveLinkCurveDebugUI.cpp, строка 164 · function

```
SLiveLinkCurveDebugUI::ChangeToNextValidLiveLinkSubjectName::__anon23421e890102(const FLiveLinkSubjectKey& Other)
```

Лямбда AST · строки 164–164

```
164 Захват лямбды — [this]
164 Возвращает Other.SubjectName == CachedLiveLinkSubjectName
```

<a id="sym-75870"></a>

## SLiveLinkCurveDebugUI::GetAllSubjectNames

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/SLiveLinkCurveDebugUI.cpp, строка 173 · function

```
void SLiveLinkCurveDebugUI::GetAllSubjectNames(TArray<FName> & OutSubjectNames) const
```

AST · строки 173–186

```
175 Вызывает OutSubjectNames.Reset()
177 Если (ensureAlwaysMsgf(CachedLiveLinkClient, TEXT("No valid CachedLiveLinkClient when attempting to use SLiveLinkCurveDebugUI::GetAllSubjectNames! The SLiveLinkCurveDebugUI should always have a cached live link client!")))
179   Объявляет — TArray<FLiveLinkSubjectKey> ActiveSubjects = CachedLiveLinkClient->GetSubjects(false, true);
180   Вызывает OutSubjectNames.Reset(OutSubjectNames.Num())
181   Перебор — for (const FLiveLinkSubjectKey& SubjectKey : ActiveSubjects)
183     Вызывает OutSubjectNames.Add(SubjectKey.SubjectName)
```

<a id="sym-75871"></a>

## SLiveLinkCurveDebugUI::SetLiveLinkSubjectName

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/SLiveLinkCurveDebugUI.cpp, строка 188 · function

```
void SLiveLinkCurveDebugUI::SetLiveLinkSubjectName(FName SubjectName)
```

AST · строки 188–203

```
190 Если (SubjectName != CachedLiveLinkSubjectName)
192   Записывает в CachedLiveLinkSubjectName значение SubjectName
193   Вызывает UE_LOGF(LogLiveLinkCurveDebugUI, Display, "Set LiveLinkSubjectName: %ls", *CachedLiveLinkSubjectName.ToString())
196   Записывает в NextUpdateTime значение FSlateApplication::Get().GetCurrentTime()
198   Если (OnSubjectNameChanged.IsBound())
200     Вызывает OnSubjectNameChanged.Execute(CachedLiveLinkSubjectName)
```

<a id="sym-75872"></a>

## SLiveLinkCurveDebugUI::GetLiveLinkSubjectNameHeader

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/SLiveLinkCurveDebugUI.cpp, строка 205 · function

```
FText SLiveLinkCurveDebugUI::GetLiveLinkSubjectNameHeader() const
```

AST · строки 205–208

```
207 Возвращает FText::Format(LOCTEXT("LiveLinkSubjectNameHeader", "Currently Viewing: {0}"), FText::FromName(CachedLiveLinkSubjectName))
```

<a id="sym-75873"></a>

## SLiveLinkCurveDebugUI::New

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/SLiveLinkCurveDebugUI.cpp, строка 210 · function

```
TSharedRef<SLiveLinkCurveDebugUI> SLiveLinkCurveDebugUI::New()
```

AST · строки 210–213

```
212 Возвращает MakeShareable(new SLiveLinkCurveDebugUI())
```

<a id="sym-75874"></a>

## SLiveLinkCurveDebugUIListItem::Construct

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/SLiveLinkCurveDebugUIListItem.cpp, строка 14 · function

```
void SLiveLinkCurveDebugUIListItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 14–22

```
16 Записывает в this->CurveInfo значение InArgs._CurveInfo
17 Вызывает this->SetPadding(0)
19 Вызывает ensureAlwaysMsgf(CurveInfo.IsValid(), TEXT("Attempt to create SLiveLinkCurveDebugUIListItem with invalid CurveInfo!"))
21 Вызывает SMultiColumnTableRow<TSharedPtr<FLiveLinkDebugCurveNodeBase>>::Construct(SMultiColumnTableRow<TSharedPtr<FLiveLinkDebugCurveNodeBase>>::FArguments().Padding(0), InOwnerTableView)
```

<a id="sym-75875"></a>

## SLiveLinkCurveDebugUIListItem::GenerateWidgetForColumn

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/SLiveLinkCurveDebugUIListItem.cpp, строка 24 · function

```
TSharedRef<SWidget> SLiveLinkCurveDebugUIListItem::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 24–58

```
26 Если (ColumnName == NAME_CurveName)
28   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SLiveLinkCurveDebugUIListItem::GetCurveName) .ColorAndOpacity(FLinearColor(.8f,.8f,.8f,1.0f)) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 10)) ]
41 Иначе
41   Если (ColumnName == NAME_CurveValue)
43     Возвращает SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(0.0f, 0.0f)) [ SNew(SProgressBar) .Percent(this, &SLiveLinkCurveDebugUIListItem::GetCurveValue) .FillColorAndOpacity(this, &SLiveLinkCurveDebugUIListItem::GetProgressFillColor) .BackgroundImage(GetProgressBackgroundImage()) ]
54   Иначе
56     Возвращает SNullWidget::NullWidget
```

<a id="sym-75876"></a>

## SLiveLinkCurveDebugUIListItem::GetCurveName

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/SLiveLinkCurveDebugUIListItem.cpp, строка 60 · function

```
FText SLiveLinkCurveDebugUIListItem::GetCurveName() const
```

AST · строки 60–68

```
62 Если (ensureAlwaysMsgf(CurveInfo.IsValid(), TEXT("Invalid Curve Info in the LiveLinkCurveDebugUI! This means a SLiveLinkCurveDebugUIListItem widget was created without valid data!")))
64   Возвращает CurveInfo->GetCurveName()
67 Возвращает FText()
```

<a id="sym-75877"></a>

## SLiveLinkCurveDebugUIListItem::GetCurveValue

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/SLiveLinkCurveDebugUIListItem.cpp, строка 70 · function

```
TOptional<float> SLiveLinkCurveDebugUIListItem::GetCurveValue() const
```

AST · строки 70–80

```
72 Если (ensureAlwaysMsgf(CurveInfo.IsValid(), TEXT("Invalid Curve Info in the LiveLinkCurveDebugUI! This means a SLiveLinkCurveDebugUIListItem widget was created without valid data!")))
74   Объявляет — TOptional<float> OpFloat;
75   Вызывает OpFloat.Emplace(CurveInfo->GetCurveValue())
76   Возвращает OpFloat
79 Возвращает TOptional<float>()
```

<a id="sym-75878"></a>

## SLiveLinkCurveDebugUIListItem::GetProgressFillColor

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/SLiveLinkCurveDebugUIListItem.cpp, строка 82 · function

```
FSlateColor SLiveLinkCurveDebugUIListItem::GetProgressFillColor() const
```

AST · строки 82–90

```
84 Если (ensureAlwaysMsgf(CurveInfo.IsValid(), TEXT("Invalid Curve Info in the LiveLinkCurveDebugUI! This means a SLiveLinkCurveDebugUIListItem widget was created without valid data!")))
86   Возвращает CurveInfo->GetCurveFillColor()
89 Возвращает FSlateColor()
```

<a id="sym-75879"></a>

## SLiveLinkCurveDebugUIListItem::GetProgressBackgroundImage

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/SLiveLinkCurveDebugUIListItem.cpp, строка 92 · function

```
const FSlateBrush * SLiveLinkCurveDebugUIListItem::GetProgressBackgroundImage() const
```

AST · строки 92–97

```
95 Объявляет — static FSlateColorBrush ColorBrush(FLinearColor(0, 0, 0, 0));
96 Возвращает &ColorBrush
```

<a id="sym-75880"></a>

## SLiveLinkCurveDebugUITab::Construct

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/SLiveLinkCurveDebugUITab.cpp, строка 13 · function

```
void SLiveLinkCurveDebugUITab::Construct(const FArguments & InArgs)
```

AST · строки 13–64

```
15 Вызывает SDockTab::Construct( SDockTab::FArguments() .TabRole(ETabRole::NomadTab) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Top) .AutoHeight() .Padding(5,5) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("LiveLinkSubjectName","Live Link Subject Name:")) .Font(FCoreStyle::GetDefaultFontStyle("Regular",12)) ] +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(SubjectNameComboBox, SComboBox<TSharedPtr<FString>>) .OptionsSource(&SubjectNames) .OnGenerateWidget(this, &SLiveLinkCurveDebugUITab::MakeComboButtonItemWidget) .OnSelectionChanged(this, &SLiveLinkCurveDebugUITab::OnSelectionChanged) .OnComboBoxOpening(this, &SLiveLinkCurveDebugUITab::OnSubjectNameComboBoxOpened) [ SNew(STextBlock) .Text(this, &SLiveLinkCurveDebugUITab::GetSelectedSubjectName) ] ] ] + SVerticalBox::Slot() .VAlign(VAlign_Fill) .Padding(5,5) [ SAssignNew(MyDebugUI, SLiveLinkCurveDebugUI) .InitialLiveLinkSubjectName(InArgs._InitialLiveLinkSubjectName) .OnSubjectNameChanged(this, &SLiveLinkCurveDebugUITab::UpdateSubjectNameEditor) .DPIScale(1.0f) // For the tab we are just using seperate 1.0 DPI as its a seperate window .ShowLiveLinkSubjectNameHeader(false) // Don't want to show the header as we already show this information in our above SubjectName box ] ])
63 Вызывает SetLiveLinkSubjectName(InArgs._InitialLiveLinkSubjectName)
```

<a id="sym-75881"></a>

## SLiveLinkCurveDebugUITab::UpdateSubjectNameEditor

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/SLiveLinkCurveDebugUITab.cpp, строка 66 · function

```
void SLiveLinkCurveDebugUITab::UpdateSubjectNameEditor(FName SubjectName)
```

AST · строки 66–70

```
68 Записывает в CurrentSelectedSubjectName значение MakeShareable(new FString(SubjectName.ToString()))
69 Вызывает RefreshSubjectNames()
```

<a id="sym-75882"></a>

## SLiveLinkCurveDebugUITab::SetLiveLinkSubjectName

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/SLiveLinkCurveDebugUITab.cpp, строка 72 · function

```
void SLiveLinkCurveDebugUITab::SetLiveLinkSubjectName(FName SubjectName)
```

AST · строки 72–80

```
74 Записывает в CurrentSelectedSubjectName значение MakeShareable(new FString(SubjectName.ToString()))
76 Если (MyDebugUI.IsValid())
78   Вызывает MyDebugUI->SetLiveLinkSubjectName(SubjectName)
```

<a id="sym-75883"></a>

## SLiveLinkCurveDebugUITab::OnSelectionChanged

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/SLiveLinkCurveDebugUITab.cpp, строка 82 · function

```
void SLiveLinkCurveDebugUITab::OnSelectionChanged(TSharedPtr<FString> StringItem,ESelectInfo::Type SelectInfo)
```

AST · строки 82–88

```
84 Если (StringItem.IsValid())
86   Вызывает SetLiveLinkSubjectName(FName(**StringItem))
```

<a id="sym-75884"></a>

## SLiveLinkCurveDebugUITab::MakeComboButtonItemWidget

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/SLiveLinkCurveDebugUITab.cpp, строка 90 · function

```
TSharedRef<SWidget> SLiveLinkCurveDebugUITab::MakeComboButtonItemWidget(TSharedPtr<FString> StringItem)
```

AST · строки 90–94

```
92 Возвращает SNew(STextBlock) .Text(FText::FromString(*StringItem))
```

<a id="sym-75885"></a>

## SLiveLinkCurveDebugUITab::GetSelectedSubjectName

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/SLiveLinkCurveDebugUITab.cpp, строка 96 · function

```
FText SLiveLinkCurveDebugUITab::GetSelectedSubjectName() const
```

AST · строки 96–99

```
98 Возвращает CurrentSelectedSubjectName.IsValid() ? FText::FromString(*CurrentSelectedSubjectName) : FText()
```

<a id="sym-75886"></a>

## SLiveLinkCurveDebugUITab::OnSubjectNameComboBoxOpened

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/SLiveLinkCurveDebugUITab.cpp, строка 101 · function

```
void SLiveLinkCurveDebugUITab::OnSubjectNameComboBoxOpened()
```

Передаёт управление RefreshSubjectNames без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает RefreshSubjectNames()
```

<a id="sym-75887"></a>

## SLiveLinkCurveDebugUITab::RefreshSubjectNames

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Private/SLiveLinkCurveDebugUITab.cpp, строка 106 · function

```
void SLiveLinkCurveDebugUITab::RefreshSubjectNames()
```

AST · строки 106–132

```
109 Вызывает SubjectNames.Reset()
111 Если (MyDebugUI.IsValid())
113   Объявляет — TArray<FName> GatheredSubjectNames;
114   Вызывает MyDebugUI->GetAllSubjectNames(GatheredSubjectNames)
116   Перебор — for (FName SubjectName : GatheredSubjectNames)
118     Вызывает SubjectNames.Add(MakeShareable(new FString(SubjectName.ToString())))
123 Если (!SubjectNames.Find(CurrentSelectedSubjectName))
125   Вызывает SubjectNames.Add(CurrentSelectedSubjectName)
128 Если (SubjectNameComboBox.IsValid())
130   Вызывает SubjectNameComboBox->RefreshOptions()
```

<a id="sym-75888"></a>

## ILiveLinkCurveDebugUIModule::DisplayLiveLinkCurveDebugUI

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/ILiveLinkCurveDebugUIModule.h, строка 19 · prototype

```
void ILiveLinkCurveDebugUIModule::DisplayLiveLinkCurveDebugUI(FString & LiveLinkSubjectName)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-75889"></a>

## ILiveLinkCurveDebugUIModule::HideLiveLinkCurveDebugUI

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/ILiveLinkCurveDebugUIModule.h, строка 23 · prototype

```
void ILiveLinkCurveDebugUIModule::HideLiveLinkCurveDebugUI()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-75890"></a>

## ILiveLinkCurveDebugUIModule::RegisterTabSpawner

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/ILiveLinkCurveDebugUIModule.h, строка 30 · prototype

```
void ILiveLinkCurveDebugUIModule::RegisterTabSpawner()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-75891"></a>

## ILiveLinkCurveDebugUIModule::UnregisterTabSpawner

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/ILiveLinkCurveDebugUIModule.h, строка 33 · prototype

```
void ILiveLinkCurveDebugUIModule::UnregisterTabSpawner()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-75892"></a>

## ILiveLinkCurveDebugUIModule::~ILiveLinkCurveDebugUIModule

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/ILiveLinkCurveDebugUIModule.h, строка 38 · function

```
ILiveLinkCurveDebugUIModule::~ILiveLinkCurveDebugUIModule()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-75893"></a>

## FLiveLinkCurveDebugUIModule::Exec

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkCurveDebugUIModule.h, строка 21 · prototype

```
bool FLiveLinkCurveDebugUIModule::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0076.md#sym-75834)

Комментарий исходника

```
FSelfRegisteringExec interface
```

<a id="sym-75894"></a>

## FLiveLinkCurveDebugUIModule::StartupModule

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkCurveDebugUIModule.h, строка 24 · prototype

```
void FLiveLinkCurveDebugUIModule::StartupModule()
```

[Разбор связанной реализации](symbols-0076.md#sym-75840)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-75895"></a>

## FLiveLinkCurveDebugUIModule::ShutdownModule

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkCurveDebugUIModule.h, строка 25 · prototype

```
void FLiveLinkCurveDebugUIModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0076.md#sym-75841)

<a id="sym-75896"></a>

## FLiveLinkCurveDebugUIModule::DisplayLiveLinkCurveDebugUI

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkCurveDebugUIModule.h, строка 28 · prototype

```
void FLiveLinkCurveDebugUIModule::DisplayLiveLinkCurveDebugUI(FString & LiveLinkSubjectName)
```

[Разбор связанной реализации](symbols-0076.md#sym-75835)

Комментарий исходника

```
Functions to control UI
```

<a id="sym-75897"></a>

## FLiveLinkCurveDebugUIModule::HideLiveLinkCurveDebugUI

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkCurveDebugUIModule.h, строка 29 · prototype

```
void FLiveLinkCurveDebugUIModule::HideLiveLinkCurveDebugUI()
```

[Разбор связанной реализации](symbols-0076.md#sym-75836)

<a id="sym-75898"></a>

## FLiveLinkCurveDebugUIModule::RegisterTabSpawner

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkCurveDebugUIModule.h, строка 33 · prototype

```
void FLiveLinkCurveDebugUIModule::RegisterTabSpawner()
```

[Разбор связанной реализации](symbols-0076.md#sym-75837)

Комментарий исходника

```
Our hooks into the Tab Spawn system
```

<a id="sym-75899"></a>

## FLiveLinkCurveDebugUIModule::UnregisterTabSpawner

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkCurveDebugUIModule.h, строка 34 · prototype

```
void FLiveLinkCurveDebugUIModule::UnregisterTabSpawner()
```

[Разбор связанной реализации](symbols-0076.md#sym-75838)

<a id="sym-75900"></a>

## FLiveLinkCurveDebugUIModule::RegisterSettings

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkCurveDebugUIModule.h, строка 36 · prototype

```
void FLiveLinkCurveDebugUIModule::RegisterSettings()
```

[Разбор связанной реализации](symbols-0076.md#sym-75851)

<a id="sym-75901"></a>

## FLiveLinkCurveDebugUIModule::UnRegisterSettings

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkCurveDebugUIModule.h, строка 37 · prototype

```
void FLiveLinkCurveDebugUIModule::UnRegisterSettings()
```

[Разбор связанной реализации](symbols-0076.md#sym-75852)

<a id="sym-75902"></a>

## FLiveLinkCurveDebugUIModule::DisplayThroughTab

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkCurveDebugUIModule.h, строка 40 · prototype

```
void FLiveLinkCurveDebugUIModule::DisplayThroughTab()
```

[Разбор связанной реализации](symbols-0076.md#sym-75842)

Комментарий исходника

```
Functions that do the real work of displaying the UI appropriately
```

<a id="sym-75903"></a>

## FLiveLinkCurveDebugUIModule::DisplayThroughViewportAdd

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkCurveDebugUIModule.h, строка 41 · prototype

```
void FLiveLinkCurveDebugUIModule::DisplayThroughViewportAdd()
```

[Разбор связанной реализации](symbols-0076.md#sym-75845)

<a id="sym-75904"></a>

## FLiveLinkCurveDebugUIModule::SwitchToNextLiveLinkSubject

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkCurveDebugUIModule.h, строка 43 · prototype

```
void FLiveLinkCurveDebugUIModule::SwitchToNextLiveLinkSubject()
```

[Разбор связанной реализации](symbols-0076.md#sym-75850)

<a id="sym-75905"></a>

## FLiveLinkCurveDebugUIModule::CreateDebugWidget

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkCurveDebugUIModule.h, строка 46 · prototype

```
TSharedPtr<SLiveLinkCurveDebugUI> FLiveLinkCurveDebugUIModule::CreateDebugWidget()
```

[Разбор связанной реализации](symbols-0076.md#sym-75843)

Комментарий исходника

```
Functions to create what is needed internally
```

<a id="sym-75906"></a>

## FLiveLinkCurveDebugUIModule::MakeLiveLinkCurveDebugTab

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkCurveDebugUIModule.h, строка 47 · prototype

```
TSharedRef<SDockTab> FLiveLinkCurveDebugUIModule::MakeLiveLinkCurveDebugTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0076.md#sym-75839)

<a id="sym-75907"></a>

## FLiveLinkCurveDebugUIModule::GetWorldForDebugUIModule

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkCurveDebugUIModule.h, строка 50 · prototype

```
UWorld * FLiveLinkCurveDebugUIModule::GetWorldForDebugUIModule()
```

[Разбор связанной реализации](symbols-0076.md#sym-75848)

Комментарий исходника

```
Needed so we can spawn in a UUserWidget in this world
```

<a id="sym-75908"></a>

## FLiveLinkCurveDebugUIModule::GetGameViewportClientForDebugUIModule

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkCurveDebugUIModule.h, строка 51 · prototype

```
UGameViewportClient * FLiveLinkCurveDebugUIModule::GetGameViewportClientForDebugUIModule()
```

[Разбор связанной реализации](symbols-0076.md#sym-75849)

<a id="sym-75909"></a>

## FLiveLinkCurveDebugUIModule::AddWidgetToViewport

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkCurveDebugUIModule.h, строка 54 · prototype

```
bool FLiveLinkCurveDebugUIModule::AddWidgetToViewport()
```

[Разбор связанной реализации](symbols-0076.md#sym-75846)

Комментарий исходника

```
Adds/Removes our stored LiveLinkUserWidget to the viewport of the first local player
```

<a id="sym-75910"></a>

## FLiveLinkCurveDebugUIModule::RemoveWidgetFromViewport

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkCurveDebugUIModule.h, строка 55 · prototype

```
void FLiveLinkCurveDebugUIModule::RemoveWidgetFromViewport()
```

[Разбор связанной реализации](symbols-0076.md#sym-75847)

<a id="sym-75911"></a>

## FLiveLinkCurveDebugUIModule::GetDPIScaleFromSettings

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkCurveDebugUIModule.h, строка 57 · prototype

```
float FLiveLinkCurveDebugUIModule::GetDPIScaleFromSettings()
```

[Разбор связанной реализации](symbols-0076.md#sym-75844)

<a id="sym-75912"></a>

## FLiveLinkDebugCurveNodeBase::FLiveLinkDebugCurveNodeBase

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkDebugCurveNodeBase.h, строка 12 · prototype

```
FLiveLinkDebugCurveNodeBase::FLiveLinkDebugCurveNodeBase(FName InCurveName,float InCurveValue)
```

[Разбор связанной реализации](symbols-0076.md#sym-75855)

<a id="sym-75913"></a>

## FLiveLinkDebugCurveNodeBase::~FLiveLinkDebugCurveNodeBase

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkDebugCurveNodeBase.h, строка 13 · function

```
FLiveLinkDebugCurveNodeBase::~FLiveLinkDebugCurveNodeBase()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-75914"></a>

## FLiveLinkDebugCurveNodeBase::GetCurveName

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkDebugCurveNodeBase.h, строка 16 · function

```
FText FLiveLinkDebugCurveNodeBase::GetCurveName() const
```

Возвращает результат FText::FromName с аргументами CurveName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает FText::FromName(CurveName)
```

<a id="sym-75915"></a>

## FLiveLinkDebugCurveNodeBase::GetCurveValue

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkDebugCurveNodeBase.h, строка 19 · function

```
float FLiveLinkDebugCurveNodeBase::GetCurveValue() const
```

AST · строки 19–19

```
19 Возвращает CurveValue
```

<a id="sym-75916"></a>

## FLiveLinkDebugCurveNodeBase::GetCurveFillColor

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkDebugCurveNodeBase.h, строка 22 · prototype

```
FSlateColor FLiveLinkDebugCurveNodeBase::GetCurveFillColor() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75856)

Комментарий исходника

```
Color we should set the progress fill bar to be when rendering debug info for this curve
```

<a id="sym-75917"></a>

## ULiveLinkDebuggerBlueprintLibrary::DisplayLiveLinkDebugger

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkDebuggerBlueprintLibrary.h, строка 15 · prototype

```
void ULiveLinkDebuggerBlueprintLibrary::DisplayLiveLinkDebugger(FString SubjectName)
```

[Разбор связанной реализации](symbols-0076.md#sym-75859)

<a id="sym-75918"></a>

## ULiveLinkDebuggerBlueprintLibrary::HideLiveLinkDebugger

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkDebuggerBlueprintLibrary.h, строка 18 · prototype

```
void ULiveLinkDebuggerBlueprintLibrary::HideLiveLinkDebugger()
```

[Разбор связанной реализации](symbols-0076.md#sym-75860)

<a id="sym-75919"></a>

## ULiveLinkDebuggerSettings::ULiveLinkDebuggerSettings

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkDebuggerSettings.h, строка 21 · prototype

```
ULiveLinkDebuggerSettings::ULiveLinkDebuggerSettings()
```

[Разбор связанной реализации](symbols-0076.md#sym-75861)

<a id="sym-75920"></a>

## ULiveLinkDebuggerSettings::GetDPIScaleBasedOnSize

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkDebuggerSettings.h, строка 43 · prototype

```
float ULiveLinkDebuggerSettings::GetDPIScaleBasedOnSize(FIntPoint Size) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75862)

<a id="sym-75921"></a>

## ULiveLinkDebuggerSettings::GetBarColorForCurveValue

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/LiveLinkDebuggerSettings.h, строка 46 · prototype

```
FSlateColor ULiveLinkDebuggerSettings::GetBarColorForCurveValue(float CurveValue) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75863)

<a id="sym-75922"></a>

## SLiveLinkCurveDebugUI::DECLARE_DELEGATE_OneParam

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/SLiveLinkCurveDebugUI.h, строка 19 · prototype

```
SLiveLinkCurveDebugUI::DECLARE_DELEGATE_OneParam(FOnSubjectNameChanged,FName)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSubjectNameChanged,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-75923"></a>

## SLiveLinkCurveDebugUI::SLATE_USER_ARGS

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/SLiveLinkCurveDebugUI.h, строка 21 · function

```
SLiveLinkCurveDebugUI::SLATE_USER_ARGS(SLiveLinkCurveDebugUI)
```

AST · строки 21–26

```
22 Инициализирует — : _DPIScale(1.0f) , _InitialLiveLinkSubjectName(FName()) , _UpdateRate(0.0f) , _ShowLiveLinkSubjectNameHeader(true)
26 Пустое тело функции.
```

<a id="sym-75924"></a>

## SLiveLinkCurveDebugUI::SLATE_ARGUMENT

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/SLiveLinkCurveDebugUI.h, строка 27 · prototype

```
SLiveLinkCurveDebugUI::SLATE_ARGUMENT(float,DPIScale)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-75925"></a>

## SLiveLinkCurveDebugUI::Tick

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/SLiveLinkCurveDebugUI.h, строка 38 · prototype

```
void SLiveLinkCurveDebugUI::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0076.md#sym-75866)

<a id="sym-75926"></a>

## SLiveLinkCurveDebugUI::SetLiveLinkSubjectName

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/SLiveLinkCurveDebugUI.h, строка 40 · prototype

```
void SLiveLinkCurveDebugUI::SetLiveLinkSubjectName(FName SubjectName)
```

[Разбор связанной реализации](symbols-0076.md#sym-75871)

<a id="sym-75927"></a>

## SLiveLinkCurveDebugUI::GetAllSubjectNames

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/SLiveLinkCurveDebugUI.h, строка 43 · prototype

```
void SLiveLinkCurveDebugUI::GetAllSubjectNames(TArray<FName> & OutSubjectNames) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75870)

Комментарий исходника

```
Gets all current LiveLink subject names from our internal LiveLink client and stores it in the OutSubjectNames parameter. Clears OutSubjectNames if no SubjectNames are found!
```

<a id="sym-75928"></a>

## SLiveLinkCurveDebugUI::ChangeToNextValidLiveLinkSubjectName

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/SLiveLinkCurveDebugUI.h, строка 47 · prototype

```
void SLiveLinkCurveDebugUI::ChangeToNextValidLiveLinkSubjectName()
```

[Разбор связанной реализации](symbols-0076.md#sym-75868)

Комментарий исходника

```
If we don't have a suplied CachedLiveLinkSubjectName, we try to pull it from LiveLink by looking at
All available subjects and picking the first one we find with curves to supply
```

<a id="sym-75929"></a>

## SLiveLinkCurveDebugUI::GetLiveLinkSubjectNameHeader

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/SLiveLinkCurveDebugUI.h, строка 50 · prototype

```
FText SLiveLinkCurveDebugUI::GetLiveLinkSubjectNameHeader() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75872)

<a id="sym-75930"></a>

## SLiveLinkCurveDebugUI::UpdateCurveData

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/SLiveLinkCurveDebugUI.h, строка 52 · prototype

```
void SLiveLinkCurveDebugUI::UpdateCurveData()
```

[Разбор связанной реализации](symbols-0076.md#sym-75867)

<a id="sym-75931"></a>

## SLiveLinkCurveDebugUI::GenerateListRow

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/SLiveLinkCurveDebugUI.h, строка 55 · prototype

```
TSharedRef<ITableRow> SLiveLinkCurveDebugUI::GenerateListRow(TSharedPtr<FLiveLinkDebugCurveNodeBase> InItem,const TSharedRef<STableViewBase> & InOwningTable)
```

[Разбор связанной реализации](symbols-0076.md#sym-75865)

Комментарий исходника

```
Called by the list view to generate a row widget from the supplied data
```

<a id="sym-75932"></a>

## SLiveLinkCurveDebugUIListItem::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/SLiveLinkCurveDebugUIListItem.h, строка 19 · function

```
SLiveLinkCurveDebugUIListItem::SLATE_BEGIN_ARGS(SLiveLinkCurveDebugUIListItem)
```

AST · строки 19–21

```
20 Инициализирует — : _CurveInfo()
21 Пустое тело функции.
```

<a id="sym-75933"></a>

## SLiveLinkCurveDebugUIListItem::Construct

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/SLiveLinkCurveDebugUIListItem.h, строка 29 · prototype

```
void SLiveLinkCurveDebugUIListItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-0076.md#sym-75874)

<a id="sym-75934"></a>

## SLiveLinkCurveDebugUIListItem::GetCurveName

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/SLiveLinkCurveDebugUIListItem.h, строка 31 · prototype

```
FText SLiveLinkCurveDebugUIListItem::GetCurveName() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75876)

<a id="sym-75935"></a>

## SLiveLinkCurveDebugUIListItem::GetCurveValue

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/SLiveLinkCurveDebugUIListItem.h, строка 33 · prototype

```
TOptional<float> SLiveLinkCurveDebugUIListItem::GetCurveValue() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75877)

<a id="sym-75936"></a>

## SLiveLinkCurveDebugUIListItem::GetProgressFillColor

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/SLiveLinkCurveDebugUIListItem.h, строка 35 · prototype

```
FSlateColor SLiveLinkCurveDebugUIListItem::GetProgressFillColor() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75878)

<a id="sym-75937"></a>

## SLiveLinkCurveDebugUIListItem::GetProgressBackgroundImage

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/SLiveLinkCurveDebugUIListItem.h, строка 37 · prototype

```
const FSlateBrush * SLiveLinkCurveDebugUIListItem::GetProgressBackgroundImage() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75879)

<a id="sym-75938"></a>

## SLiveLinkCurveDebugUIListItem::GenerateWidgetForColumn

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/SLiveLinkCurveDebugUIListItem.h, строка 40 · prototype

```
TSharedRef<SWidget> SLiveLinkCurveDebugUIListItem::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0076.md#sym-75875)

Комментарий исходника

```
SMultiColumnTableRow overrides
```

<a id="sym-75939"></a>

## SLiveLinkCurveDebugUITab::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/SLiveLinkCurveDebugUITab.h, строка 17 · function

```
SLiveLinkCurveDebugUITab::SLATE_BEGIN_ARGS(SLiveLinkCurveDebugUITab)
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-75940"></a>

## SLiveLinkCurveDebugUITab::SLATE_ARGUMENT

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/SLiveLinkCurveDebugUITab.h, строка 20 · prototype

```
SLiveLinkCurveDebugUITab::SLATE_ARGUMENT(FName,InitialLiveLinkSubjectName)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-75941"></a>

## SLiveLinkCurveDebugUITab::SetLiveLinkSubjectName

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/SLiveLinkCurveDebugUITab.h, строка 25 · prototype

```
void SLiveLinkCurveDebugUITab::SetLiveLinkSubjectName(FName SubjectName)
```

[Разбор связанной реализации](symbols-0076.md#sym-75882)

<a id="sym-75942"></a>

## SLiveLinkCurveDebugUITab::MakeComboButtonItemWidget

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/SLiveLinkCurveDebugUITab.h, строка 28 · prototype

```
TSharedRef<SWidget> SLiveLinkCurveDebugUITab::MakeComboButtonItemWidget(TSharedPtr<FString> StringItem)
```

[Разбор связанной реализации](symbols-0076.md#sym-75884)

<a id="sym-75943"></a>

## SLiveLinkCurveDebugUITab::OnSelectionChanged

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/SLiveLinkCurveDebugUITab.h, строка 29 · prototype

```
void SLiveLinkCurveDebugUITab::OnSelectionChanged(TSharedPtr<FString> StringItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0076.md#sym-75883)

<a id="sym-75944"></a>

## SLiveLinkCurveDebugUITab::GetSelectedSubjectName

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/SLiveLinkCurveDebugUITab.h, строка 30 · prototype

```
FText SLiveLinkCurveDebugUITab::GetSelectedSubjectName() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75885)

<a id="sym-75945"></a>

## SLiveLinkCurveDebugUITab::OnSubjectNameComboBoxOpened

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/SLiveLinkCurveDebugUITab.h, строка 31 · prototype

```
void SLiveLinkCurveDebugUITab::OnSubjectNameComboBoxOpened()
```

[Разбор связанной реализации](symbols-0076.md#sym-75886)

<a id="sym-75946"></a>

## SLiveLinkCurveDebugUITab::RefreshSubjectNames

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/SLiveLinkCurveDebugUITab.h, строка 33 · prototype

```
void SLiveLinkCurveDebugUITab::RefreshSubjectNames()
```

[Разбор связанной реализации](symbols-0076.md#sym-75887)

<a id="sym-75947"></a>

## SLiveLinkCurveDebugUITab::UpdateSubjectNameEditor

Plugins/Animation/LiveLinkCurveDebugUI/Source/LiveLinkCurveDebugUI/Public/SLiveLinkCurveDebugUITab.h, строка 36 · prototype

```
void SLiveLinkCurveDebugUITab::UpdateSubjectNameEditor(FName SubjectName)
```

[Разбор связанной реализации](symbols-0076.md#sym-75881)

Комментарий исходника

```
This is for when our subject name is updated by the underlying widget and we need to change our selected SubjectName
```

<a id="sym-75948"></a>

## ULiveLinkDevice::GetDisplayName

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDevice.cpp, строка 17 · function

```
FText ULiveLinkDevice::GetDisplayName() const
```

AST · строки 17–25

```
19 Если (Settings)
21   Возвращает FText::FromString(Settings->DisplayName)
24 Возвращает FText::GetEmpty()
```

<a id="sym-75949"></a>

## ULiveLinkDevice::GenerateWidgetForColumn

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDevice.cpp, строка 27 · function

```
TSharedRef<SWidget> ULiveLinkDevice::GenerateWidgetForColumn(const FName InColumnId,const FLiveLinkDeviceWidgetArguments & InArgs)
```

AST · строки 27–52

```
30 Если (InColumnId == UE::LiveLink::DefaultColumn::Status)
32   Возвращает SNew(SImage) .Image_UObject(this, &ULiveLinkDevice::GetHealthImage) .ToolTipText_UObject(this, &ULiveLinkDevice::GetHealthText)
38 Объявляет — ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>();
39 Объявляет — const TMap<FName, TSubclassOf<ULiveLinkDeviceCapability>>& ColumnIdToCapability = Subsystem->GetTableColumnIdToCapability();
40 Объявляет — const TSubclassOf<ULiveLinkDeviceCapability>* MaybeCapabilityClass = ColumnIdToCapability.Find(InColumnId);
41 Если (MaybeCapabilityClass && GetClass()->ImplementsInterface(*MaybeCapabilityClass))
43   Объявляет — ULiveLinkDeviceCapability* CapabilityCDO = MaybeCapabilityClass->GetDefaultObject();
44   Если (TSharedPtr<SWidget> CapabilityWidget = CapabilityCDO->GenerateWidgetForColumn(InColumnId, InArgs, this))
46     Возвращает CapabilityWidget.ToSharedRef()
51 Возвращает SNullWidget::NullWidget
```

<a id="sym-75950"></a>

## ULiveLinkDevice::GetHealthImage

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDevice.cpp, строка 54 · function

```
const FSlateBrush * ULiveLinkDevice::GetHealthImage() const
```

AST · строки 54–64

```
56 Выбор ветви — switch (GetDeviceHealth())
58   Ветка EDeviceHealth::Good
58     Возвращает FLiveLinkDeviceStyle::Get()->GetBrush("LiveLinkHub.Devices.Status.Good")
59   Ветка EDeviceHealth::Info
59     Возвращает FLiveLinkDeviceStyle::Get()->GetBrush("LiveLinkHub.Devices.Status.Info")
60   Ветка EDeviceHealth::Warning
60     Возвращает FLiveLinkDeviceStyle::Get()->GetBrush("LiveLinkHub.Devices.Status.Warning")
61   Ветка EDeviceHealth::Error
61     Возвращает FLiveLinkDeviceStyle::Get()->GetBrush("LiveLinkHub.Devices.Status.Error")
62   Ветка default
62     Возвращает nullptr
```

<a id="sym-75951"></a>

## ULiveLinkDevice::InternalDeviceAdded

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDevice.cpp, строка 66 · function

```
void ULiveLinkDevice::InternalDeviceAdded(const FGuid InDeviceGuid,ULiveLinkDeviceSettings * InSettings)
```

AST · строки 66–72

```
68 Записывает в DeviceGuid значение InDeviceGuid
69 Записывает в Settings значение InSettings
71 Вызывает OnDeviceAdded()
```

<a id="sym-75952"></a>

## SLiveLinkConnection_HardwareId::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Connection.cpp, строка 22 · function

```
SLiveLinkConnection_HardwareId::SLATE_BEGIN_ARGS(SLiveLinkConnection_HardwareId)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-75953"></a>

## SLiveLinkConnection_HardwareId::Construct

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Connection.cpp, строка 33 · function

```
void SLiveLinkConnection_HardwareId::Construct(const FArguments & InArgs)
```

AST · строки 33–44

```
35 Операция — ChildSlot [ SNew(SInlineEditableTextBlock) .IsReadOnly(InArgs._IsReadOnly) .IsSelected(InArgs._IsDeviceRowSelected) .OnTextCommitted(InArgs._OnTextCommitted) .Text(InArgs._Text) .ToolTipText(InArgs._Text) ]
```

<a id="sym-75954"></a>

## ULiveLinkDeviceCapability_Connection::ULiveLinkDeviceCapability_Connection

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Connection.cpp, строка 51 · function

```
ULiveLinkDeviceCapability_Connection::ULiveLinkDeviceCapability_Connection()
```

AST · строки 51–55

```
52 Инициализирует — : Column_HardwareId(RegisterTableColumn("HardwareId"))
54 Вызывает RegisterGlobalTableColumnHandler(UE::LiveLink::DefaultColumn::Machine)
```

<a id="sym-75955"></a>

## ULiveLinkDeviceCapability_Connection::GenerateHeaderForColumn

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Connection.cpp, строка 57 · function

```
SHeaderRow::FColumn::FArguments & ULiveLinkDeviceCapability_Connection::GenerateHeaderForColumn(const FName InColumnId,SHeaderRow::FColumn::FArguments & InArgs)
```

Границы Ctags · строки 57–73

```
62 Если (InColumnId == Column_HardwareId)
64   Возвращает InArgs .DefaultLabel(LOCTEXT("HardwareID_ColumnHeader_Label", "Hardware ID")) .DefaultTooltip(LOCTEXT("HardwareID_ColumnHeader_Tooltip", "Device hardware identifier")) .HeaderComboVisibility(EHeaderComboVisibility::Ghosted) .OnGetMenuContent_UObject(this, &ULiveLinkDeviceCapability_Connection::Header_GetMenuContent) .FillWidth(0.75f)
72 Возвращает Super::GenerateHeaderForColumn(InColumnId, InArgs)
```

<a id="sym-75956"></a>

## ULiveLinkDeviceCapability_Connection::GenerateWidgetForColumn

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Connection.cpp, строка 76 · function

```
TSharedPtr<SWidget> ULiveLinkDeviceCapability_Connection::GenerateWidgetForColumn(const FName InColumnId,const FLiveLinkDeviceWidgetArguments & InArgs,ULiveLinkDevice * InDevice)
```

AST · строки 76–123

```
82 Возвращает SNew(SLiveLinkConnection_HardwareId) .IsDeviceRowSelected(InArgs.IsRowSelected) .IsReadOnly_Lambda( [WeakDevice = TWeakObjectPtr<ULiveLinkDevice>(InDevice)] () { if (ULiveLinkDevice* Device = WeakDevice.Get()) { return !ILiveLinkDeviceCapability_Connection::Execute_CanSetHardwareId(Device); } else { return true; } } ) .Text_Lambda( [WeakDevice = TWeakObjectPtr<ULiveLinkDevice>(InDevice)] () { if (ULiveLinkDevice* Device = WeakDevice.Get()) { const FString HardwareId = ILiveLinkDeviceCapability_Connection::Execute_GetHardwareId(Device); return FText::FromString(HardwareId); } else { return FText(); } } ) .OnTextCommitted_Lambda( [WeakDevice = TWeakObjectPtr<ULiveLinkDevice>(InDevice)] (const FText& InNewText, ETextCommit::Type InCommitType) { if (ULiveLinkDevice* Device = WeakDevice.Get()) { ILiveLinkDeviceCapability_Connection::Execute_SetHardwareId(Device, InNewText.ToString()); } } )
```

<a id="sym-75957"></a>

## ULiveLinkDeviceCapability_Connection::GenerateWidgetForColumn::__anon1ead3db90102

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Connection.cpp, строка 87 · function

```
ULiveLinkDeviceCapability_Connection::GenerateWidgetForColumn::__anon1ead3db90102()
```

Лямбда AST · строки 87–96

```
85 Захват лямбды — [WeakDevice = TWeakObjectPtr<ULiveLinkDevice>(InDevice)]
88 Если (ULiveLinkDevice* Device = WeakDevice.Get())
90   Возвращает !ILiveLinkDeviceCapability_Connection::Execute_CanSetHardwareId(Device)
92 Иначе
94   Возвращает true
```

<a id="sym-75958"></a>

## ULiveLinkDeviceCapability_Connection::GenerateWidgetForColumn::__anon1ead3db90202

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Connection.cpp, строка 101 · function

```
ULiveLinkDeviceCapability_Connection::GenerateWidgetForColumn::__anon1ead3db90202()
```

Лямбда AST · строки 101–111

```
99 Захват лямбды — [WeakDevice = TWeakObjectPtr<ULiveLinkDevice>(InDevice)]
102 Если (ULiveLinkDevice* Device = WeakDevice.Get())
104   Объявляет — const FString HardwareId = ILiveLinkDeviceCapability_Connection::Execute_GetHardwareId(Device);
105   Возвращает FText::FromString(HardwareId)
107 Иначе
109   Возвращает FText()
```

<a id="sym-75959"></a>

## ULiveLinkDeviceCapability_Connection::GenerateWidgetForColumn::__anon1ead3db90302

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Connection.cpp, строка 116 · function

```
ULiveLinkDeviceCapability_Connection::GenerateWidgetForColumn::__anon1ead3db90302(const FText& InNewText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 116–121

```
114 Захват лямбды — [WeakDevice = TWeakObjectPtr<ULiveLinkDevice>(InDevice)]
117 Если (ULiveLinkDevice* Device = WeakDevice.Get())
119   Вызывает ILiveLinkDeviceCapability_Connection::Execute_SetHardwareId(Device, InNewText.ToString())
```

<a id="sym-75960"></a>

## ULiveLinkDeviceCapability_Connection::Header_GetMenuContent

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Connection.cpp, строка 125 · function

```
TSharedRef<SWidget> ULiveLinkDeviceCapability_Connection::Header_GetMenuContent()
```

AST · строки 125–145

```
127 Объявляет — const bool bShouldCloseAfterSelection_true = true;
128 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseAfterSelection_true, nullptr);
130 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HardwareID_ColumnHeader_ConnectAll_Label", "Connect All Devices"), TAttribute<FText>(), FSlateIcon(), FUIAction(FExecuteAction::CreateUObject(this, &ULiveLinkDeviceCapability_Connection::ConnectAllDevices)) )
137 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HardwareID_ColumnHeader_DisconnectAll_Label", "Disconnect All Devices"), TAttribute<FText>(), FSlateIcon(), FUIAction(FExecuteAction::CreateUObject(this, &ULiveLinkDeviceCapability_Connection::DisconnectAllDevices)) )
144 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-75961"></a>

## ULiveLinkDeviceCapability_Connection::ConnectAllDevices

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Connection.cpp, строка 148 · function

```
void ULiveLinkDeviceCapability_Connection::ConnectAllDevices()
```

AST · строки 148–161

```
150 Объявляет — ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>();
152 Объявляет — TArray<ULiveLinkDevice*> ConnectibleDevices;
153 Вызывает Subsystem->GetDevicesByCapability(ULiveLinkDeviceCapability_Connection::StaticClass(), ConnectibleDevices)
154 Перебор — for (ULiveLinkDevice* Device : ConnectibleDevices)
156   Если (ensure(Device->Implements<ULiveLinkDeviceCapability_Connection>()))
158     Вызывает ILiveLinkDeviceCapability_Connection::Execute_Connect(Device)
```

<a id="sym-75962"></a>

## ULiveLinkDeviceCapability_Connection::DisconnectAllDevices

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Connection.cpp, строка 164 · function

```
void ULiveLinkDeviceCapability_Connection::DisconnectAllDevices()
```

AST · строки 164–177

```
166 Объявляет — ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>();
168 Объявляет — TArray<ULiveLinkDevice*> ConnectibleDevices;
169 Вызывает Subsystem->GetDevicesByCapability(ULiveLinkDeviceCapability_Connection::StaticClass(), ConnectibleDevices)
170 Перебор — for (ULiveLinkDevice* Device : ConnectibleDevices)
172   Если (ensure(Device->Implements<ULiveLinkDeviceCapability_Connection>()))
174     Вызывает ILiveLinkDeviceCapability_Connection::Execute_Disconnect(Device)
```

<a id="sym-75963"></a>

## ILiveLinkDeviceCapability_Connection::ILiveLinkDeviceCapability_Connection

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Connection.cpp, строка 180 · function

```
ILiveLinkDeviceCapability_Connection::ILiveLinkDeviceCapability_Connection()
```

AST · строки 180–183

```
181 Инициализирует — : ConnectionDelegate(NewObject<UConnectionDelegate>())
182 Пустое тело функции.
```

<a id="sym-75964"></a>

## ILiveLinkDeviceCapability_Connection::GetConnectionDelegate_Implementation

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Connection.cpp, строка 186 · function

```
UConnectionDelegate * ILiveLinkDeviceCapability_Connection::GetConnectionDelegate_Implementation()
```

Возвращает результат ConnectionDelegate.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает ConnectionDelegate.Get()
```

<a id="sym-75965"></a>

## ILiveLinkDeviceCapability_Connection::SetConnectionStatus

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Connection.cpp, строка 192 · function

```
void ILiveLinkDeviceCapability_Connection::SetConnectionStatus(ELiveLinkDeviceConnectionStatus InStatus)
```

AST · строки 192–210

```
194 Вызывает ConnectionDelegate->ConnectionChanged.Broadcast(InStatus)
196 Если (IsInGameThread())
198   Вызывает ConnectionDelegate->ConnectionChangedDynamic.Broadcast(InStatus)
200 Иначе
202   Вызывает ExecuteOnGameThread(TEXT("InvokeConnectionDelegate"), [Delegate = TWeakObjectPtr<UConnectionDelegate>(ConnectionDelegate.Get()), Status = InStatus]() { if (TStrongObjectPtr<UConnectionDelegate> StrongDelegate = Delegate.Pin()) { StrongDelegate->ConnectionChangedDynamic.Broadcast(Status); } })
```

<a id="sym-75966"></a>

## ILiveLinkDeviceCapability_Connection::SetConnectionStatus::__anon1ead3db90402

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Connection.cpp, строка 203 · function

```
ILiveLinkDeviceCapability_Connection::SetConnectionStatus::__anon1ead3db90402()
```

Лямбда AST · строки 203–208

```
202 Захват лямбды — [Delegate = TWeakObjectPtr<UConnectionDelegate>(ConnectionDelegate.Get()), Status = InStatus]
204 Если (TStrongObjectPtr<UConnectionDelegate> StrongDelegate = Delegate.Pin())
206   Вызывает StrongDelegate->ConnectionChangedDynamic.Broadcast(Status)
```

<a id="sym-75967"></a>

## ULiveLinkDeviceCapability_Recording::ULiveLinkDeviceCapability_Recording

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Recording.cpp, строка 12 · function

```
ULiveLinkDeviceCapability_Recording::ULiveLinkDeviceCapability_Recording()
```

AST · строки 12–16

```
13 Инициализирует — : Column_RecordingStatus(RegisterTableColumn("RecordingStatus"))
15 Вызывает RegisterGlobalTableColumnHandler(UE::LiveLink::DefaultColumn::Action)
```

<a id="sym-75968"></a>

## SLiveLinkCapability_Recording::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Recording.cpp, строка 20 · function

```
SLiveLinkCapability_Recording::SLATE_BEGIN_ARGS(SLiveLinkCapability_Recording)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-75969"></a>

## SLiveLinkCapability_Recording::Construct

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Recording.cpp, строка 25 · function

```
void SLiveLinkCapability_Recording::Construct(const FArguments & InArgs)
```

AST · строки 25–37

```
27 Записывает в IsRecording значение InArgs._IsRecording
29 Операция — ChildSlot .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image_Raw(this, &SLiveLinkCapability_Recording::GetImage) .ColorAndOpacity_Raw(this, &SLiveLinkCapability_Recording::GetColorAndOpacity) ]
```

<a id="sym-75970"></a>

## SLiveLinkCapability_Recording::GetImage

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Recording.cpp, строка 39 · function

```
const FSlateBrush * SLiveLinkCapability_Recording::GetImage() const
```

AST · строки 39–44

```
41 Возвращает IsRecording.Get() ? FLiveLinkDeviceStyle::Get()->GetBrush("Record") : FLiveLinkDeviceStyle::Get()->GetBrush("Record.Monochrome")
```

<a id="sym-75971"></a>

## SLiveLinkCapability_Recording::GetColorAndOpacity

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Recording.cpp, строка 46 · function

```
FSlateColor SLiveLinkCapability_Recording::GetColorAndOpacity() const
```

AST · строки 46–49

```
48 Возвращает IsRecording.Get() ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground()
```

<a id="sym-75972"></a>

## ULiveLinkDeviceCapability_Recording::OnDeviceSubsystemInitialized

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Recording.cpp, строка 56 · function

```
void ULiveLinkDeviceCapability_Recording::OnDeviceSubsystemInitialized()
```

AST · строки 56–69

```
58 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
59 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkRecordingSession::GetModularFeatureName()))
61   Вызывает ILiveLinkRecordingSession::Get().OnRecordingStarted().AddUObject( this, &ULiveLinkDeviceCapability_Recording::HandleRecordingStarted )
65   Вызывает ILiveLinkRecordingSession::Get().OnRecordingStopped().AddUObject( this, &ULiveLinkDeviceCapability_Recording::HandleRecordingStopped )
```

<a id="sym-75973"></a>

## ULiveLinkDeviceCapability_Recording::OnDeviceSubsystemDeinitializing

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Recording.cpp, строка 72 · function

```
void ULiveLinkDeviceCapability_Recording::OnDeviceSubsystemDeinitializing()
```

AST · строки 72–80

```
74 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
75 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkRecordingSession::GetModularFeatureName()))
77   Вызывает ILiveLinkRecordingSession::Get().OnRecordingStarted().RemoveAll(this)
78   Вызывает ILiveLinkRecordingSession::Get().OnRecordingStopped().RemoveAll(this)
```

<a id="sym-75974"></a>

## ULiveLinkDeviceCapability_Recording::GenerateHeaderForColumn

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Recording.cpp, строка 83 · function

```
SHeaderRow::FColumn::FArguments & ULiveLinkDeviceCapability_Recording::GenerateHeaderForColumn(const FName InColumnId,SHeaderRow::FColumn::FArguments & InArgs)
```

Границы Ctags · строки 83–96

```
88 Если (InColumnId == Column_RecordingStatus)
90   Возвращает InArgs.DefaultLabel(FText::FromString(" ")) .DefaultTooltip(FText::FromString("Device recording status")) .FillSized(30.0f)
95 Возвращает Super::GenerateHeaderForColumn(InColumnId, InArgs)
```

<a id="sym-75975"></a>

## ULiveLinkDeviceCapability_Recording::GenerateWidgetForColumn

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Recording.cpp, строка 99 · function

```
TSharedPtr<SWidget> ULiveLinkDeviceCapability_Recording::GenerateWidgetForColumn(const FName InColumnId,const FLiveLinkDeviceWidgetArguments & InArgs,ULiveLinkDevice * InDevice)
```

AST · строки 99–118

```
105 Возвращает SNew(SLiveLinkCapability_Recording) .IsRecording_Lambda( [WeakDevice = TWeakObjectPtr<ULiveLinkDevice>(InDevice)] () { if (ULiveLinkDevice* Device = WeakDevice.Get()) { return ILiveLinkDeviceCapability_Recording::Execute_IsRecording(Device); } return false; } )
```

<a id="sym-75976"></a>

## ULiveLinkDeviceCapability_Recording::GenerateWidgetForColumn::__anon7aceafe60102

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Recording.cpp, строка 109 · function

```
ULiveLinkDeviceCapability_Recording::GenerateWidgetForColumn::__anon7aceafe60102()
```

Лямбда AST · строки 109–116

```
107 Захват лямбды — [WeakDevice = TWeakObjectPtr<ULiveLinkDevice>(InDevice)]
110 Если (ULiveLinkDevice* Device = WeakDevice.Get())
112   Возвращает ILiveLinkDeviceCapability_Recording::Execute_IsRecording(Device)
115 Возвращает false
```

<a id="sym-75977"></a>

## ULiveLinkDeviceCapability_Recording::HandleRecordingStarted

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Recording.cpp, строка 120 · function

```
void ULiveLinkDeviceCapability_Recording::HandleRecordingStarted()
```

AST · строки 120–131

```
122 Объявляет — ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>();
124 Объявляет — TArray<ULiveLinkDevice*> RecordingDevices;
125 Вызывает Subsystem->GetDevicesByCapability(ULiveLinkDeviceCapability_Recording::StaticClass(), RecordingDevices)
127 Перебор — for (ULiveLinkDevice* Device : RecordingDevices)
129   Вызывает ILiveLinkDeviceCapability_Recording::Execute_StartRecording(Device)
```

<a id="sym-75978"></a>

## ULiveLinkDeviceCapability_Recording::HandleRecordingStopped

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceCapability_Recording.cpp, строка 134 · function

```
void ULiveLinkDeviceCapability_Recording::HandleRecordingStopped()
```

AST · строки 134–145

```
136 Объявляет — ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>();
138 Объявляет — TArray<ULiveLinkDevice*> RecordingDevices;
139 Вызывает Subsystem->GetDevicesByCapability(ULiveLinkDeviceCapability_Recording::StaticClass(), RecordingDevices)
141 Перебор — for (ULiveLinkDevice* Device : RecordingDevices)
143   Вызывает ILiveLinkDeviceCapability_Recording::Execute_StopRecording(Device)
```

<a id="sym-75979"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceModule.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogLiveLinkDevice)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-75980"></a>

## IMPLEMENT_MODULE

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceModule.cpp, строка 23 · prototype

```
IMPLEMENT_MODULE(FLiveLinkDeviceModule,LiveLinkDevice)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-75981"></a>

## FLiveLinkDeviceModule::StartupModule

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceModule.cpp, строка 29 · function

```
void FLiveLinkDeviceModule::StartupModule()
```

AST · строки 29–42

```
31 Вызывает FLiveLinkDeviceStyle::Initialize()
33 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
35   Записывает в RegisteredCustomClassLayoutName значение ULiveLinkDeviceSettings::StaticClass()->GetFName()
36   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
37   Вызывает PropertyModule.RegisterCustomClassLayout( RegisteredCustomClassLayoutName, FOnGetDetailCustomizationInstance::CreateStatic(&FLiveLinkDeviceSettingsDetailCustomization::MakeInstance) )
```

<a id="sym-75982"></a>

## FLiveLinkDeviceModule::ShutdownModule

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceModule.cpp, строка 45 · function

```
void FLiveLinkDeviceModule::ShutdownModule()
```

AST · строки 45–54

```
47 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor") && !RegisteredCustomClassLayoutName.IsNone())
49   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
50   Вызывает PropertyModule.UnregisterCustomClassLayout(RegisteredCustomClassLayoutName)
53 Вызывает FLiveLinkDeviceStyle::Shutdown()
```

<a id="sym-75983"></a>

## FLiveLinkDeviceModule::DeviceSelectionChanged

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceModule.cpp, строка 57 · function

```
void FLiveLinkDeviceModule::DeviceSelectionChanged(ULiveLinkDevice * InSelectedDevice)
```

AST · строки 57–67

```
59 Записывает в WeakSelectedDevice значение InSelectedDevice
61 Если (DetailsView)
63   Вызывает DetailsView->SetObject(InSelectedDevice ? InSelectedDevice->GetDeviceSettings() : nullptr)
66 Вызывает OnDeviceSelectionChangedDelegate.Broadcast(InSelectedDevice)
```

<a id="sym-75984"></a>

## FLiveLinkDeviceModule::CreateDeviceMenuEntries

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceModule.cpp, строка 70 · function

```
void FLiveLinkDeviceModule::CreateDeviceMenuEntries(FMenuBuilder & MenuBuilder)
```

AST · строки 70–108

```
72 Объявляет — ULiveLinkDeviceSubsystem* DeviceSubsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>();
73 Вызывает check(DeviceSubsystem)
75 Объявляет — const TSet<TSubclassOf<ULiveLinkDevice>>& DeviceClasses = DeviceSubsystem->GetKnownDeviceClasses();
77 Вызывает MenuBuilder.BeginSection("DevicesSection", LOCTEXT("DevicesSectionHeading", "Live Link Devices"))
79 Перебор — for (const TSubclassOf<ULiveLinkDevice>& DeviceClass : DeviceClasses)
81   Если (DeviceClass->HasAnyClassFlags(CLASS_Abstract | CLASS_NotPlaceable))
83     Переходит к следующей итерации — continue;
86   Объявляет — FText ToolTip = DeviceClass->GetToolTipText();
87   Если (ToolTip.IsEmpty())
89     Записывает в ToolTip значение FText::FromString(DeviceClass->GetPathName())
92   Вызывает MenuBuilder.AddMenuEntry( DeviceClass->GetDisplayNameText(), ToolTip, FSlateIcon(), FUIAction(FExecuteAction::CreateLambda( [DeviceSubsystem, DeviceClass] { DeviceSubsystem->CreateDeviceOfClass(DeviceClass); } )), NAME_None, EUserInterfaceActionType::Button )
107 Вызывает MenuBuilder.EndSection()
```

<a id="sym-75985"></a>

## FLiveLinkDeviceModule::CreateDeviceMenuEntries::__anon195191ee0102

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceModule.cpp, строка 98 · function

```
FLiveLinkDeviceModule::CreateDeviceMenuEntries::__anon195191ee0102
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — [DeviceSubsystem, DeviceClass]
99 Вызывает DeviceSubsystem->CreateDeviceOfClass(DeviceClass)
```

<a id="sym-75986"></a>

## FLiveLinkDeviceModule::StartupModule

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceModule.h, строка 22 · prototype

```
void FLiveLinkDeviceModule::StartupModule()
```

[Разбор связанной реализации](symbols-0076.md#sym-75981)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-75987"></a>

## FLiveLinkDeviceModule::ShutdownModule

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceModule.h, строка 23 · prototype

```
void FLiveLinkDeviceModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0076.md#sym-75982)

<a id="sym-75988"></a>

## FLiveLinkDeviceModule::OnSelectionChanged

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceModule.h, строка 26 · function

```
FOnDeviceSelectionChangedDelegate & FLiveLinkDeviceModule::OnSelectionChanged()
```

Границы Ctags · строки 26–26

```
26 Возвращает OnDeviceSelectionChangedDelegate
```

<a id="sym-75989"></a>

## FLiveLinkDeviceModule::CreateDeviceMenuEntries

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceModule.h, строка 29 · prototype

```
void FLiveLinkDeviceModule::CreateDeviceMenuEntries(FMenuBuilder & Builder)
```

[Разбор связанной реализации](symbols-0076.md#sym-75984)

Комментарий исходника

```
~ Begin ILiveLinkDeviceModule interface
```

<a id="sym-75990"></a>

## FLiveLinkDeviceModule::DeviceSelectionChanged

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceModule.h, строка 33 · prototype

```
void FLiveLinkDeviceModule::DeviceSelectionChanged(ULiveLinkDevice * InSelectedDevice)
```

[Разбор связанной реализации](symbols-0076.md#sym-75983)

<a id="sym-75991"></a>

## FLiveLinkDeviceSettingsDetailCustomization::MakeInstance

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSettingsDetailCustomization.cpp, строка 18 · function

```
TSharedRef<IDetailCustomization> FLiveLinkDeviceSettingsDetailCustomization::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShareable(new FLiveLinkDeviceSettingsDetailCustomization())
```

<a id="sym-75992"></a>

## FLiveLinkDeviceSettingsDetailCustomization::CustomizeDetails

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSettingsDetailCustomization.cpp, строка 23 · function

```
void FLiveLinkDeviceSettingsDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 23–66

```
25 Записывает в DisplayNameHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULiveLinkDeviceSettings, DisplayName))
27 Если (!DisplayNameHandle->IsValidHandle())
29   Завершает вызов без значения
33 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
34 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
35 Если (ObjectsBeingCustomized.Num() > 0)
37   Если (ULiveLinkDeviceSettings* Settings = Cast<ULiveLinkDeviceSettings>(ObjectsBeingCustomized[0].Get()))
39     Записывает в WeakDevice значение Settings->GetTypedOuter<ULiveLinkDevice>()
43 Вызывает DetailBuilder.EditCategory( DisplayNameHandle->GetDefaultCategoryName(), FText::GetEmpty(), ECategoryPriority::Important // sorts above Default-priority categories )
49 Объявляет — IDetailPropertyRow* Row = DetailBuilder.EditDefaultProperty(DisplayNameHandle.ToSharedRef());
50 Вызывает Row->OverrideResetToDefault(FResetToDefaultOverride::Hide())
52 Операция — Row->CustomWidget() .NameContent() [ DisplayNameHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SEditableTextBox) .Text(this, &FLiveLinkDeviceSettingsDetailCustomization::GetDisplayName) .Font(IDetailLayoutBuilder::GetDetailFont()) .OnVerifyTextChanged(this, &FLiveLinkDeviceSettingsDetailCustomization::OnVerifyDisplayNameChanged) .OnTextCommitted(this, &FLiveLinkDeviceSettingsDetailCustomization::SetDisplayName) .SelectAllTextWhenFocused(true) ]
```

<a id="sym-75993"></a>

## FLiveLinkDeviceSettingsDetailCustomization::GetDisplayName

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSettingsDetailCustomization.cpp, строка 68 · function

```
FText FLiveLinkDeviceSettingsDetailCustomization::GetDisplayName() const
```

AST · строки 68–78

```
70 Если (DisplayNameHandle.IsValid())
72   Объявляет — FText CurrentValue;
73   Вызывает DisplayNameHandle->GetValueAsDisplayText(CurrentValue)
74   Возвращает CurrentValue
77 Возвращает FText::GetEmpty()
```

<a id="sym-75994"></a>

## FLiveLinkDeviceSettingsDetailCustomization::OnVerifyDisplayNameChanged

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSettingsDetailCustomization.cpp, строка 80 · function

```
bool FLiveLinkDeviceSettingsDetailCustomization::OnVerifyDisplayNameChanged(const FText & InText,FText & OutErrorMessage) const
```

AST · строки 80–113

```
82 Объявляет — const FString TrimmedName = InText.ToString().TrimStartAndEnd();
84 Если (TrimmedName.IsEmpty())
86   Записывает в OutErrorMessage значение LOCTEXT("LiveLinkDeviceSettings_EmptyName", "Display name cannot be empty.")
87   Возвращает false
90 Объявляет — ULiveLinkDeviceSubsystem* Subsystem = GEngine ? GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>() : nullptr;
91 Если (!Subsystem)
93   Возвращает true
96 Объявляет — const ULiveLinkDevice* CurrentDevice = WeakDevice.Get();
98 Перебор — for (const TPair<FGuid, TObjectPtr<ULiveLinkDevice>>& DevicePair : Subsystem->GetDeviceMap())
100   Если (DevicePair.Value == CurrentDevice)
102     Переходит к следующей итерации — continue;
105   Если (DevicePair.Value->GetDisplayName().ToString() == TrimmedName)
107     Записывает в OutErrorMessage значение LOCTEXT("LiveLinkDeviceSettings_DuplicateName", "A device with that name already exists.")
108     Возвращает false
112 Возвращает true
```

<a id="sym-75995"></a>

## FLiveLinkDeviceSettingsDetailCustomization::SetDisplayName

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSettingsDetailCustomization.cpp, строка 115 · function

```
void FLiveLinkDeviceSettingsDetailCustomization::SetDisplayName(const FText & InCommittedText,ETextCommit::Type InCommitType)
```

AST · строки 115–121

```
117 Если (DisplayNameHandle.IsValid())
119   Вызывает DisplayNameHandle->SetValue(InCommittedText.ToString().TrimStartAndEnd())
```

<a id="sym-75996"></a>

## FLiveLinkDeviceSettingsDetailCustomization::MakeInstance

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSettingsDetailCustomization.h, строка 21 · prototype

```
TSharedRef<IDetailCustomization> FLiveLinkDeviceSettingsDetailCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0076.md#sym-75991)

<a id="sym-75997"></a>

## FLiveLinkDeviceSettingsDetailCustomization::CustomizeDetails

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSettingsDetailCustomization.h, строка 24 · prototype

```
void FLiveLinkDeviceSettingsDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0076.md#sym-75992)

Комментарий исходника

```
~ Begin IDetailCustomization interface
```

<a id="sym-75998"></a>

## FLiveLinkDeviceSettingsDetailCustomization::GetDisplayName

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSettingsDetailCustomization.h, строка 29 · prototype

```
FText FLiveLinkDeviceSettingsDetailCustomization::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0076.md#sym-75993)

<a id="sym-75999"></a>

## FLiveLinkDeviceSettingsDetailCustomization::OnVerifyDisplayNameChanged

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSettingsDetailCustomization.h, строка 30 · prototype

```
bool FLiveLinkDeviceSettingsDetailCustomization::OnVerifyDisplayNameChanged(const FText & InText,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0076.md#sym-75994)

<a id="sym-76000"></a>

## FLiveLinkDeviceSettingsDetailCustomization::SetDisplayName

Plugins/Animation/LiveLinkDevice/Source/LiveLinkDevice/Private/LiveLinkDeviceSettingsDetailCustomization.h, строка 31 · prototype

```
void FLiveLinkDeviceSettingsDetailCustomization::SetDisplayName(const FText & InCommittedText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0076.md#sym-75995)

