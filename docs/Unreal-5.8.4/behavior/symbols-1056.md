# Записи 1055001–1056000

[По модулям](README.md) · [Предыдущий том](symbols-1055.md) · [Следующий том](symbols-1057.md)

<a id="sym-1055001"></a>

## FLevelInstanceEditorModeToolkitHelper::GetToolkitDisplayText

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModeToolkit.cpp, строка 22 · function

```
FText FLevelInstanceEditorModeToolkitHelper::GetToolkitDisplayText(ULevelInstanceSubsystem * LevelInstanceSubsystem)
```

AST · строки 22–34

```
24 Если (LevelInstanceSubsystem->GetEditingLevelInstance())
26   Возвращает LOCTEXT("LevelInstanceEditToolkitDisplayText", "Level Instance Edit")
28 Иначе
28   Если (LevelInstanceSubsystem->GetEditingPropertyOverridesLevelInstance())
30     Возвращает LOCTEXT("LevelInstanceOverrideToolkitDisplayText", "Level Instance Override")
33 Возвращает FText()
```

<a id="sym-1055002"></a>

## FLevelInstanceEditorModeToolkitHelper::GetToolkitSaveCancelButtonTooltipText

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModeToolkit.cpp, строка 36 · function

```
FText FLevelInstanceEditorModeToolkitHelper::GetToolkitSaveCancelButtonTooltipText(ULevelInstanceSubsystem * LevelInstanceSubsystem,bool bDiscard)
```

AST · строки 36–48

```
38 Если (LevelInstanceSubsystem->GetEditingLevelInstance())
40   Возвращает bDiscard ? LOCTEXT("LevelInstanceCancelEditToolkitTooltip", "Cancel edits and exit") : LOCTEXT("LevelInstanceSaveEditToolkitTooltip", "Save edits and exit")
42 Иначе
42   Если (LevelInstanceSubsystem->GetEditingPropertyOverridesLevelInstance())
44     Возвращает bDiscard ? LOCTEXT("LevelInstanceCancelOverrideToolkitTooltip", "Cancel overrides and exit") : LOCTEXT("LevelInstanceSaveOverrideToolkitTooltip", "Save overrides and exit")
47 Возвращает FText()
```

<a id="sym-1055003"></a>

## FLevelInstanceEditorModeToolkitHelper::OnSaveCancelButtonClicked

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModeToolkit.cpp, строка 50 · function

```
FReply FLevelInstanceEditorModeToolkitHelper::OnSaveCancelButtonClicked(ULevelInstanceSubsystem * LevelInstanceSubsystem,bool bDiscard)
```

AST · строки 50–62

```
52 Если (ILevelInstanceInterface* LevelInstance = LevelInstanceSubsystem->GetEditingLevelInstance())
54   Вызывает LevelInstance->ExitEdit(bDiscard)
56 Иначе
56   Если (ILevelInstanceInterface* LevelInstanceOverride = LevelInstanceSubsystem->GetEditingPropertyOverridesLevelInstance())
58     Вызывает LevelInstanceOverride->ExitEditPropertyOverrides(bDiscard)
61 Возвращает FReply::Handled()
```

<a id="sym-1055004"></a>

## FLevelInstanceEditorModeToolkitHelper::IsCancelButtonEnabled

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModeToolkit.cpp, строка 64 · function

```
bool FLevelInstanceEditorModeToolkitHelper::IsCancelButtonEnabled(ULevelInstanceSubsystem * LevelInstanceSubsystem)
```

AST · строки 64–76

```
66 Если (ILevelInstanceInterface* LevelInstance = LevelInstanceSubsystem->GetEditingLevelInstance())
68   Возвращает LevelInstance->CanExitEdit(true)
70 Иначе
70   Если (ILevelInstanceInterface* LevelInstanceOverride = LevelInstanceSubsystem->GetEditingPropertyOverridesLevelInstance())
72     Возвращает LevelInstanceOverride->CanExitEditPropertyOverrides(true)
75 Возвращает false
```

<a id="sym-1055005"></a>

## FLevelInstanceEditorModeToolkit::FLevelInstanceEditorModeToolkit

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModeToolkit.cpp, строка 80 · function

```
FLevelInstanceEditorModeToolkit::FLevelInstanceEditorModeToolkit()
```

AST · строки 80–82

```
81 Пустое тело функции.
```

<a id="sym-1055006"></a>

## FLevelInstanceEditorModeToolkit::~FLevelInstanceEditorModeToolkit

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModeToolkit.cpp, строка 84 · function

```
FLevelInstanceEditorModeToolkit::~FLevelInstanceEditorModeToolkit()
```

AST · строки 84–90

```
86 Если (IsHosted() && ViewportOverlayWidget.IsValid())
88   Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(ViewportOverlayWidget.ToSharedRef())
```

<a id="sym-1055007"></a>

## FLevelInstanceEditorModeToolkit::Init

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModeToolkit.cpp, строка 92 · function

```
void FLevelInstanceEditorModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

AST · строки 92–155

```
94 Вызывает FModeToolkit::Init(InitToolkitHost, InOwningMode)
96 Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(InitToolkitHost->GetWorld());
97 Вызывает check(LevelInstanceSubsystem)
100 Операция — SAssignNew(ViewportOverlayWidget, SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) .Padding(FMargin(0.0f, 0.0f, 0.f, 15.f)) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("EditorViewport.OverlayBrush")) .Padding(8.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(4.f, 0.f, 0.f, 0.f)) [ SNew(SImage) .Image(FSlateIconFinder::FindIconBrushForClass(ALevelInstance::StaticClass())) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(8.f, 0.f, 0.f, 0.f)) [ SNew(STextBlock) .Text_Static(&FLevelInstanceEditorModeToolkitHelper::GetToolkitDisplayText, LevelInstanceSubsystem) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(8.0, 0.f, 0.f, 0.f)) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "PrimaryButton") .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(LOCTEXT("SaveButtonText", "Save")) .ToolTipText_Static(&FLevelInstanceEditorModeToolkitHelper::GetToolkitSaveCancelButtonTooltipText, LevelInstanceSubsystem, false) .HAlign(HAlign_Center) .OnClicked_Static(&FLevelInstanceEditorModeToolkitHelper::OnSaveCancelButtonClicked, LevelInstanceSubsystem, false) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.0, 0.f, 4.f, 0.f)) [ SNew(SButton) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(LOCTEXT("CancelButtonText", "Cancel")) .ToolTipText_Static(&FLevelInstanceEditorModeToolkitHelper::GetToolkitSaveCancelButtonTooltipText, LevelInstanceSubsystem, true) .HAlign(HAlign_Center) .OnClicked_Static(&FLevelInstanceEditorModeToolkitHelper::OnSaveCancelButtonClicked, LevelInstanceSubsystem, true) .IsEnabled_Static(&FLevelInstanceEditorModeToolkitHelper::IsCancelButtonEnabled, LevelInstanceSubsystem) ] ] ]
154 Вызывает GetToolkitHost()->AddViewportOverlayWidget(ViewportOverlayWidget.ToSharedRef())
```

<a id="sym-1055008"></a>

## FLevelInstanceEditorModeToolkit::GetToolkitFName

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModeToolkit.cpp, строка 157 · function

```
FName FLevelInstanceEditorModeToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "LevelInstanceEditorModeToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает FName("LevelInstanceEditorModeToolkit")
```

<a id="sym-1055009"></a>

## FLevelInstanceEditorModeToolkit::GetBaseToolkitName

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModeToolkit.cpp, строка 162 · function

```
FText FLevelInstanceEditorModeToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "ToolkitDisplayName", "Level Instance Editor Mode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает LOCTEXT("ToolkitDisplayName", "Level Instance Editor Mode")
```

<a id="sym-1055010"></a>

## FLevelInstanceEditorModeToolkit::RequestModeUITabs

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModeToolkit.cpp, строка 167 · function

```
void FLevelInstanceEditorModeToolkit::RequestModeUITabs()
```

AST · строки 167–170

```
168 Пустое тело функции.
```

<a id="sym-1055011"></a>

## FLevelInstanceEditorModeToolkit::FLevelInstanceEditorModeToolkit

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModeToolkit.h, строка 16 · prototype

```
FLevelInstanceEditorModeToolkit::FLevelInstanceEditorModeToolkit()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055005)

<a id="sym-1055012"></a>

## FLevelInstanceEditorModeToolkit::~FLevelInstanceEditorModeToolkit

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModeToolkit.h, строка 17 · prototype

```
FLevelInstanceEditorModeToolkit::~FLevelInstanceEditorModeToolkit()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055006)

<a id="sym-1055013"></a>

## FLevelInstanceEditorModeToolkit::Init

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModeToolkit.h, строка 20 · prototype

```
void FLevelInstanceEditorModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055007)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1055014"></a>

## FLevelInstanceEditorModeToolkit::GetToolkitFName

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModeToolkit.h, строка 22 · prototype

```
FName FLevelInstanceEditorModeToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055008)

<a id="sym-1055015"></a>

## FLevelInstanceEditorModeToolkit::GetBaseToolkitName

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModeToolkit.h, строка 23 · prototype

```
FText FLevelInstanceEditorModeToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055009)

<a id="sym-1055016"></a>

## FLevelInstanceEditorModeToolkit::RequestModeUITabs

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModeToolkit.h, строка 25 · prototype

```
void FLevelInstanceEditorModeToolkit::RequestModeUITabs()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055010)

<a id="sym-1055017"></a>

## IMPLEMENT_MODULE

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 58 · prototype

```
IMPLEMENT_MODULE(FLevelInstanceEditorModule,LevelInstanceEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1055018"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 62 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLevelInstanceEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1055019"></a>

## FLevelInstanceMenuUtils::CreateLevelSection

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 66 · function

```
FToolMenuSection & FLevelInstanceMenuUtils::CreateLevelSection(UToolMenu * Menu)
```

Границы Ctags · строки 66–69

```
68 Возвращает CreateSection(Menu, FName("Level"), LOCTEXT("LevelSectionLabel", "Level"))
```

<a id="sym-1055020"></a>

## FLevelInstanceMenuUtils::CreateCurrentEditSection

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 71 · function

```
FToolMenuSection & FLevelInstanceMenuUtils::CreateCurrentEditSection(UToolMenu * Menu)
```

Границы Ctags · строки 71–74

```
73 Возвращает CreateSection(Menu, FName("CurrentEdit"), LOCTEXT("CurrentEditSectionLabel", "Current Edit"))
```

<a id="sym-1055021"></a>

## FLevelInstanceMenuUtils::CreateSection

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 76 · function

```
FToolMenuSection & FLevelInstanceMenuUtils::CreateSection(UToolMenu * Menu,FName SectionName,const FText & SectionText)
```

Границы Ctags · строки 76–85

```
78 Объявляет — FToolMenuSection* SectionPtr = Menu->FindSection(SectionName);
79 Если (!SectionPtr)
81   Записывает в SectionPtr значение &(Menu->AddSection(SectionName, SectionText))
83 Объявляет — FToolMenuSection& Section = *SectionPtr;
84 Возвращает Section
```

<a id="sym-1055022"></a>

## FLevelInstanceMenuUtils::CreateEditMenuEntry

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 87 · function

```
void FLevelInstanceMenuUtils::CreateEditMenuEntry(FToolMenuSection & Section,ILevelInstanceInterface * LevelInstance,AActor * ContextActor,bool bSingleEntry)
```

AST · строки 87–110

```
89 Объявляет — FToolUIAction LevelInstanceEditAction;
90 Объявляет — FText EntryDesc;
91 Объявляет — AActor* LevelInstanceActor = CastChecked<AActor>(LevelInstance);
92 Объявляет — const bool bCanEdit = LevelInstance->CanEnterEdit(&EntryDesc);
94 Вызывает LevelInstanceEditAction.ExecuteAction.BindLambda([LevelInstance, ContextActor](const FToolMenuContext&) { LevelInstance->EnterEdit(ContextActor); })
98 Вызывает LevelInstanceEditAction.CanExecuteAction.BindLambda([bCanEdit](const FToolMenuContext&) { return bCanEdit; })
103 Объявляет — FText EntryLabel = bSingleEntry ? LOCTEXT("EditLevelInstances", "Edit") : FText::FromString(LevelInstance->GetWorldAsset().GetAssetName());
104 Если (bCanEdit)
106   Объявляет — FText EntryActionDesc = LOCTEXT("EditLevelInstancesPropertyTooltip", "Edit this level. Your changes will be applied to the level asset and to all other level instances based on it.");
107   Записывает в EntryDesc значение FText::Format(LOCTEXT("LevelInstanceName", "{0}\n\nActor name: {1}\nAsset path: {2}"), EntryActionDesc, FText::FromString(LevelInstanceActor->GetActorLabel()), FText::FromString(LevelInstance->GetWorldAssetPackage()))
109 Вызывает Section.AddMenuEntry(NAME_None, EntryLabel, EntryDesc, FSlateIcon(), LevelInstanceEditAction)
```

<a id="sym-1055023"></a>

## FLevelInstanceMenuUtils::CreateEditMenuEntry::__anon31eebdf30102

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 95 · function

```
FLevelInstanceMenuUtils::CreateEditMenuEntry::__anon31eebdf30102(const FToolMenuContext&)
```

Лямбда AST · строки 95–97

```
94 Захват лямбды — [LevelInstance, ContextActor]
96 Вызывает LevelInstance->EnterEdit(ContextActor)
```

<a id="sym-1055024"></a>

## FLevelInstanceMenuUtils::CreateEditMenuEntry::__anon31eebdf30202

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 99 · function

```
FLevelInstanceMenuUtils::CreateEditMenuEntry::__anon31eebdf30202(const FToolMenuContext&)
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — [bCanEdit]
100 Возвращает bCanEdit
```

<a id="sym-1055025"></a>

## FLevelInstanceMenuUtils::CreateEditSubMenu

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 112 · function

```
void FLevelInstanceMenuUtils::CreateEditSubMenu(UToolMenu * Menu,TArray<ILevelInstanceInterface * > LevelInstanceHierarchy,AActor * ContextActor)
```

AST · строки 112–119

```
114 Объявляет — FToolMenuSection& Section = Menu->AddSection(NAME_None, LOCTEXT("LevelInstanceContextEditSection", "Context"));
115 Перебор — for (ILevelInstanceInterface* LevelInstance : LevelInstanceHierarchy)
117   Вызывает CreateEditMenuEntry(Section, LevelInstance, ContextActor, false)
```

<a id="sym-1055026"></a>

## FLevelInstanceMenuUtils::CreateEditPropertyOverridesMenuEntry

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 121 · function

```
void FLevelInstanceMenuUtils::CreateEditPropertyOverridesMenuEntry(FToolMenuSection & Section,ILevelInstanceInterface * LevelInstance,AActor * ContextActor,bool bSingleEntry)
```

AST · строки 121–145

```
123 Объявляет — FToolUIAction LevelInstanceEditAction;
124 Объявляет — FText EntryDesc;
125 Объявляет — AActor* LevelInstanceActor = CastChecked<AActor>(LevelInstance);
126 Объявляет — const bool bCanEdit = LevelInstance->CanEnterEditPropertyOverrides(&EntryDesc);
128 Вызывает LevelInstanceEditAction.ExecuteAction.BindLambda([LevelInstance, ContextActor](const FToolMenuContext&) { LevelInstance->EnterEditPropertyOverrides(ContextActor); })
132 Вызывает LevelInstanceEditAction.CanExecuteAction.BindLambda([bCanEdit](const FToolMenuContext&) { return bCanEdit; })
137 Объявляет — FText EntryLabel = bSingleEntry ? LOCTEXT("OverrideLevelInstances", "Override") : FText::FromString(LevelInstance->GetWorldAsset().GetAssetName());
138 Если (bCanEdit)
141   Объявляет — FText EntryActionDesc = LOCTEXT("EditLevelInstancesPropertyOverridesTooltip", "Edit only this level instance, without changing the level asset or any other level instances.");
142   Записывает в EntryDesc значение FText::Format(LOCTEXT("OverrideLevelInstanceName", "{0}\n\nActor name: {1}\nAsset path: {2}"), EntryActionDesc, FText::FromString(LevelInstanceActor->GetActorLabel()), FText::FromString(LevelInstance->GetWorldAssetPackage()))
144 Вызывает Section.AddMenuEntry(NAME_None, EntryLabel, EntryDesc, FSlateIcon(), LevelInstanceEditAction)
```

<a id="sym-1055027"></a>

## FLevelInstanceMenuUtils::CreateEditPropertyOverridesMenuEntry::__anon31eebdf30302

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 129 · function

```
FLevelInstanceMenuUtils::CreateEditPropertyOverridesMenuEntry::__anon31eebdf30302(const FToolMenuContext&)
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [LevelInstance, ContextActor]
130 Вызывает LevelInstance->EnterEditPropertyOverrides(ContextActor)
```

<a id="sym-1055028"></a>

## FLevelInstanceMenuUtils::CreateEditPropertyOverridesMenuEntry::__anon31eebdf30402

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 133 · function

```
FLevelInstanceMenuUtils::CreateEditPropertyOverridesMenuEntry::__anon31eebdf30402(const FToolMenuContext&)
```

Лямбда AST · строки 133–135

```
132 Захват лямбды — [bCanEdit]
134 Возвращает bCanEdit
```

<a id="sym-1055029"></a>

## FLevelInstanceMenuUtils::CreateEditPropertyOverridesSubMenu

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 147 · function

```
void FLevelInstanceMenuUtils::CreateEditPropertyOverridesSubMenu(UToolMenu * Menu,TArray<ILevelInstanceInterface * > LevelInstanceHierarchy,AActor * ContextActor)
```

AST · строки 147–154

```
149 Объявляет — FToolMenuSection& Section = Menu->AddSection(NAME_None, LOCTEXT("LevelInstanceContextEditSection", "Context"));
150 Перебор — for (ILevelInstanceInterface* LevelInstance : LevelInstanceHierarchy)
152   Вызывает CreateEditPropertyOverridesMenuEntry(Section, LevelInstance, ContextActor, false)
```

<a id="sym-1055030"></a>

## FLevelInstanceMenuUtils::MoveSelectionToLevelInstance

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 156 · function

```
void FLevelInstanceMenuUtils::MoveSelectionToLevelInstance(ILevelInstanceInterface * DestinationLevelInstance,const TArray<AActor * > & ActorsToMove)
```

Передаёт управление DestinationLevelInstance->MoveActorsTo с аргументами ActorsToMove. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает DestinationLevelInstance->MoveActorsTo(ActorsToMove)
```

<a id="sym-1055031"></a>

## FLevelInstanceMenuUtils::CreateEditMenu

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 161 · function

```
void FLevelInstanceMenuUtils::CreateEditMenu(UToolMenu * Menu,AActor * ContextActor)
```

AST · строки 161–189

```
163 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = ContextActor->GetWorld()->GetSubsystem<ULevelInstanceSubsystem>())
165   Объявляет — TArray<ILevelInstanceInterface*> LevelInstanceHierarchy;
166   Вызывает LevelInstanceSubsystem->ForEachLevelInstanceAncestorsAndSelf(ContextActor, [&LevelInstanceHierarchy](ILevelInstanceInterface* AncestorLevelInstance) { LevelInstanceHierarchy.Add(AncestorLevelInstance); return true; })
173   Если (LevelInstanceHierarchy.Num() == 1)
175     Объявляет — FToolMenuSection& Section = CreateLevelSection(Menu);
176     Вызывает CreateEditMenuEntry(Section, LevelInstanceHierarchy[0], ContextActor, true)
178   Иначе
178     Если (LevelInstanceHierarchy.Num() > 1)
180       Объявляет — FToolMenuSection& Section = CreateLevelSection(Menu);
181       Вызывает Section.AddSubMenu( "EditLevelInstances", LOCTEXT("EditLevelInstances", "Edit"), LOCTEXT("EditLevelInstancesPropertyTooltip", "Edit this level. Your changes will be applied to the level asset and to all other level instances based on it."), FNewToolMenuDelegate::CreateStatic(&CreateEditSubMenu, MoveTemp(LevelInstanceHierarchy), ContextActor) )
```

<a id="sym-1055032"></a>

## FLevelInstanceMenuUtils::CreateEditMenu::__anon31eebdf30502

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 167 · function

```
FLevelInstanceMenuUtils::CreateEditMenu::__anon31eebdf30502(ILevelInstanceInterface* AncestorLevelInstance)
```

Лямбда AST · строки 167–170

```
166 Захват лямбды — [&LevelInstanceHierarchy]
168 Вызывает LevelInstanceHierarchy.Add(AncestorLevelInstance)
169 Возвращает true
```

<a id="sym-1055033"></a>

## FLevelInstanceMenuUtils::CreateEditPropertyOverridesMenu

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 191 · function

```
void FLevelInstanceMenuUtils::CreateEditPropertyOverridesMenu(UToolMenu * Menu,AActor * ContextActor)
```

AST · строки 191–219

```
193 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = ContextActor->GetWorld()->GetSubsystem<ULevelInstanceSubsystem>())
195   Объявляет — TArray<ILevelInstanceInterface*> LevelInstanceHierarchy;
196   Вызывает LevelInstanceSubsystem->ForEachLevelInstanceAncestorsAndSelf(ContextActor, [&LevelInstanceHierarchy](ILevelInstanceInterface* AncestorLevelInstance) { LevelInstanceHierarchy.Add(AncestorLevelInstance); return true; })
203   Если (LevelInstanceHierarchy.Num() == 1)
205     Объявляет — FToolMenuSection& Section = CreateLevelSection(Menu);
206     Вызывает CreateEditPropertyOverridesMenuEntry(Section, LevelInstanceHierarchy[0], ContextActor, true)
208   Иначе
208     Если (LevelInstanceHierarchy.Num() > 1)
210       Объявляет — FToolMenuSection& Section = CreateLevelSection(Menu);
211       Вызывает Section.AddSubMenu( "PropertyOverrideLevelInstances", LOCTEXT("EditLevelInstancesPropertyOverrides", "Override"), LOCTEXT("EditLevelInstancesPropertyOverridesTooltip", "Edit only this level instance, without changing the level asset or any other level instances."), FNewToolMenuDelegate::CreateStatic(&CreateEditPropertyOverridesSubMenu, MoveTemp(LevelInstanceHierarchy), ContextActor) )
```

<a id="sym-1055034"></a>

## FLevelInstanceMenuUtils::CreateEditPropertyOverridesMenu::__anon31eebdf30602

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 197 · function

```
FLevelInstanceMenuUtils::CreateEditPropertyOverridesMenu::__anon31eebdf30602(ILevelInstanceInterface* AncestorLevelInstance)
```

Лямбда AST · строки 197–200

```
196 Захват лямбды — [&LevelInstanceHierarchy]
198 Вызывает LevelInstanceHierarchy.Add(AncestorLevelInstance)
199 Возвращает true
```

<a id="sym-1055035"></a>

## FLevelInstanceMenuUtils::CreateSaveCancelMenu

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 221 · function

```
void FLevelInstanceMenuUtils::CreateSaveCancelMenu(UToolMenu * Menu,AActor * ContextActor)
```

AST · строки 221–295

```
223 Объявляет — ILevelInstanceInterface* LevelInstanceEdit = nullptr;
224 Если (ContextActor)
226   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = ContextActor->GetWorld()->GetSubsystem<ULevelInstanceSubsystem>())
229     Записывает в LevelInstanceEdit значение LevelInstanceSubsystem->GetEditingPropertyOverridesLevelInstance()
230     Если (!LevelInstanceEdit)
232       Записывает в LevelInstanceEdit значение LevelInstanceSubsystem->GetEditingLevelInstance()
238 Если (!LevelInstanceEdit)
240   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GEditor->GetEditorWorldContext().World()->GetSubsystem<ULevelInstanceSubsystem>())
242     Записывает в LevelInstanceEdit значение LevelInstanceSubsystem->GetEditingPropertyOverridesLevelInstance()
247 Если (!LevelInstanceEdit)
249   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GEditor->GetEditorWorldContext().World()->GetSubsystem<ULevelInstanceSubsystem>())
251     Записывает в LevelInstanceEdit значение LevelInstanceSubsystem->GetEditingLevelInstance()
255 Если (LevelInstanceEdit)
257   Объявляет — FToolMenuSection& Section = CreateCurrentEditSection(Menu);
258   Если (LevelInstanceEdit->IsEditingPropertyOverrides())
260     Объявляет — FText CommitTooltip = LOCTEXT("LevelInstanceCommitPropertyOverridesTooltip", "Stop overriding this level instance and save any changes you've made.");
261     Объявляет — const bool bCanCommit = LevelInstanceEdit->CanExitEditPropertyOverrides(/*bDiscardEdits=*/false, &CommitTooltip);
263     Объявляет — FToolUIAction CommitAction;
264     Вызывает CommitAction.ExecuteAction.BindLambda([LevelInstanceEdit](const FToolMenuContext&) { LevelInstanceEdit->ExitEditPropertyOverrides(/*bDiscardEdits=*/false); })
265     Вызывает CommitAction.CanExecuteAction.BindLambda([bCanCommit](const FToolMenuContext&) { return bCanCommit; })
266     Вызывает Section.AddMenuEntry(NAME_None, LOCTEXT("LevelInstanceSavePropertyOverridesLabel", "Save Override(s)"), CommitTooltip, FSlateIcon(), CommitAction)
268     Объявляет — FText DiscardTooltip = LOCTEXT("LevelInstanceDiscardPropertyOverridesTooltip", "Stop overriding this level instance and discard any changes you've made.");
269     Объявляет — const bool bCanDiscard = LevelInstanceEdit->CanExitEditPropertyOverrides(/*bDiscardEdits=*/true, &DiscardTooltip);
271     Объявляет — FToolUIAction DiscardAction;
272     Вызывает DiscardAction.ExecuteAction.BindLambda([LevelInstanceEdit](const FToolMenuContext&) { LevelInstanceEdit->ExitEditPropertyOverrides(/*bDiscardEdits=*/true); })
273     Вызывает DiscardAction.CanExecuteAction.BindLambda([bCanDiscard](const FToolMenuContext&) { return bCanDiscard; })
274     Вызывает Section.AddMenuEntry(NAME_None, LOCTEXT("LevelInstanceCancelPropertyOverridesLabel", "Cancel Override(s)"), DiscardTooltip, FSlateIcon(), DiscardAction)
276   Иначе
278     Объявляет — FText CommitTooltip = LOCTEXT("LevelInstanceCommitTooltip", "Stop editing this level and save any changes you've made.");
279     Объявляет — const bool bCanCommit = LevelInstanceEdit->CanExitEdit(/*bDiscardEdits=*/false, &CommitTooltip);
281     Объявляет — FToolUIAction CommitAction;
282     Вызывает CommitAction.ExecuteAction.BindLambda([LevelInstanceEdit](const FToolMenuContext&) { LevelInstanceEdit->ExitEdit(/*bDiscardEdits=*/false); })
283     Вызывает CommitAction.CanExecuteAction.BindLambda([bCanCommit](const FToolMenuContext&) { return bCanCommit; })
284     Вызывает Section.AddMenuEntry(NAME_None, LOCTEXT("LevelInstanceSaveLabel", "Save"), CommitTooltip, FSlateIcon(), CommitAction)
286     Объявляет — FText DiscardTooltip = LOCTEXT("LevelInstanceDiscardTooltip", "Stop editing this level and discard any changes you've made.");
287     Объявляет — const bool bCanDiscard = LevelInstanceEdit->CanExitEdit(/*bDiscardEdits=*/true, &DiscardTooltip);
289     Объявляет — FToolUIAction DiscardAction;
290     Вызывает DiscardAction.ExecuteAction.BindLambda([LevelInstanceEdit](const FToolMenuContext&) { LevelInstanceEdit->ExitEdit(/*bDiscardEdits=*/true); })
291     Вызывает DiscardAction.CanExecuteAction.BindLambda([bCanDiscard](const FToolMenuContext&) { return bCanDiscard; })
292     Вызывает Section.AddMenuEntry(NAME_None, LOCTEXT("LevelInstanceCancelLabel", "Cancel"), DiscardTooltip, FSlateIcon(), DiscardAction)
```

<a id="sym-1055036"></a>

## FLevelInstanceMenuUtils::CreateSaveCancelMenu::__anon31eebdf30702

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 264 · function

```
FLevelInstanceMenuUtils::CreateSaveCancelMenu::__anon31eebdf30702(const FToolMenuContext&)
```

Лямбда AST · строки 264–264

```
264 Захват лямбды — [LevelInstanceEdit]
264 Вызывает LevelInstanceEdit->ExitEditPropertyOverrides(/*bDiscardEdits=*/false)
```

<a id="sym-1055037"></a>

## FLevelInstanceMenuUtils::CreateSaveCancelMenu::__anon31eebdf30802

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 265 · function

```
FLevelInstanceMenuUtils::CreateSaveCancelMenu::__anon31eebdf30802(const FToolMenuContext&)
```

Лямбда AST · строки 265–265

```
265 Захват лямбды — [bCanCommit]
265 Возвращает bCanCommit
```

<a id="sym-1055038"></a>

## FLevelInstanceMenuUtils::CreateSaveCancelMenu::__anon31eebdf30902

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 272 · function

```
FLevelInstanceMenuUtils::CreateSaveCancelMenu::__anon31eebdf30902(const FToolMenuContext&)
```

Лямбда AST · строки 272–272

```
272 Захват лямбды — [LevelInstanceEdit]
272 Вызывает LevelInstanceEdit->ExitEditPropertyOverrides(/*bDiscardEdits=*/true)
```

<a id="sym-1055039"></a>

## FLevelInstanceMenuUtils::CreateSaveCancelMenu::__anon31eebdf30a02

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 273 · function

```
FLevelInstanceMenuUtils::CreateSaveCancelMenu::__anon31eebdf30a02(const FToolMenuContext&)
```

Лямбда AST · строки 273–273

```
273 Захват лямбды — [bCanDiscard]
273 Возвращает bCanDiscard
```

<a id="sym-1055040"></a>

## FLevelInstanceMenuUtils::CreateSaveCancelMenu::__anon31eebdf30b02

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 282 · function

```
FLevelInstanceMenuUtils::CreateSaveCancelMenu::__anon31eebdf30b02(const FToolMenuContext&)
```

Лямбда AST · строки 282–282

```
282 Захват лямбды — [LevelInstanceEdit]
282 Вызывает LevelInstanceEdit->ExitEdit(/*bDiscardEdits=*/false)
```

<a id="sym-1055041"></a>

## FLevelInstanceMenuUtils::CreateSaveCancelMenu::__anon31eebdf30c02

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 283 · function

```
FLevelInstanceMenuUtils::CreateSaveCancelMenu::__anon31eebdf30c02(const FToolMenuContext&)
```

Лямбда AST · строки 283–283

```
283 Захват лямбды — [bCanCommit]
283 Возвращает bCanCommit
```

<a id="sym-1055042"></a>

## FLevelInstanceMenuUtils::CreateSaveCancelMenu::__anon31eebdf30d02

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 290 · function

```
FLevelInstanceMenuUtils::CreateSaveCancelMenu::__anon31eebdf30d02(const FToolMenuContext&)
```

Лямбда AST · строки 290–290

```
290 Захват лямбды — [LevelInstanceEdit]
290 Вызывает LevelInstanceEdit->ExitEdit(/*bDiscardEdits=*/true)
```

<a id="sym-1055043"></a>

## FLevelInstanceMenuUtils::CreateSaveCancelMenu::__anon31eebdf30e02

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 291 · function

```
FLevelInstanceMenuUtils::CreateSaveCancelMenu::__anon31eebdf30e02(const FToolMenuContext&)
```

Лямбда AST · строки 291–291

```
291 Захват лямбды — [bCanDiscard]
291 Возвращает bCanDiscard
```

<a id="sym-1055044"></a>

## FLevelInstanceMenuUtils::GetDefaultLevelInstanceClass

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 297 · function

```
UClass * FLevelInstanceMenuUtils::GetDefaultLevelInstanceClass(ELevelInstanceCreationType CreationType)
```

AST · строки 297–315

```
299 Если (CreationType == ELevelInstanceCreationType::PackedLevelActor)
301   Возвращает APackedLevelActor::StaticClass()
304 Объявляет — ULevelInstanceEditorSettings* LevelInstanceEditorSettings = GetMutableDefault<ULevelInstanceEditorSettings>();
305 Если (!LevelInstanceEditorSettings->LevelInstanceClassName.IsEmpty())
307   Объявляет — UClass* LevelInstanceClass = LoadClass<AActor>(nullptr, *LevelInstanceEditorSettings->LevelInstanceClassName, nullptr, LOAD_NoWarn);
308   Если (LevelInstanceClass && LevelInstanceClass->ImplementsInterface(ULevelInstanceInterface::StaticClass()))
310     Возвращает LevelInstanceClass
314 Возвращает ALevelInstance::StaticClass()
```

<a id="sym-1055045"></a>

## FLevelInstanceMenuUtils::AreAllSelectedLevelInstancesRootSelections

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 317 · function

```
bool FLevelInstanceMenuUtils::AreAllSelectedLevelInstancesRootSelections(const TArray<ILevelInstanceInterface * > & SelectedLevelInstances)
```

AST · строки 317–328

```
319 Перебор — for(ILevelInstanceInterface* LevelInstance : SelectedLevelInstances)
321   Если (CastChecked<AActor>(LevelInstance)->GetSelectionParent() != nullptr)
323     Возвращает false
327 Возвращает true
```

<a id="sym-1055046"></a>

## FLevelInstanceMenuUtils::CreateLevelInstanceFromSelection

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 330 · function

```
void FLevelInstanceMenuUtils::CreateLevelInstanceFromSelection(ULevelInstanceSubsystem * LevelInstanceSubsystem,ELevelInstanceCreationType CreationType,const TArray<AActor * > & ActorsToMove)
```

AST · строки 330–385

```
332 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::GetModuleChecked<IMainFrameModule>("MainFrame");
334 Объявляет — TSharedPtr<SWindow> NewLevelInstanceWindow = SNew(SWindow) .Title(FText::Format(LOCTEXT("NewLevelInstanceWindowTitle", "New {0}"), StaticEnum<ELevelInstanceCreationType>()->GetDisplayNameTextByValue((int64)CreationType))) .SupportsMinimize(false) .SupportsMaximize(false) .SizingRule(ESizingRule::Autosized);
341 Объявляет — TSharedRef<SNewLevelInstanceDialog> NewLevelInstanceDialog = SNew(SNewLevelInstanceDialog) .ParentWindow(NewLevelInstanceWindow) .PivotActors(ActorsToMove);
346 Объявляет — const bool bForceExternalActors = LevelInstanceSubsystem->GetWorld()->IsPartitionedWorld();
347 Объявляет — FNewLevelInstanceParams& DialogParams = NewLevelInstanceDialog->GetCreationParams();
348 Записывает в DialogParams.Type значение CreationType
349 Записывает в DialogParams.bAlwaysShowDialog значение GetDefault<ULevelInstanceEditorPerProjectUserSettings>()->bAlwaysShowDialog
350 Записывает в DialogParams.PivotType значение GetDefault<ULevelInstanceEditorPerProjectUserSettings>()->PivotType
351 Записывает в DialogParams.PivotActor значение DialogParams.PivotType == ELevelInstancePivotType::Actor ? ActorsToMove[0] : nullptr
352 Вызывает DialogParams.HideCreationType()
353 Вызывает DialogParams.SetForceExternalActors(bForceExternalActors)
354 Вызывает NewLevelInstanceWindow->SetContent(NewLevelInstanceDialog)
356 Если (GetDefault<ULevelInstanceEditorPerProjectUserSettings>()->bAlwaysShowDialog)
358   Вызывает FSlateApplication::Get().AddModalWindow(NewLevelInstanceWindow.ToSharedRef(), MainFrameModule.GetParentWindow())
361 Если (!GetDefault<ULevelInstanceEditorPerProjectUserSettings>()->bAlwaysShowDialog || NewLevelInstanceDialog->ClickedOk())
363   Объявляет — FNewLevelInstanceParams CreationParams(NewLevelInstanceDialog->GetCreationParams());
364   Вызывает ULevelInstanceEditorPerProjectUserSettings::UpdateFrom(CreationParams)
366   Объявляет — FNewLevelDialogModule& NewLevelDialogModule = FModuleManager::LoadModuleChecked<FNewLevelDialogModule>("NewLevelDialog");
367   Объявляет — FString TemplateMapPackage;
368   Объявляет — bool bOutIsPartitionedWorld = false;
369   Объявляет — const bool bShowPartitionedTemplates = false;
370   Объявляет — ULevelInstanceEditorSettings* LevelInstanceEditorSettings = GetMutableDefault<ULevelInstanceEditorSettings>();
371   Если (!LevelInstanceEditorSettings->TemplateMapInfos.Num() || NewLevelDialogModule.CreateAndShowTemplateDialog(MainFrameModule.GetParentWindow(), LOCTEXT("LevelInstanceTemplateDialog", "Choose Level Instance Template..."), GetMutableDefault<ULevelInstanceEditorSettings>()->TemplateMapInfos, TemplateMapPackage, bShowPartitionedTemplates, bOutIsPartitionedWorld))
373     Объявляет — UPackage* TemplatePackage = !TemplateMapPackage.IsEmpty() ? LoadPackage(nullptr, *TemplateMapPackage, LOAD_None) : nullptr;
375     Записывает в CreationParams.TemplateWorld значение TemplatePackage ? UWorld::FindWorldInPackage(TemplatePackage) : nullptr
376     Записывает в CreationParams.LevelInstanceClass значение GetDefaultLevelInstanceClass(CreationType)
377     Записывает в CreationParams.bEnableStreaming значение LevelInstanceEditorSettings->bEnableStreaming
379     Если (!LevelInstanceSubsystem->CreateLevelInstanceFrom(ActorsToMove, CreationParams))
381       Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("CreateFromSelectionFailMsg", "Failed to create from selection. Check log for details."), LOCTEXT("CreateFromSelectionFailTitle", "Create from selection failed"))
```

<a id="sym-1055047"></a>

## FLevelInstanceMenuUtils::CreateCreateMenu

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 387 · function

```
void FLevelInstanceMenuUtils::CreateCreateMenu(UToolMenu * ToolMenu,const TArray<AActor * > & ActorsToMove)
```

AST · строки 387–417

```
389 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GEditor->GetEditorWorldContext().World()->GetSubsystem<ULevelInstanceSubsystem>())
391   Если (LevelInstanceSubsystem->CanCreateLevelInstanceFrom(ActorsToMove))
393     Объявляет — FToolMenuSection& Section = ToolMenu->AddSection("ActorSelectionSectionName", LOCTEXT("ActorSelectionSectionLabel", "Actor Selection"));
395     Вызывает Section.AddMenuEntry( TEXT("CreateLevelInstance"), FText::Format(LOCTEXT("CreateFromSelectionLabel", "Create {0}..."), StaticEnum<ELevelInstanceCreationType>()->GetDisplayNameTextByValue((int64)ELevelInstanceCreationType::LevelInstance)), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.LevelInstance"), FExecuteAction::CreateLambda([LevelInstanceSubsystem, CopyActorsToMove = ActorsToMove] { CreateLevelInstanceFromSelection(LevelInstanceSubsystem, ELevelInstanceCreationType::LevelInstance, CopyActorsToMove); }))
405     Вызывает Section.AddMenuEntry( TEXT("CreatePackedLevelBlueprint"), FText::Format(LOCTEXT("CreateFromSelectionLabel", "Create {0}..."), StaticEnum<ELevelInstanceCreationType>()->GetDisplayNameTextByValue((int64)ELevelInstanceCreationType::PackedLevelActor)), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.PackedLevelActor"), FExecuteAction::CreateLambda([LevelInstanceSubsystem, CopyActorsToMove = ActorsToMove] { CreateLevelInstanceFromSelection(LevelInstanceSubsystem, ELevelInstanceCreationType::PackedLevelActor, CopyActorsToMove); }))
```

<a id="sym-1055048"></a>

## FLevelInstanceMenuUtils::CreateCreateMenu::__anon31eebdf30f02

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 401 · function

```
FLevelInstanceMenuUtils::CreateCreateMenu::__anon31eebdf30f02
```

Лямбда AST · строки 401–403

```
400 Захват лямбды — [LevelInstanceSubsystem, CopyActorsToMove = ActorsToMove]
402 Вызывает CreateLevelInstanceFromSelection(LevelInstanceSubsystem, ELevelInstanceCreationType::LevelInstance, CopyActorsToMove)
```

<a id="sym-1055049"></a>

## FLevelInstanceMenuUtils::CreateCreateMenu::__anon31eebdf31002

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 411 · function

```
FLevelInstanceMenuUtils::CreateCreateMenu::__anon31eebdf31002
```

Лямбда AST · строки 411–413

```
410 Захват лямбды — [LevelInstanceSubsystem, CopyActorsToMove = ActorsToMove]
412 Вызывает CreateLevelInstanceFromSelection(LevelInstanceSubsystem, ELevelInstanceCreationType::PackedLevelActor, CopyActorsToMove)
```

<a id="sym-1055050"></a>

## FLevelInstanceMenuUtils::CreateBreakSubMenu

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 419 · function

```
void FLevelInstanceMenuUtils::CreateBreakSubMenu(UToolMenu * Menu,const TArray<ILevelInstanceInterface * > & BreakableLevelInstances)
```

AST · строки 419–509

```
421 Объявляет — static int32 BreakLevels = 1;
422 Объявляет — ULevelInstanceEditorPerProjectUserSettings* Settings = GetMutableDefault<ULevelInstanceEditorPerProjectUserSettings>();
424 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GEditor->GetEditorWorldContext().World()->GetSubsystem<ULevelInstanceSubsystem>())
426   Объявляет — FToolMenuSection& Section = Menu->AddSection("Options", LOCTEXT("LevelInstanceBreakOptionsSection", "Options"));
428   Объявляет — FToolMenuEntry OrganizeInFoldersEntry = FToolMenuEntry::InitMenuEntry( "OrganizeInFolders", LOCTEXT("OrganizeActorsInFolders", "Keep Folders"), LOCTEXT( "OrganizeActorsInFoldersTooltip", "When checked, actors remain in the same folder as the level instance " "and use the same folder structure." "\nWhen unchecked, actors are placed at the root of the current level's hierarchy." ), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([Settings]() { Settings->bKeepFoldersDuringBreak = !Settings->bKeepFoldersDuringBreak; }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([Settings] { return Settings->bKeepFoldersDuringBreak ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), EUserInterfaceActionType::ToggleButton );
451   Записывает в OrganizeInFoldersEntry.bShouldCloseWindowAfterMenuSelection значение false
452   Вызывает Section.AddEntry(OrganizeInFoldersEntry)
454   Объявляет — TSharedRef<SWidget> MenuWidget = SNew(SBox) .Padding(FMargin(5, 2, 5, 0)) [ SNew(SNumericEntryBox<int32>) .MinValue(1) .Value_Lambda([]() { return BreakLevels; }) .OnValueChanged_Lambda([](int32 InValue) { BreakLevels = InValue; }) .ToolTipText(LOCTEXT("BreakLevelsTooltip", "Determines the depth of nested instances to break apart. Use 1 to break only the top level instance.")) .Label() [ SNumericEntryBox<int32>::BuildLabel(LOCTEXT("BreakDepthLabel", "Depth"), FLinearColor::White, FLinearColor::Transparent) ] ];
469   Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("SetBreakLevels", MenuWidget, FText::GetEmpty(), false))
471   Вызывает Section.AddSeparator(NAME_None)
473   Объявляет — FToolMenuEntry ExecuteEntry = FToolMenuEntry::InitMenuEntry( "ExecuteBreak", LOCTEXT("BreakLevelInstances_BreakLevelInstanceButton", "Break Level Instance(s)"), LOCTEXT("BreakLevelInstances_BreakLevelInstanceButtonTooltip", "Break apart the selected level instances using the settings above."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([CopyBreakableLevelInstances = BreakableLevelInstances, LevelInstanceSubsystem, Settings]() { const FText LevelInstanceBreakWarning = FText::Format( LOCTEXT( "BreakingLevelInstance", "You are about to break {0} level instance(s). This action cannot be undone. Are you sure ?" ), FText::AsNumber(CopyBreakableLevelInstances.Num()) ); if (FMessageDialog::Open(EAppMsgType::YesNo, LevelInstanceBreakWarning, LOCTEXT("BreakingLevelInstanceTitle", "Break Level Instances")) == EAppReturnType::Yes) { ELevelInstanceBreakFlags Flags = ELevelInstanceBreakFlags::None; if (Settings->bKeepFoldersDuringBreak) { Flags |= ELevelInstanceBreakFlags::KeepFolders; } for (ILevelInstanceInterface* LevelInstance : CopyBreakableLevelInstances) { LevelInstanceSubsystem->BreakLevelInstance(LevelInstance, BreakLevels, nullptr, Flags); } } }) ), EUserInterfaceActionType::Button );
507   Вызывает Section.AddEntry(ExecuteEntry)
```

<a id="sym-1055051"></a>

## FLevelInstanceMenuUtils::CreateBreakSubMenu::__anon31eebdf31102

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 440 · function

```
FLevelInstanceMenuUtils::CreateBreakSubMenu::__anon31eebdf31102()
```

Лямбда AST · строки 440–442

```
439 Захват лямбды — [Settings]
441 Записывает в Settings->bKeepFoldersDuringBreak значение !Settings->bKeepFoldersDuringBreak
```

<a id="sym-1055052"></a>

## FLevelInstanceMenuUtils::CreateBreakSubMenu::__anon31eebdf31202

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 445 · function

```
FLevelInstanceMenuUtils::CreateBreakSubMenu::__anon31eebdf31202
```

Лямбда AST · строки 445–447

```
444 Захват лямбды — [Settings]
446 Возвращает Settings->bKeepFoldersDuringBreak ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1055053"></a>

## FLevelInstanceMenuUtils::CreateBreakSubMenu::__anon31eebdf31302

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 460 · function

```
FLevelInstanceMenuUtils::CreateBreakSubMenu::__anon31eebdf31302()
```

Лямбда AST · строки 460–460

```
460 Захват лямбды — []
460 Возвращает BreakLevels
```

<a id="sym-1055054"></a>

## FLevelInstanceMenuUtils::CreateBreakSubMenu::__anon31eebdf31402

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 461 · function

```
FLevelInstanceMenuUtils::CreateBreakSubMenu::__anon31eebdf31402(int32 InValue)
```

Лямбда AST · строки 461–461

```
461 Захват лямбды — []
461 Записывает в BreakLevels значение InValue
```

<a id="sym-1055055"></a>

## FLevelInstanceMenuUtils::CreateBreakSubMenu::__anon31eebdf31502

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 480 · function

```
FLevelInstanceMenuUtils::CreateBreakSubMenu::__anon31eebdf31502()
```

Лямбда AST · строки 480–502

```
479 Захват лямбды — [CopyBreakableLevelInstances = BreakableLevelInstances, LevelInstanceSubsystem, Settings]
481 Объявляет — const FText LevelInstanceBreakWarning = FText::Format( LOCTEXT( "BreakingLevelInstance", "You are about to break {0} level instance(s). This action cannot be undone. Are you sure ?" ), FText::AsNumber(CopyBreakableLevelInstances.Num()) );
489 Если (FMessageDialog::Open(EAppMsgType::YesNo, LevelInstanceBreakWarning, LOCTEXT("BreakingLevelInstanceTitle", "Break Level Instances")) == EAppReturnType::Yes)
491   Объявляет — ELevelInstanceBreakFlags Flags = ELevelInstanceBreakFlags::None;
492   Если (Settings->bKeepFoldersDuringBreak)
494     Обновляет Flags операцией |= с ELevelInstanceBreakFlags::KeepFolders
497   Перебор — for (ILevelInstanceInterface* LevelInstance : CopyBreakableLevelInstances)
499     Вызывает LevelInstanceSubsystem->BreakLevelInstance(LevelInstance, BreakLevels, nullptr, Flags)
```

<a id="sym-1055056"></a>

## FLevelInstanceMenuUtils::CreateBreakMenu

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 511 · function

```
void FLevelInstanceMenuUtils::CreateBreakMenu(UToolMenu * Menu,const TArray<ILevelInstanceInterface * > & SelectedLevelInstances)
```

AST · строки 511–538

```
513 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GEditor->GetEditorWorldContext().World()->GetSubsystem<ULevelInstanceSubsystem>())
515   Объявляет — TArray<ILevelInstanceInterface*> BreakableLevelInstances;
516   Перебор — for (ILevelInstanceInterface* SelectedLevelInstance : SelectedLevelInstances)
518     Если (LevelInstanceSubsystem->CanBreakLevelInstance(SelectedLevelInstance))
520       Вызывает BreakableLevelInstances.Add(SelectedLevelInstance)
524   Если (BreakableLevelInstances.Num())
526     Объявляет — FToolMenuSection& Section = CreateLevelSection(Menu);
527     Вызывает Section.AddSubMenu( "BreakLevelInstances", LOCTEXT("BreakLevelInstances", "Break"), LOCTEXT("BreakLevelInstancesTooltip", "Break apart the selected level instances into their individual actors."), FNewToolMenuDelegate::CreateLambda([CopyOfBreakableLevelInstances = BreakableLevelInstances](UToolMenu* Menu) { CreateBreakSubMenu(Menu, CopyOfBreakableLevelInstances); }))
```

<a id="sym-1055057"></a>

## FLevelInstanceMenuUtils::CreateBreakMenu::__anon31eebdf31602

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 532 · function

```
FLevelInstanceMenuUtils::CreateBreakMenu::__anon31eebdf31602(UToolMenu* Menu)
```

Лямбда AST · строки 532–534

```
531 Захват лямбды — [CopyOfBreakableLevelInstances = BreakableLevelInstances]
533 Вызывает CreateBreakSubMenu(Menu, CopyOfBreakableLevelInstances)
```

<a id="sym-1055058"></a>

## FLevelInstanceMenuUtils::CreatePackedBlueprintMenu

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 540 · function

```
void FLevelInstanceMenuUtils::CreatePackedBlueprintMenu(UToolMenu * Menu,AActor * ContextActor)
```

AST · строки 540–585

```
542 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = ContextActor->GetWorld()->GetSubsystem<ULevelInstanceSubsystem>())
544   Объявляет — ILevelInstanceInterface* ContextLevelInstance = nullptr;
547   Вызывает LevelInstanceSubsystem->ForEachLevelInstanceAncestorsAndSelf(ContextActor, [LevelInstanceSubsystem, ContextActor, &ContextLevelInstance](ILevelInstanceInterface* Ancestor) { if (CastChecked<AActor>(Ancestor)->GetLevel() == ContextActor->GetWorld()->GetCurrentLevel()) { ContextLevelInstance = Ancestor; return false; } return true; })
557   Если (ContextLevelInstance && !ContextLevelInstance->IsEditing())
559     Объявляет — FToolMenuSection& Section = CreateLevelSection(Menu);
560     Операция — ;
561     Если (APackedLevelActor* PackedLevelActor = Cast<APackedLevelActor>(ContextLevelInstance))
563       Если (TSoftObjectPtr<UBlueprint> BlueprintAsset = Cast<UBlueprint>(PackedLevelActor->GetClass()->ClassGeneratedBy.Get()))
565         Объявляет — FToolUIAction UIAction;
566         Вызывает UIAction.ExecuteAction.BindLambda([ContextLevelInstance, BlueprintAsset](const FToolMenuContext& MenuContext) { FPackedLevelActorUtils::CreateOrUpdateBlueprint(ContextLevelInstance->GetWorldAsset(), BlueprintAsset); })
570         Вызывает UIAction.CanExecuteAction.BindLambda([](const FToolMenuContext& MenuContext) { return FPackedLevelActorUtils::CanPack() && GEditor->GetSelectedActorCount() > 0; })
575         Вызывает Section.AddMenuEntry( "UpdatePackedBlueprint", LOCTEXT("UpdatePackedBlueprint", "Update Packed Blueprint"), TAttribute<FText>(), TAttribute<FSlateIcon>(), UIAction)
```

<a id="sym-1055059"></a>

## FLevelInstanceMenuUtils::CreatePackedBlueprintMenu::__anon31eebdf31702

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 548 · function

```
FLevelInstanceMenuUtils::CreatePackedBlueprintMenu::__anon31eebdf31702(ILevelInstanceInterface* Ancestor)
```

Лямбда AST · строки 548–555

```
547 Захват лямбды — [LevelInstanceSubsystem, ContextActor, &ContextLevelInstance]
549 Если (CastChecked<AActor>(Ancestor)->GetLevel() == ContextActor->GetWorld()->GetCurrentLevel())
551   Записывает в ContextLevelInstance значение Ancestor
552   Возвращает false
554 Возвращает true
```

<a id="sym-1055060"></a>

## FLevelInstanceMenuUtils::CreatePackedBlueprintMenu::__anon31eebdf31802

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 567 · function

```
FLevelInstanceMenuUtils::CreatePackedBlueprintMenu::__anon31eebdf31802(const FToolMenuContext& MenuContext)
```

Лямбда AST · строки 567–569

```
566 Захват лямбды — [ContextLevelInstance, BlueprintAsset]
568 Вызывает FPackedLevelActorUtils::CreateOrUpdateBlueprint(ContextLevelInstance->GetWorldAsset(), BlueprintAsset)
```

<a id="sym-1055061"></a>

## FLevelInstanceMenuUtils::CreatePackedBlueprintMenu::__anon31eebdf31902

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 571 · function

```
FLevelInstanceMenuUtils::CreatePackedBlueprintMenu::__anon31eebdf31902(const FToolMenuContext& MenuContext)
```

Лямбда AST · строки 571–573

```
570 Захват лямбды — []
572 Возвращает FPackedLevelActorUtils::CanPack() && GEditor->GetSelectedActorCount() > 0
```

<a id="sym-1055062"></a>

## FLevelInstanceMenuUtils::CreateResetPropertyOverridesMenu

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 587 · function

```
void FLevelInstanceMenuUtils::CreateResetPropertyOverridesMenu(UToolMenu * Menu,const TArray<AActor * > & SelectedActors,const TArray<ILevelInstanceInterface * > & SelectedLevelInstances)
```

AST · строки 587–665

```
589 Если (!ULevelInstanceSettings::Get()->IsPropertyOverrideEnabled())
591   Завершает вызов без значения
594 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(GEditor->GetEditorWorldContext().World()))
596   Если (SelectedLevelInstances.Num() > 0 && SelectedActors.Num() == SelectedLevelInstances.Num())
598     Объявляет — bool bCanResetAllLevelInstances = true;
599     Перебор — for (ILevelInstanceInterface* SelectedLevelInstance : SelectedLevelInstances)
601       Если (!LevelInstanceSubsystem->CanResetPropertyOverrides(SelectedLevelInstance))
603         Записывает в bCanResetAllLevelInstances значение false
604         Выходит из ближайшего цикла или switch — break;
608     Если (bCanResetAllLevelInstances)
610       Объявляет — FToolMenuSection& Section = CreateLevelSection(Menu);
611       Объявляет — FToolUIAction UIAction;
612       Вызывает UIAction.ExecuteAction.BindLambda([LevelInstanceSubsystem, CopySelectedLevelInstance = SelectedLevelInstances](const FToolMenuContext& MenuContext) { for (ILevelInstanceInterface* LevelInstanceInterface : CopySelectedLevelInstance) { LevelInstanceSubsystem->ResetPropertyOverrides(LevelInstanceInterface); } })
620       Вызывает Section.AddMenuEntry( "ResetLevelInstancePropertyOverrides", LOCTEXT("ResetLevelInstancePropertyOverrides", "Reset Overrides"), TAttribute<FText>(), TAttribute<FSlateIcon>(), UIAction)
627       Завершает вызов без значения
631   Если (SelectedActors.Num() > 0)
633     Объявляет — bool bCanResetAllActors = true;
634     Перебор — for (AActor* SelectedActor : SelectedActors)
636       Если (!LevelInstanceSubsystem->CanResetPropertyOverridesForActor(SelectedActor))
638         Записывает в bCanResetAllActors значение false
639         Выходит из ближайшего цикла или switch — break;
643     Если (bCanResetAllActors)
645       Объявляет — FToolMenuSection& Section = CreateLevelSection(Menu);
646       Объявляет — FToolUIAction UIAction;
647       Вызывает UIAction.ExecuteAction.BindLambda([LevelInstanceSubsystem, CopySelectedActors = SelectedActors](const FToolMenuContext& MenuContext) { FScopedTransaction ResetPropertyOverridesTransaction(LOCTEXT("ResetPropertyOverrides", "Reset Property Override(s)")); for (AActor* SelectedActor : CopySelectedActors) { LevelInstanceSubsystem->ResetPropertyOverridesForActor(SelectedActor); } })
656       Вызывает Section.AddMenuEntry( "ResetLevelInstancePropertyOverrides", LOCTEXT("ResetLevelInstancePropertyOverrides", "Reset Overrides"), LOCTEXT("ResetLevelInstancePropertyOverridesTooltip", "Discard all overrides on the selected level instances, restoring them to match the level assets."), TAttribute<FSlateIcon>(), UIAction)
```

<a id="sym-1055063"></a>

## FLevelInstanceMenuUtils::CreateResetPropertyOverridesMenu::__anon31eebdf31a02

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 613 · function

```
FLevelInstanceMenuUtils::CreateResetPropertyOverridesMenu::__anon31eebdf31a02(const FToolMenuContext& MenuContext)
```

Лямбда AST · строки 613–618

```
612 Захват лямбды — [LevelInstanceSubsystem, CopySelectedLevelInstance = SelectedLevelInstances]
614 Перебор — for (ILevelInstanceInterface* LevelInstanceInterface : CopySelectedLevelInstance)
616   Вызывает LevelInstanceSubsystem->ResetPropertyOverrides(LevelInstanceInterface)
```

<a id="sym-1055064"></a>

## FLevelInstanceMenuUtils::CreateResetPropertyOverridesMenu::__anon31eebdf31b02

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 648 · function

```
FLevelInstanceMenuUtils::CreateResetPropertyOverridesMenu::__anon31eebdf31b02(const FToolMenuContext& MenuContext)
```

Лямбда AST · строки 648–654

```
647 Захват лямбды — [LevelInstanceSubsystem, CopySelectedActors = SelectedActors]
649 Объявляет — FScopedTransaction ResetPropertyOverridesTransaction(LOCTEXT("ResetPropertyOverrides", "Reset Property Override(s)"));
650 Перебор — for (AActor* SelectedActor : CopySelectedActors)
652   Вызывает LevelInstanceSubsystem->ResetPropertyOverridesForActor(SelectedActor)
```

<a id="sym-1055065"></a>

## FLevelInstanceMenuUtils::FLevelInstanceClassFilter::IsClassAllowed

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 671 · function

```
bool FLevelInstanceMenuUtils::FLevelInstanceClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 671–674

```
673 Возвращает InClass && InClass->ImplementsInterface(ULevelInstanceInterface::StaticClass()) && InClass->IsNative() && !InClass->HasAnyClassFlags(CLASS_Deprecated)
```

<a id="sym-1055066"></a>

## FLevelInstanceMenuUtils::FLevelInstanceClassFilter::IsUnloadedClassAllowed

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 676 · function

```
bool FLevelInstanceMenuUtils::FLevelInstanceClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 676–679

```
678 Возвращает false
```

<a id="sym-1055067"></a>

## FLevelInstanceMenuUtils::CreateBlueprintFromWorld

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 682 · function

```
void FLevelInstanceMenuUtils::CreateBlueprintFromWorld(UWorld * WorldAsset)
```

AST с фрагментами · строки 682–727

```
684 Объявляет — TSoftObjectPtr<UWorld> LevelInstancePtr(WorldAsset);
686 Объявляет — int32 LastSlashIndex = 0;
687 Объявляет — FString LongPackageName = LevelInstancePtr.GetLongPackageName();
688 Вызывает LongPackageName.FindLastChar('/', LastSlashIndex)
690 Объявляет — FString PackagePath = LongPackageName.Mid(0, LastSlashIndex == INDEX_NONE ? MAX_int32 : LastSlashIndex);
691 Объявляет — FString AssetName = "BP_" + LevelInstancePtr.GetAssetName();
692 Объявляет — IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
694 Объявляет — UBlueprintFactory* BlueprintFactory = NewObject<UBlueprintFactory>();
695 Вызывает BlueprintFactory->AddToRoot()
696 Вызывает BlueprintFactory->OnConfigurePropertiesDelegate.BindLambda([](FClassViewerInitializationOptions* Options) { Options->bShowDefaultClasses = false; Options->bIsBlueprintBaseOnly = false; Options->InitiallySelectedClass = ALevelInstance::StaticClass(); Options->bIsActorsOnly = true; Options->ClassFilters.Add(MakeShareable(new FLevelInstanceClassFilter)); })
704 Операция — ON_SCOPE_EXIT { BlueprintFactory->OnConfigurePropertiesDelegate.Unbind()
707 Вызывает BlueprintFactory->RemoveFromRoot()
```

<a id="sym-1055068"></a>

## FLevelInstanceMenuUtils::CreateBlueprintFromWorld::__anon31eebdf31c02

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 697 · function

```
FLevelInstanceMenuUtils::CreateBlueprintFromWorld::__anon31eebdf31c02(FClassViewerInitializationOptions* Options)
```

Лямбда AST · строки 697–703

```
696 Захват лямбды — []
698 Записывает в Options->bShowDefaultClasses значение false
699 Записывает в Options->bIsBlueprintBaseOnly значение false
700 Записывает в Options->InitiallySelectedClass значение ALevelInstance::StaticClass()
701 Записывает в Options->bIsActorsOnly значение true
702 Вызывает Options->ClassFilters.Add(MakeShareable(new FLevelInstanceClassFilter))
```

<a id="sym-1055069"></a>

## FLevelInstanceMenuUtils::CreateBlueprintFromMenu

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 729 · function

```
void FLevelInstanceMenuUtils::CreateBlueprintFromMenu(UToolMenu * Menu,FAssetData WorldAsset)
```

AST · строки 729–747

```
731 Объявляет — FToolMenuSection& Section = CreateLevelSection(Menu);
732 Объявляет — FToolUIAction UIAction;
733 Вызывает UIAction.ExecuteAction.BindLambda([WorldAsset](const FToolMenuContext& MenuContext) { if (UWorld* World = Cast<UWorld>(WorldAsset.GetAsset())) { CreateBlueprintFromWorld(World); } })
741 Вызывает Section.AddMenuEntry( "CreateLevelInstanceBlueprint", LOCTEXT("CreateLevelInstanceBlueprint", "New Blueprint..."), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.LevelInstance"), UIAction)
```

<a id="sym-1055070"></a>

## FLevelInstanceMenuUtils::CreateBlueprintFromMenu::__anon31eebdf31d02

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 734 · function

```
FLevelInstanceMenuUtils::CreateBlueprintFromMenu::__anon31eebdf31d02(const FToolMenuContext& MenuContext)
```

Лямбда AST · строки 734–739

```
733 Захват лямбды — [WorldAsset]
735 Если (UWorld* World = Cast<UWorld>(WorldAsset.GetAsset()))
737   Вызывает CreateBlueprintFromWorld(World)
```

<a id="sym-1055071"></a>

## FLevelInstanceMenuUtils::AddPartitionedStreamingSupportFromWorld

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 749 · function

```
void FLevelInstanceMenuUtils::AddPartitionedStreamingSupportFromWorld(UWorld * WorldAsset)
```

AST · строки 749–805

```
751 Если (WorldAsset->GetStreamingLevels().Num())
753   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("AddPartitionedLevelInstanceStreamingSupportError_SubLevels", "Cannot convert this world has it contains sublevels."))
754   Завершает вызов без значения
757 Если (WorldAsset->WorldType != EWorldType::Inactive)
759   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("AddPartitionedLevelInstanceStreamingSupportError_Loaded", "Cannot convert this world has it's already loaded in the editor."))
760   Завершает вызов без значения
763 Объявляет — bool bSuccess = false;
764 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
765 Вызывает ULevelInstanceSubsystem::ResetLoadersForWorldAsset(WorldAsset->GetPackage()->GetName())
767 Объявляет — FWorldPartitionConverter::FParameters Parameters;
768 Записывает в Parameters.bConvertSubLevels значение false
769 Записывает в Parameters.bEnableStreaming значение false
770 Записывает в Parameters.bUseActorFolders значение true
772 Если (FWorldPartitionConverter::Convert(WorldAsset, Parameters))
774   Объявляет — TArray<UPackage*> PackagesToSave = WorldAsset->PersistentLevel->GetLoadedExternalObjectPackages();
775   Объявляет — TSet<UPackage*> PackagesToSaveSet(PackagesToSave);
777   Вызывает PackagesToSaveSet.Add(WorldAsset->GetPackage())
779   Объявляет — const bool bPromptUserToSave = false;
780   Объявляет — const bool bSaveMapPackages = true;
781   Объявляет — const bool bSaveContentPackages = true;
782   Объявляет — const bool bFastSave = false;
783   Объявляет — const bool bNotifyNoPackagesSaved = false;
784   Объявляет — const bool bCanBeDeclined = true;
786   Если (FEditorFileUtils::SaveDirtyPackages(bPromptUserToSave, bSaveMapPackages, bSaveContentPackages, bFastSave, bNotifyNoPackagesSaved, bCanBeDeclined, nullptr, [&PackagesToSaveSet](UPackage* PackageToSave) { return !PackagesToSaveSet.Contains(PackageToSave); }))
788     Записывает в bSuccess значение true
789     Перебор — for (UPackage* PackageToSave : PackagesToSave)
791       Если (PackageToSave->IsDirty())
793         Вызывает UE_LOGF(LogLevelInstanceEditor, Error, "Package '%ls' failed to save", *PackageToSave->GetName())
794         Записывает в bSuccess значение false
795         Выходит из ближайшего цикла или switch — break;
801 Если (!bSuccess)
803   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("AddPartitionedLevelInstanceStreamingSupportError", "An error occured when adding partitioned level instance streaming support, check logs for details.."))
```

<a id="sym-1055072"></a>

## FLevelInstanceMenuUtils::AddPartitionedStreamingSupportFromWorld::__anon31eebdf31e02

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 786 · function

```
FLevelInstanceMenuUtils::AddPartitionedStreamingSupportFromWorld::__anon31eebdf31e02(UPackage* PackageToSave)
```

Лямбда AST · строки 786–786

```
786 Захват лямбды — [&PackagesToSaveSet]
786 Возвращает !PackagesToSaveSet.Contains(PackageToSave)
```

<a id="sym-1055073"></a>

## FLevelInstanceMenuUtils::UpdatePackedBlueprintsFromMenu

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 807 · function

```
void FLevelInstanceMenuUtils::UpdatePackedBlueprintsFromMenu(UToolMenu * Menu,FAssetData WorldAsset)
```

AST · строки 807–827

```
809 Объявляет — FToolMenuSection& Section = CreateLevelSection(Menu);
810 Объявляет — FToolUIAction UIAction;
811 Вызывает UIAction.CanExecuteAction.BindLambda([](const FToolMenuContext& MenuContext) { return FPackedLevelActorUtils::CanPack(); })
815 Вызывает UIAction.ExecuteAction.BindLambda([WorldAsset](const FToolMenuContext& MenuContext) { return FPackedLevelActorUtils::UpdateAllPackedBlueprintsForWorldAssetBlueprint(TSoftObjectPtr<UWorld>(WorldAsset.GetSoftObjectPath())); })
820 Вызывает Section.AddMenuEntry( "UpdatePackedBlueprintsFromMenu", LOCTEXT("UpdatePackedBlueprintsFromMenu", "Update Packed Blueprints"), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.PackedLevelActor"), UIAction )
```

<a id="sym-1055074"></a>

## FLevelInstanceMenuUtils::UpdatePackedBlueprintsFromMenu::__anon31eebdf31f02

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 812 · function

```
FLevelInstanceMenuUtils::UpdatePackedBlueprintsFromMenu::__anon31eebdf31f02(const FToolMenuContext& MenuContext)
```

Лямбда AST · строки 812–814

```
811 Захват лямбды — []
813 Возвращает FPackedLevelActorUtils::CanPack()
```

<a id="sym-1055075"></a>

## FLevelInstanceMenuUtils::UpdatePackedBlueprintsFromMenu::__anon31eebdf32002

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 816 · function

```
FLevelInstanceMenuUtils::UpdatePackedBlueprintsFromMenu::__anon31eebdf32002(const FToolMenuContext& MenuContext)
```

Лямбда AST · строки 816–818

```
815 Захват лямбды — [WorldAsset]
817 Возвращает FPackedLevelActorUtils::UpdateAllPackedBlueprintsForWorldAssetBlueprint(TSoftObjectPtr<UWorld>(WorldAsset.GetSoftObjectPath()))
```

<a id="sym-1055076"></a>

## FLevelInstanceMenuUtils::AddPartitionedStreamingSupportFromMenu

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 829 · function

```
void FLevelInstanceMenuUtils::AddPartitionedStreamingSupportFromMenu(UToolMenu * Menu,FAssetData WorldAsset)
```

AST · строки 829–852

```
831 Объявляет — FName WorldAssetName = WorldAsset.PackageName;
832 Если (!ULevel::GetIsLevelPartitionedFromPackage(WorldAssetName))
834   Объявляет — FToolMenuSection& Section = CreateLevelSection(Menu);
835   Объявляет — FToolUIAction UIAction;
836   Вызывает UIAction.ExecuteAction.BindLambda([WorldAsset](const FToolMenuContext& MenuContext) { if (UWorld* World = Cast<UWorld>(WorldAsset.GetAsset())) { AddPartitionedStreamingSupportFromWorld(World); } })
844   Вызывает Section.AddMenuEntry( "AddPartitionedStreamingSupportFromMenu", LOCTEXT("AddPartitionedStreamingSupportFromMenu", "Add Partitioned Streaming Support"), TAttribute<FText>(), TAttribute<FSlateIcon>(), UIAction )
```

<a id="sym-1055077"></a>

## FLevelInstanceMenuUtils::AddPartitionedStreamingSupportFromMenu::__anon31eebdf32102

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 837 · function

```
FLevelInstanceMenuUtils::AddPartitionedStreamingSupportFromMenu::__anon31eebdf32102(const FToolMenuContext& MenuContext)
```

Лямбда AST · строки 837–842

```
836 Захват лямбды — [WorldAsset]
838 Если (UWorld* World = Cast<UWorld>(WorldAsset.GetAsset()))
840   Вызывает AddPartitionedStreamingSupportFromWorld(World)
```

<a id="sym-1055078"></a>

## FLevelInstanceActorDetailsSCSEditorUICustomization::GetInstance

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 858 · function

```
TSharedPtr<FLevelInstanceActorDetailsSCSEditorUICustomization> FLevelInstanceActorDetailsSCSEditorUICustomization::GetInstance()
```

AST · строки 858–865

```
860 Если (!Instance)
862   Записывает в Instance значение MakeShareable(new FLevelInstanceActorDetailsSCSEditorUICustomization())
864 Возвращает Instance
```

<a id="sym-1055079"></a>

## FLevelInstanceActorDetailsSCSEditorUICustomization::HideComponentsTree

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 867 · function

```
bool FLevelInstanceActorDetailsSCSEditorUICustomization::HideComponentsTree(TArrayView<UObject * > Context) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 867–867

```
867 Возвращает false
```

<a id="sym-1055080"></a>

## FLevelInstanceActorDetailsSCSEditorUICustomization::HideComponentsFilterBox

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 869 · function

```
bool FLevelInstanceActorDetailsSCSEditorUICustomization::HideComponentsFilterBox(TArrayView<UObject * > Context) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 869–869

```
869 Возвращает false
```

<a id="sym-1055081"></a>

## FLevelInstanceActorDetailsSCSEditorUICustomization::HideAddComponentButton

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 871 · function

```
bool FLevelInstanceActorDetailsSCSEditorUICustomization::HideAddComponentButton(TArrayView<UObject * > Context) const
```

Возвращает результат ShouldHide с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 871–871

```
871 Возвращает ShouldHide(Context)
```

<a id="sym-1055082"></a>

## FLevelInstanceActorDetailsSCSEditorUICustomization::HideBlueprintButtons

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 873 · function

```
bool FLevelInstanceActorDetailsSCSEditorUICustomization::HideBlueprintButtons(TArrayView<UObject * > Context) const
```

Возвращает результат ShouldHide с аргументами Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 873–873

```
873 Возвращает ShouldHide(Context)
```

<a id="sym-1055083"></a>

## FLevelInstanceActorDetailsSCSEditorUICustomization::ShouldHide

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 875 · function

```
bool FLevelInstanceActorDetailsSCSEditorUICustomization::ShouldHide(TArrayView<UObject * > Context) const
```

AST · строки 875–889

```
877 Перебор — for (const UObject* ContextObject : Context)
879   Если (const AActor* ActorContext = Cast<AActor>(ContextObject))
881     Если (ActorContext->IsInLevelInstance() && !ActorContext->IsInEditLevelInstance())
883       Возвращает true
888 Возвращает false
```

<a id="sym-1055084"></a>

## FLevelInstanceEditorModule::OnLevelEditorCreated

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 897 · function

```
void FLevelInstanceEditorModule::OnLevelEditorCreated(TSharedPtr<ILevelEditor> InLevelEditor)
```

Передаёт управление RegisterToFirstLevelEditor без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 897–900

```
899 Вызывает RegisterToFirstLevelEditor()
```

<a id="sym-1055085"></a>

## FLevelInstanceEditorModule::OnCreateActorBrowserColumns

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 902 · function

```
void FLevelInstanceEditorModule::OnCreateActorBrowserColumns(FSceneOutlinerInitializationOptions & InitOptions,UWorld * World)
```

AST · строки 902–912

```
904 Если (GetDefault<ULevelInstanceSettings>()->IsPropertyOverrideEnabled())
906   Объявляет — FSceneOutlinerColumnInfo ColumnInfo(ESceneOutlinerColumnVisibility::Invisible, 8, FCreateSceneOutlinerColumn::CreateRaw(this, &FLevelInstanceEditorModule::CreateLevelInstanceColumn), true, TOptional<float>(), LOCTEXT("LevelInstanceColumnName", "Level Instance Overrides"));
910   Вызывает InitOptions.ColumnMap.Add(FLevelInstanceSceneOutlinerColumn::GetID(), ColumnInfo)
```

<a id="sym-1055086"></a>

## FLevelInstanceEditorModule::RegisterToFirstLevelEditor

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 914 · function

```
void FLevelInstanceEditorModule::RegisterToFirstLevelEditor()
```

AST · строки 914–936

```
916 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
917 Объявляет — TSharedPtr<ILevelEditor> FirstLevelEditor = LevelEditorModule.GetFirstLevelEditor();
918 Если (FirstLevelEditor.IsValid())
920   Вызывает FirstLevelEditor->AddActorDetailsSCSEditorUICustomization(FLevelInstanceActorDetailsSCSEditorUICustomization::GetInstance())
922   Объявляет — FEditorModeTools& LevelEditorModeManager = FirstLevelEditor->GetEditorModeManager();
923   Вызывает LevelEditorModeManager.OnEditorModeIDChanged().AddRaw(this, &FLevelInstanceEditorModule::OnEditorModeIDChanged)
926   Записывает в DefaultBehaviorSource значение ULevelInstanceEditorMode::CreateDefaultModeBehaviorSource(LevelEditorModeManager.GetInteractiveToolsContext())
927   Вызывает LevelEditorModeManager.GetInteractiveToolsContext()->InputRouter->RegisterSource(DefaultBehaviorSource.GetInterface())
934   Вызывает LevelEditorModule.OnLevelEditorCreated().RemoveAll(this)
```

<a id="sym-1055087"></a>

## FLevelInstanceEditorModule::GetBrowseToLevelInstanceAsset

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 938 · function

```
FTopLevelAssetPath FLevelInstanceEditorModule::GetBrowseToLevelInstanceAsset(const UObject * Object) const
```

AST · строки 938–943

```
941 Объявляет — const ILevelInstanceInterface* LevelInstanceInterface = CastChecked<ILevelInstanceInterface>(Object);
942 Возвращает LevelInstanceInterface->GetWorldAsset().GetUniqueID().GetAssetPath()
```

<a id="sym-1055088"></a>

## FLevelInstanceEditorModule::StartupModule

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 945 · function

```
void FLevelInstanceEditorModule::StartupModule()
```

AST · строки 945–1019

```
947 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
948 Если (TSharedPtr<ILevelEditor> FirstLevelEditor = LevelEditorModule.GetFirstLevelEditor())
950   Вызывает RegisterToFirstLevelEditor()
952 Иначе
954   Вызывает LevelEditorModule.OnLevelEditorCreated().AddRaw(this, &FLevelInstanceEditorModule::OnLevelEditorCreated)
957 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
958 Вызывает SceneOutlinerModule.OnCreateActorBrowserColumns().AddRaw(this, &FLevelInstanceEditorModule::OnCreateActorBrowserColumns)
960 Вызывает ExtendContextMenu()
962 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
963 Вызывает PropertyModule.RegisterCustomClassLayout("LevelInstance", FOnGetDetailCustomizationInstance::CreateStatic(&FLevelInstanceActorDetails::MakeInstance))
964 Вызывает PropertyModule.RegisterCustomClassLayout("LevelInstancePivot", FOnGetDetailCustomizationInstance::CreateStatic(&FLevelInstancePivotDetails::MakeInstance))
965 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("WorldPartitionActorFilter", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FLevelInstanceFilterPropertyTypeCustomization::MakeInstance, false), MakeShared<FLevelInstancePropertyTypeIdentifier>(false))
966 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("WorldPartitionActorFilter", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FLevelInstanceFilterPropertyTypeCustomization::MakeInstance, true), MakeShared<FLevelInstancePropertyTypeIdentifier>(true))
967 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
970 Вызывает check(GEditor)
971 Вызывает GEditor->OnLevelActorDeleted().AddRaw(this, &FLevelInstanceEditorModule::OnLevelActorDeleted)
973 Вызывает EditorLevelUtils::CanMoveActorToLevelDelegate.AddRaw(this, &FLevelInstanceEditorModule::CanMoveActorToLevel)
976 Операция — class FLevelInstanceActorDescFilter : public IWorldPartitionActorLoaderInterface::FActorDescFilter { public: bool PassFilter(class UWorld* InWorld, const FWorldPartitionHandle& InHandle) override { if (UWorld* OwningWorld = InWorld->PersistentLevel->GetWorld()) { if (ULevelInstanceSubsystem* LevelInstanceSubsystem = OwningWorld->GetSubsystem<ULevelInstanceSubsystem>()) { return LevelInstanceSubsystem->PassLevelInstanceFilter(InWorld, InHandle); } } return true; } // Leave [0, 19] for Game code virtual uint32 GetFilterPriority() const override { return 20; } virtual FText* GetFilterReason() const override { static FText UnloadedReason(LOCTEXT("LevelInstanceActorDescFilterReason", "Filtered")); return &UnloadedReason; } }
1001 Вызывает IWorldPartitionActorLoaderInterface::RegisterActorDescFilter(MakeShareable<IWorldPartitionActorLoaderInterface::FActorDescFilter>(new FLevelInstanceActorDescFilter()))
1003 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
1004 Объявляет — FMessageLogInitializationOptions InitOptions;
1005 Записывает в InitOptions.bShowFilters значение true
1006 Записывает в InitOptions.bShowPages значение false
1007 Записывает в InitOptions.bAllowClear значение true
1008 Вызывает MessageLogModule.RegisterLogListing("PackedLevelActor", LOCTEXT("PackedLevelActorLog", "Packed Level Actor Log"), InitOptions)
1010 Вызывает FLevelInstanceEditorModeCommands::Register()
1012 Вызывает ULevelInstanceSubsystem::RegisterPrimitiveColorHandler()
1014 Если (UBrowseToAssetOverrideSubsystem* BrowseToAssetOverrideSubsystem = UBrowseToAssetOverrideSubsystem::Get())
1016   Вызывает BrowseToAssetOverrideSubsystem->RegisterBrowseToAssetOverrideForInterface<ILevelInstanceInterface>( FGetBrowseToAssetOverrideDelegate::CreateRaw(this, &FLevelInstanceEditorModule::GetBrowseToLevelInstanceAsset))
```

<a id="sym-1055089"></a>

## FLevelInstanceEditorModule::StartupModule::FLevelInstanceActorDescFilter::PassFilter

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 979 · function

```
bool FLevelInstanceEditorModule::StartupModule::FLevelInstanceActorDescFilter::PassFilter(class UWorld * InWorld,const FWorldPartitionHandle & InHandle)
```

AST · строки 979–990

```
981 Если (UWorld* OwningWorld = InWorld->PersistentLevel->GetWorld())
983   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = OwningWorld->GetSubsystem<ULevelInstanceSubsystem>())
985     Возвращает LevelInstanceSubsystem->PassLevelInstanceFilter(InWorld, InHandle)
989 Возвращает true
```

<a id="sym-1055090"></a>

## FLevelInstanceEditorModule::StartupModule::FLevelInstanceActorDescFilter::GetFilterPriority

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 993 · function

```
uint32 FLevelInstanceEditorModule::StartupModule::FLevelInstanceActorDescFilter::GetFilterPriority() const
```

AST · строки 993–993

```
993 Возвращает 20
```

<a id="sym-1055091"></a>

## FLevelInstanceEditorModule::StartupModule::FLevelInstanceActorDescFilter::GetFilterReason

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 995 · function

```
FText * FLevelInstanceEditorModule::StartupModule::FLevelInstanceActorDescFilter::GetFilterReason() const
```

AST · строки 995–999

```
997 Объявляет — static FText UnloadedReason(LOCTEXT("LevelInstanceActorDescFilterReason", "Filtered"));
998 Возвращает &UnloadedReason
```

<a id="sym-1055092"></a>

## FLevelInstanceEditorModule::ShutdownModule

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 1021 · function

```
void FLevelInstanceEditorModule::ShutdownModule()
```

AST · строки 1021–1058

```
1023 Если (UBrowseToAssetOverrideSubsystem* BrowseToAssetOverrideSubsystem = UBrowseToAssetOverrideSubsystem::Get())
1025   Вызывает BrowseToAssetOverrideSubsystem->UnregisterBrowseToAssetOverrideForInterface<ILevelInstanceInterface>()
1028 Вызывает ULevelInstanceSubsystem::UnregisterPrimitiveColorHandler()
1030 Если (FModuleManager::Get().IsModuleLoaded("LevelEditor"))
1032   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
1033   Вызывает LevelEditorModule.OnLevelEditorCreated().RemoveAll(this)
1034   Если (TSharedPtr<ILevelEditor> FirstLevelEditor = LevelEditorModule.GetFirstLevelEditor())
1036     Вызывает FirstLevelEditor->RemoveActorDetailsSCSEditorUICustomization(FLevelInstanceActorDetailsSCSEditorUICustomization::GetInstance())
1037     Если (!IsEngineExitRequested())
1039       Вызывает FirstLevelEditor->GetEditorModeManager().OnEditorModeIDChanged().RemoveAll(this)
1040       Вызывает FirstLevelEditor->GetEditorModeManager().GetInteractiveToolsContext()->InputRouter->DeregisterSource(DefaultBehaviorSource.GetInterface())
1044   Записывает в DefaultBehaviorSource значение nullptr
1047 Если (FSceneOutlinerModule* SceneOutlinerModule = FModuleManager::GetModulePtr<FSceneOutlinerModule>("SceneOutliner"))
1049   Вызывает SceneOutlinerModule->OnCreateActorBrowserColumns().RemoveAll(this)
1052 Если (GEditor)
1054   Вызывает GEditor->OnLevelActorDeleted().RemoveAll(this)
1057 Вызывает EditorLevelUtils::CanMoveActorToLevelDelegate.RemoveAll(this)
```

<a id="sym-1055093"></a>

## FLevelInstanceEditorModule::CreateLevelInstanceColumn

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 1060 · function

```
TSharedRef<ISceneOutlinerColumn> FLevelInstanceEditorModule::CreateLevelInstanceColumn(ISceneOutliner & SceneOutliner) const
```

AST · строки 1060–1063

```
1062 Возвращает MakeShareable(new FLevelInstanceSceneOutlinerColumn(SceneOutliner))
```

<a id="sym-1055094"></a>

## FLevelInstanceEditorModule::OnEditorModeIDChanged

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 1065 · function

```
void FLevelInstanceEditorModule::OnEditorModeIDChanged(const FEditorModeID & InModeID,bool bIsEnteringMode)
```

AST · строки 1065–1071

```
1067 Если (InModeID == ULevelInstanceEditorMode::EM_LevelInstanceEditorModeId && !bIsEnteringMode)
1069   Вызывает ExitEditorModeEvent.Broadcast()
```

<a id="sym-1055095"></a>

## FLevelInstanceEditorModule::BroadcastTryExitEditorMode

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 1073 · function

```
void FLevelInstanceEditorModule::BroadcastTryExitEditorMode()
```

Передаёт управление TryExitEditorModeEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1073–1076

```
1075 Вызывает TryExitEditorModeEvent.Broadcast()
```

<a id="sym-1055096"></a>

## FLevelInstanceEditorModule::UpdateEditorMode

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 1078 · function

```
void FLevelInstanceEditorModule::UpdateEditorMode(bool bActivated)
```

AST · строки 1078–1092

```
1080 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
1081 Если (TSharedPtr<ILevelEditor> FirstLevelEditor = LevelEditorModule.GetFirstLevelEditor())
1083   Если (bActivated && !FirstLevelEditor->GetEditorModeManager().IsModeActive(ULevelInstanceEditorMode::EM_LevelInstanceEditorModeId))
1085     Вызывает FirstLevelEditor->GetEditorModeManager().ActivateMode(ULevelInstanceEditorMode::EM_LevelInstanceEditorModeId)
1087   Иначе
1087     Если (!bActivated && FirstLevelEditor->GetEditorModeManager().IsModeActive(ULevelInstanceEditorMode::EM_LevelInstanceEditorModeId))
1089       Вызывает FirstLevelEditor->GetEditorModeManager().DeactivateMode(ULevelInstanceEditorMode::EM_LevelInstanceEditorModeId)
```

<a id="sym-1055097"></a>

## FLevelInstanceEditorModule::OnLevelActorDeleted

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 1094 · function

```
void FLevelInstanceEditorModule::OnLevelActorDeleted(AActor * Actor)
```

AST · строки 1094–1100

```
1096 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = Actor->GetWorld()->GetSubsystem<ULevelInstanceSubsystem>())
1098   Вызывает LevelInstanceSubsystem->OnActorDeleted(Actor)
```

<a id="sym-1055098"></a>

## FLevelInstanceEditorModule::CanMoveActorToLevel

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 1102 · function

```
void FLevelInstanceEditorModule::CanMoveActorToLevel(const AActor * ActorToMove,const ULevel * DestLevel,bool & bOutCanMove)
```

AST · строки 1102–1115

```
1104 Если (UWorld* World = ActorToMove->GetWorld())
1106   Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = World->GetSubsystem<ULevelInstanceSubsystem>())
1108     Если (!LevelInstanceSubsystem->CanMoveActorToLevel(ActorToMove))
1110       Записывает в bOutCanMove значение false
1111       Завершает вызов без значения
```

<a id="sym-1055099"></a>

## FLevelInstanceEditorModule::ExtendContextMenu

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 1117 · function

```
void FLevelInstanceEditorModule::ExtendContextMenu()
```

AST · строки 1117–1252

```
1119 Если (UToolMenu* BuildMenu = UToolMenus::Get()->ExtendMenu("LevelEditor.MainMenu.Build"))
1121   Объявляет — FToolMenuSection& Section = BuildMenu->AddSection("LevelEditorLevelInstance", LOCTEXT("PackedLevelActorsHeading", "Packed Level Actor"));
1122   Объявляет — FUIAction PackAction( FExecuteAction::CreateLambda([]() { FPackedLevelActorUtils::PackAllLoadedActors(); }), FCanExecuteAction::CreateLambda([]() { return FPackedLevelActorUtils::CanPack(); }), FIsActionChecked(), FIsActionButtonVisible());
1134   Объявляет — FToolMenuEntry& Entry = Section.AddMenuEntry(NAME_None, LOCTEXT("PackLevelActorsTitle", "Pack Level Actors"), LOCTEXT("PackLevelActorsTooltip", "Update packed level actor blueprints"), FSlateIcon(), PackAction, EUserInterfaceActionType::Button);
1138 Объявляет — auto AddDynamicSection = [](UToolMenu* ToolMenu) { if (GEditor->GetPIEWorldContext()) { return; } if (GetDefault<ULevelInstanceSettings>()->IsLevelInstanceDisabled()) { return; } // Build Selection for Menus TArray<AActor*> SelectedActors; TArray<ILevelInstanceInterface*> SelectedLevelInstances; SelectedActors.Reserve(GEditor->GetSelectedActorCount()); SelectedLevelInstances.Reserve(GEditor->GetSelectedActorCount()); for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It) { if (AActor* Actor = Cast<AActor>(*It); IsValid(Actor)) { SelectedActors.Add(Actor); if (ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(Actor)) { SelectedLevelInstances.Add(LevelInstance); } } } // Some actions aren't allowed on non root selection Level Instances (Readonly Level Instances)
		const bool bAreAllSelectedLevelInstancesRootSelections = FLevelInstanceMenuUtils::AreAllSelectedLevelInstancesRootSelections(SelectedLevelInstances);

		if (ULevelEditorContextMenuContext* LevelEditorMenuContext = ToolMenu->Context.FindContext<ULevelEditorContextMenuContext>())
		{
			// Use the actor under the cursor if available (e.g. right-click menu).
			// Otherwise use the first selected actor if there's one (e.g. Actor pulldown menu or outliner). AActor* ContextActor = LevelEditorMenuContext->HitProxyActor.Get(); if (!ContextActor && SelectedActors.Num() > 0) { ContextActor = SelectedActors[0]; } if (ContextActor) { // Allow Edit/Commmit on non root selected Level Instance FLevelInstanceMenuUtils::CreateEditMenu(ToolMenu, ContextActor); FLevelInstanceMenuUtils::CreateEditPropertyOverridesMenu(ToolMenu, ContextActor); FLevelInstanceMenuUtils::CreateSaveCancelMenu(ToolMenu, ContextActor); if (bAreAllSelectedLevelInstancesRootSelections) { FLevelInstanceMenuUtils::CreatePackedBlueprintMenu(ToolMenu, ContextActor); } } } if (bAreAllSelectedLevelInstancesRootSelections) { FLevelInstanceMenuUtils::CreateBreakMenu(ToolMenu, SelectedLevelInstances); FLevelInstanceMenuUtils::CreateCreateMenu(ToolMenu, SelectedActors); FLevelInstanceMenuUtils::CreateResetPropertyOverridesMenu(ToolMenu, SelectedActors, SelectedLevelInstances); } };
1203 Если (UToolMenu* ToolMenu = UToolMenus::Get()->ExtendMenu("LevelEditor.ActorContextMenu.LevelSubMenu"))
1205   Вызывает ToolMenu->AddDynamicSection("LevelInstanceEditorModuleDynamicSection", FNewToolMenuDelegate::CreateLambda(AddDynamicSection))
1208 Если (UToolMenu* ToolMenu = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorSceneOutliner.ContextMenu.LevelSubMenu"))
1210   Вызывает ToolMenu->AddDynamicSection("LevelInstanceEditorModuleDynamicSection", FNewToolMenuDelegate::CreateLambda(AddDynamicSection))
1213 Если (UToolMenu* ToolMenu = UToolMenus::Get()->ExtendMenu("LevelEditor.TedsOutliner.ContextMenu.LevelSubMenu"))
1215   Вызывает ToolMenu->AddDynamicSection("LevelInstanceEditorModuleDynamicSection", FNewToolMenuDelegate::CreateLambda(AddDynamicSection))
1218 Если (UToolMenu* WorldAssetMenu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu.World"))
1220   Объявляет — FToolMenuSection& Section = WorldAssetMenu->AddDynamicSection("ActorLevelInstance", FNewToolMenuDelegate::CreateLambda([this](UToolMenu* ToolMenu) { if (GEditor->GetPIEWorldContext()) { return; } if (GetDefault<ULevelInstanceSettings>()->IsLevelInstanceDisabled()) { return; } if (ToolMenu) { if (UContentBrowserAssetContextMenuContext* AssetMenuContext = ToolMenu->Context.FindContext<UContentBrowserAssetContextMenuContext>()) { if (AssetMenuContext->SelectedAssets.Num() != 1) { return; } const FAssetData& WorldAsset = AssetMenuContext->SelectedAssets[0]; if (AssetMenuContext->SelectedAssets[0].IsInstanceOf<UWorld>()) { FLevelInstanceMenuUtils::CreateBlueprintFromMenu(ToolMenu, WorldAsset); FLevelInstanceMenuUtils::UpdatePackedBlueprintsFromMenu(ToolMenu, WorldAsset); FLevelInstanceMenuUtils::AddPartitionedStreamingSupportFromMenu(ToolMenu, WorldAsset); } } } }), FToolMenuInsert(NAME_None, EToolMenuInsertType::Default));
```

<a id="sym-1055100"></a>

## FLevelInstanceEditorModule::ExtendContextMenu::__anon31eebdf32202

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 1124 · function

```
FLevelInstanceEditorModule::ExtendContextMenu::__anon31eebdf32202()
```

Лямбда AST · строки 1124–1126

```
1123 Захват лямбды — []
1125 Вызывает FPackedLevelActorUtils::PackAllLoadedActors()
```

<a id="sym-1055101"></a>

## FLevelInstanceEditorModule::ExtendContextMenu::__anon31eebdf32302

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 1128 · function

```
FLevelInstanceEditorModule::ExtendContextMenu::__anon31eebdf32302()
```

Лямбда AST · строки 1128–1130

```
1127 Захват лямбды — []
1129 Возвращает FPackedLevelActorUtils::CanPack()
```

<a id="sym-1055102"></a>

## FLevelInstanceEditorModule::ExtendContextMenu::__anon31eebdf32402

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 1139 · function

```
FLevelInstanceEditorModule::ExtendContextMenu::__anon31eebdf32402(UToolMenu* ToolMenu)
```

Лямбда AST · строки 1139–1201

```
1138 Захват лямбды — []
1140 Если (GEditor->GetPIEWorldContext())
1142   Завершает вызов без значения
1145 Если (GetDefault<ULevelInstanceSettings>()->IsLevelInstanceDisabled())
1147   Завершает вызов без значения
1151 Объявляет — TArray<AActor*> SelectedActors;
1152 Объявляет — TArray<ILevelInstanceInterface*> SelectedLevelInstances;
1153 Вызывает SelectedActors.Reserve(GEditor->GetSelectedActorCount())
1154 Вызывает SelectedLevelInstances.Reserve(GEditor->GetSelectedActorCount())
1155 Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
1157   Если (AActor* Actor = Cast<AActor>(*It); IsValid(Actor))
1159     Вызывает SelectedActors.Add(Actor)
1161     Если (ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(Actor))
1163       Вызывает SelectedLevelInstances.Add(LevelInstance)
1169 Объявляет — const bool bAreAllSelectedLevelInstancesRootSelections = FLevelInstanceMenuUtils::AreAllSelectedLevelInstancesRootSelections(SelectedLevelInstances);
1171 Если (ULevelEditorContextMenuContext* LevelEditorMenuContext = ToolMenu->Context.FindContext<ULevelEditorContextMenuContext>())
1175   Объявляет — AActor* ContextActor = LevelEditorMenuContext->HitProxyActor.Get();
1176   Если (!ContextActor && SelectedActors.Num() > 0)
1178     Записывает в ContextActor значение SelectedActors[0]
1181   Если (ContextActor)
1184     Вызывает FLevelInstanceMenuUtils::CreateEditMenu(ToolMenu, ContextActor)
1185     Вызывает FLevelInstanceMenuUtils::CreateEditPropertyOverridesMenu(ToolMenu, ContextActor)
1186     Вызывает FLevelInstanceMenuUtils::CreateSaveCancelMenu(ToolMenu, ContextActor)
1188     Если (bAreAllSelectedLevelInstancesRootSelections)
1190       Вызывает FLevelInstanceMenuUtils::CreatePackedBlueprintMenu(ToolMenu, ContextActor)
1195 Если (bAreAllSelectedLevelInstancesRootSelections)
1197   Вызывает FLevelInstanceMenuUtils::CreateBreakMenu(ToolMenu, SelectedLevelInstances)
1198   Вызывает FLevelInstanceMenuUtils::CreateCreateMenu(ToolMenu, SelectedActors)
1199   Вызывает FLevelInstanceMenuUtils::CreateResetPropertyOverridesMenu(ToolMenu, SelectedActors, SelectedLevelInstances)
```

<a id="sym-1055103"></a>

## FLevelInstanceEditorModule::ExtendContextMenu::__anon31eebdf32502

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 1221 · function

```
FLevelInstanceEditorModule::ExtendContextMenu::__anon31eebdf32502(UToolMenu* ToolMenu)
```

Лямбда AST · строки 1221–1250

```
1220 Захват лямбды — [this]
1222 Если (GEditor->GetPIEWorldContext())
1224   Завершает вызов без значения
1227 Если (GetDefault<ULevelInstanceSettings>()->IsLevelInstanceDisabled())
1229   Завершает вызов без значения
1232 Если (ToolMenu)
1234   Если (UContentBrowserAssetContextMenuContext* AssetMenuContext = ToolMenu->Context.FindContext<UContentBrowserAssetContextMenuContext>())
1236     Если (AssetMenuContext->SelectedAssets.Num() != 1)
1238       Завершает вызов без значения
1241     Объявляет — const FAssetData& WorldAsset = AssetMenuContext->SelectedAssets[0];
1242     Если (AssetMenuContext->SelectedAssets[0].IsInstanceOf<UWorld>())
1244       Вызывает FLevelInstanceMenuUtils::CreateBlueprintFromMenu(ToolMenu, WorldAsset)
1245       Вызывает FLevelInstanceMenuUtils::UpdatePackedBlueprintsFromMenu(ToolMenu, WorldAsset)
1246       Вызывает FLevelInstanceMenuUtils::AddPartitionedStreamingSupportFromMenu(ToolMenu, WorldAsset)
```

<a id="sym-1055104"></a>

## FLevelInstanceEditorModule::IsEditInPlaceStreamingEnabled

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 1254 · function

```
bool FLevelInstanceEditorModule::IsEditInPlaceStreamingEnabled() const
```

AST · строки 1254–1257

```
1256 Возвращает GetDefault<ULevelInstanceEditorSettings>()->bIsEditInPlaceStreamingEnabled
```

<a id="sym-1055105"></a>

## FLevelInstanceEditorModule::IsSubSelectionEnabled

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 1259 · function

```
bool FLevelInstanceEditorModule::IsSubSelectionEnabled() const
```

AST · строки 1259–1262

```
1261 Возвращает GetDefault<ULevelInstanceEditorPerProjectUserSettings>()->bIsSubSelectionEnabled
```

<a id="sym-1055106"></a>

## FLevelInstanceEditorModule::AddReferencedObjects

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 1264 · function

```
void FLevelInstanceEditorModule::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление DefaultBehaviorSource.AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 1264–1267

```
1266 Вызывает DefaultBehaviorSource.AddReferencedObjects(Collector)
```

<a id="sym-1055107"></a>

## FLevelInstanceEditorModule::UpdateAllPackedLevelActorsForWorldAsset

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.cpp, строка 1269 · function

```
void FLevelInstanceEditorModule::UpdateAllPackedLevelActorsForWorldAsset(const TSoftObjectPtr<UWorld> & InWorldAsset,bool bInLoadedOnly)
```

AST · строки 1269–1275

```
1271 Если (FPackedLevelActorUtils::CanPack())
1273   Вызывает FPackedLevelActorUtils::UpdateAllPackedBlueprintsForWorldAssetBlueprint(InWorldAsset, bInLoadedOnly)
```

<a id="sym-1055108"></a>

## FLevelInstanceEditorModule::~FLevelInstanceEditorModule

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 26 · prototype

```
FLevelInstanceEditorModule::~FLevelInstanceEditorModule()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1055109"></a>

## FLevelInstanceEditorModule::StartupModule

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 31 · prototype

```
void FLevelInstanceEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055088)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-1055110"></a>

## FLevelInstanceEditorModule::ShutdownModule

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 36 · prototype

```
void FLevelInstanceEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055092)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1055111"></a>

## FLevelInstanceEditorModule::BroadcastTryExitEditorMode

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 38 · prototype

```
void FLevelInstanceEditorModule::BroadcastTryExitEditorMode()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055095)

<a id="sym-1055112"></a>

## FLevelInstanceEditorModule::DECLARE_DERIVED_EVENT

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 40 · prototype

```
FLevelInstanceEditorModule::DECLARE_DERIVED_EVENT(FLevelInstanceEditorModule,ILevelInstanceEditorModule::FExitEditorModeEvent,FExitEditorModeEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1055113"></a>

## FLevelInstanceEditorModule::OnExitEditorMode

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 41 · function

```
FExitEditorModeEvent & FLevelInstanceEditorModule::OnExitEditorMode()
```

Границы Ctags · строки 41–41

```
41 Возвращает ExitEditorModeEvent
```

<a id="sym-1055114"></a>

## FLevelInstanceEditorModule::DECLARE_DERIVED_EVENT

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 43 · prototype

```
FLevelInstanceEditorModule::DECLARE_DERIVED_EVENT(FLevelInstanceEditorModule,ILevelInstanceEditorModule::FTryExitEditorModeEvent,FTryExitEditorModeEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1055115"></a>

## FLevelInstanceEditorModule::OnTryExitEditorMode

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 44 · function

```
FTryExitEditorModeEvent & FLevelInstanceEditorModule::OnTryExitEditorMode()
```

Границы Ctags · строки 44–44

```
44 Возвращает TryExitEditorModeEvent
```

<a id="sym-1055116"></a>

## FLevelInstanceEditorModule::OnLevelInstanceEditModeChanged

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 46 · function

```
FOnLevelInstanceEditModeChanged & FLevelInstanceEditorModule::OnLevelInstanceEditModeChanged()
```

Границы Ctags · строки 46–46

```
46 Возвращает OnLevelInstanceEditModeChangedDelegate
```

<a id="sym-1055117"></a>

## FLevelInstanceEditorModule::BroadcastOnLevelInstanceEditModeChanged

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 47 · function

```
void FLevelInstanceEditorModule::BroadcastOnLevelInstanceEditModeChanged(ILevelInstanceInterface * LevelInstance,ELevelInstanceEditMode NewMode)
```

Передаёт управление OnLevelInstanceEditModeChangedDelegate.Broadcast с аргументами LevelInstance, NewMode. Сам вызов записан как отдельная инструкция.

AST · строки 47–47

```
47 Вызывает OnLevelInstanceEditModeChangedDelegate.Broadcast(LevelInstance, NewMode)
```

<a id="sym-1055118"></a>

## FLevelInstanceEditorModule::IsEditInPlaceStreamingEnabled

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 49 · prototype

```
bool FLevelInstanceEditorModule::IsEditInPlaceStreamingEnabled() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055104)

<a id="sym-1055119"></a>

## FLevelInstanceEditorModule::IsSubSelectionEnabled

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 50 · prototype

```
bool FLevelInstanceEditorModule::IsSubSelectionEnabled() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055105)

<a id="sym-1055120"></a>

## FLevelInstanceEditorModule::AddReferencedObjects

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 52 · prototype

```
void FLevelInstanceEditorModule::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055106)

<a id="sym-1055121"></a>

## FLevelInstanceEditorModule::GetReferencerName

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 53 · function

```
FString FLevelInstanceEditorModule::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "LevelInstanceEditorModule". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает TEXT("LevelInstanceEditorModule")
```

<a id="sym-1055122"></a>

## FLevelInstanceEditorModule::UpdateAllPackedLevelActorsForWorldAsset

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 55 · prototype

```
void FLevelInstanceEditorModule::UpdateAllPackedLevelActorsForWorldAsset(const TSoftObjectPtr<UWorld> & InWorldAsset,bool bInLoadedOnly=false)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055107)

<a id="sym-1055123"></a>

## FLevelInstanceEditorModule::UpdateEditorMode

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 58 · prototype

```
void FLevelInstanceEditorModule::UpdateEditorMode(bool bActivated)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055096)

<a id="sym-1055124"></a>

## FLevelInstanceEditorModule::OnEditorModeIDChanged

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 60 · prototype

```
void FLevelInstanceEditorModule::OnEditorModeIDChanged(const FEditorModeID & InModeID,bool bIsEnteringMode)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055094)

<a id="sym-1055125"></a>

## FLevelInstanceEditorModule::OnLevelActorDeleted

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 61 · prototype

```
void FLevelInstanceEditorModule::OnLevelActorDeleted(AActor * Actor)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055097)

<a id="sym-1055126"></a>

## FLevelInstanceEditorModule::CanMoveActorToLevel

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 62 · prototype

```
void FLevelInstanceEditorModule::CanMoveActorToLevel(const AActor * ActorToMove,const ULevel * DestLevel,bool & bOutCanMove)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055098)

<a id="sym-1055127"></a>

## FLevelInstanceEditorModule::ExtendContextMenu

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 64 · prototype

```
void FLevelInstanceEditorModule::ExtendContextMenu()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055099)

<a id="sym-1055128"></a>

## FLevelInstanceEditorModule::OnLevelEditorCreated

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 66 · prototype

```
void FLevelInstanceEditorModule::OnLevelEditorCreated(TSharedPtr<ILevelEditor> InLevelEditor)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055084)

<a id="sym-1055129"></a>

## FLevelInstanceEditorModule::OnCreateActorBrowserColumns

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 67 · prototype

```
void FLevelInstanceEditorModule::OnCreateActorBrowserColumns(FSceneOutlinerInitializationOptions & InitOptions,UWorld * World)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055085)

<a id="sym-1055130"></a>

## FLevelInstanceEditorModule::RegisterToFirstLevelEditor

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 68 · prototype

```
void FLevelInstanceEditorModule::RegisterToFirstLevelEditor()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055086)

<a id="sym-1055131"></a>

## FLevelInstanceEditorModule::GetBrowseToLevelInstanceAsset

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 69 · prototype

```
FTopLevelAssetPath FLevelInstanceEditorModule::GetBrowseToLevelInstanceAsset(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055087)

<a id="sym-1055132"></a>

## FLevelInstanceEditorModule::CreateLevelInstanceColumn

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 71 · prototype

```
TSharedRef<ISceneOutlinerColumn> FLevelInstanceEditorModule::CreateLevelInstanceColumn(ISceneOutliner & SceneOutliner) const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055093)

<a id="sym-1055133"></a>

## FLevelInstanceEditorModule::FPropertyEditorPolicy::FPropertyEditorPolicy

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 77 · function

```
FLevelInstanceEditorModule::FPropertyEditorPolicy::FPropertyEditorPolicy(ILevelInstanceEditorModule::IPropertyOverridePolicy * InPropertyOverridePolicy)
```

AST · строки 77–83

```
78 Инициализирует — : PropertyOverridePolicy(InPropertyOverridePolicy)
80 Вызывает check(PropertyOverridePolicy)
81 Вызывает PropertyEditorPolicy::RegisterEditConstPolicy(this)
82 Вызывает PropertyEditorPolicy::RegisterArchetypePolicy(this)
```

<a id="sym-1055134"></a>

## FLevelInstanceEditorModule::FPropertyEditorPolicy::~FPropertyEditorPolicy

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 85 · function

```
FLevelInstanceEditorModule::FPropertyEditorPolicy::~FPropertyEditorPolicy()
```

AST · строки 85–89

```
87 Вызывает PropertyEditorPolicy::UnregisterEditConstPolicy(this)
88 Вызывает PropertyEditorPolicy::UnregisterArchetypePolicy(this)
```

<a id="sym-1055135"></a>

## FLevelInstanceEditorModule::FPropertyEditorPolicy::GetArchetypeForObject

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 91 · function

```
UObject * FLevelInstanceEditorModule::FPropertyEditorPolicy::GetArchetypeForObject(const UObject * Object) const
```

Возвращает результат PropertyOverridePolicy->GetArchetypeForObject с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает PropertyOverridePolicy->GetArchetypeForObject(Object)
```

<a id="sym-1055136"></a>

## FLevelInstanceEditorModule::FPropertyEditorPolicy::CanEditProperty

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 96 · function

```
bool FLevelInstanceEditorModule::FPropertyEditorPolicy::CanEditProperty(const FEditPropertyChain & PropertyChain,const UObject * Object) const
```

Возвращает результат PropertyOverridePolicy->CanEditProperty с аргументами PropertyChain, Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает PropertyOverridePolicy->CanEditProperty(PropertyChain, Object)
```

<a id="sym-1055137"></a>

## FLevelInstanceEditorModule::FPropertyEditorPolicy::CanEditProperty

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 101 · function

```
bool FLevelInstanceEditorModule::FPropertyEditorPolicy::CanEditProperty(const FProperty * Property,const UObject * Object) const
```

Возвращает результат PropertyOverridePolicy->CanEditProperty с аргументами Property, Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает PropertyOverridePolicy->CanEditProperty(Property, Object)
```

<a id="sym-1055138"></a>

## FLevelInstanceEditorModule::IsPropertyEditConst

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 111 · function

```
bool FLevelInstanceEditorModule::IsPropertyEditConst(const FEditPropertyChain & PropertyChain,UObject * Object)
```

Возвращает результат PropertyEditorPolicy::IsPropertyEditConst с аргументами PropertyChain, Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает PropertyEditorPolicy::IsPropertyEditConst(PropertyChain, Object)
```

<a id="sym-1055139"></a>

## FLevelInstanceEditorModule::IsPropertyEditConst

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 116 · function

```
bool FLevelInstanceEditorModule::IsPropertyEditConst(const FProperty * Property,UObject * Object)
```

Возвращает результат PropertyEditorPolicy::IsPropertyEditConst с аргументами Property, Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает PropertyEditorPolicy::IsPropertyEditConst(Property, Object)
```

<a id="sym-1055140"></a>

## FLevelInstanceEditorModule::GetArchetype

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 121 · function

```
UObject * FLevelInstanceEditorModule::GetArchetype(const UObject * Object)
```

Возвращает результат PropertyEditorPolicy::GetArchetype с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает PropertyEditorPolicy::GetArchetype(Object)
```

<a id="sym-1055141"></a>

## FLevelInstanceEditorModule::SetPropertyOverridePolicy

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorModule.h, строка 126 · function

```
void FLevelInstanceEditorModule::SetPropertyOverridePolicy(ILevelInstanceEditorModule::IPropertyOverridePolicy * InPropertyOverridePolicy)
```

AST · строки 126–133

```
128 Вызывает PropertyEditorPolicy.Reset()
129 Если (InPropertyOverridePolicy)
131   Записывает в PropertyEditorPolicy значение MakeUnique<FPropertyEditorPolicy>(InPropertyOverridePolicy)
```

<a id="sym-1055142"></a>

## ULevelInstanceEditorSettings::ULevelInstanceEditorSettings

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorSettings.cpp, строка 8 · function

```
ULevelInstanceEditorSettings::ULevelInstanceEditorSettings()
```

AST · строки 8–13

```
10 Записывает в LevelInstanceClassName значение ALevelInstance::StaticClass()->GetPathName()
11 Записывает в bEnableStreaming значение false
12 Записывает в bIsEditInPlaceStreamingEnabled значение false
```

<a id="sym-1055143"></a>

## ULevelInstanceEditorPerProjectUserSettings::ULevelInstanceEditorPerProjectUserSettings

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorSettings.cpp, строка 15 · function

```
ULevelInstanceEditorPerProjectUserSettings::ULevelInstanceEditorPerProjectUserSettings()
```

AST · строки 15–19

```
17 Записывает в bAlwaysShowDialog значение true
18 Записывает в PivotType значение ELevelInstancePivotType::CenterMinZ
```

<a id="sym-1055144"></a>

## ULevelInstanceEditorPerProjectUserSettings::UpdateFrom

Source/Editor/LevelInstanceEditor/Private/LevelInstanceEditorSettings.cpp, строка 21 · function

```
void ULevelInstanceEditorPerProjectUserSettings::UpdateFrom(const FNewLevelInstanceParams & Params)
```

AST · строки 21–31

```
23 Объявляет — ULevelInstanceEditorPerProjectUserSettings* UserSettings = GetMutableDefault<ULevelInstanceEditorPerProjectUserSettings>();
25 Если (Params.PivotType != UserSettings->PivotType || Params.bAlwaysShowDialog != UserSettings->bAlwaysShowDialog)
27   Записывает в UserSettings->bAlwaysShowDialog значение Params.bAlwaysShowDialog
28   Записывает в UserSettings->PivotType значение Params.PivotType
29   Вызывает UserSettings->SaveConfig()
```

<a id="sym-1055145"></a>

## FLevelInstanceFilterPropertyTypeCustomization::CreateModeFilter

Source/Editor/LevelInstanceEditor/Private/LevelInstanceFilterPropertyTypeCustomization.cpp, строка 19 · function

```
TSharedPtr<FWorldPartitionActorFilterMode::FFilter> FLevelInstanceFilterPropertyTypeCustomization::CreateModeFilter(TArray<UObject * > OuterObjects)
```

AST · строки 19–107

```
21 Вызывает LevelInstances.Empty()
22 Объявляет — FString ActorLabel;
25 Объявляет — FString WorldAssetPackage;
26 Объявляет — UWorld* World = nullptr;
27 Объявляет — TOptional<EWorldPartitionActorFilterType> Types;
29 Цикл — for (int32 OuterObjectIndex = 0; OuterObjectIndex < OuterObjects.Num(); ++OuterObjectIndex)
31   Объявляет — UObject* OuterObject = OuterObjects[OuterObjectIndex];
32   Если (AActor* OuterActor = OuterObject->GetTypedOuter<AActor>())
34     Если (ILevelInstanceInterface* LevelInstanceInterface = Cast<ILevelInstanceInterface>(OuterActor))
37       Если (LevelInstanceInterface->IsEditing() != bIsEditFilter)
39         Возвращает nullptr
42       Вызывает LevelInstances.Add(LevelInstanceInterface, OuterObjectIndex)
43       Записывает в ActorLabel значение OuterActor->GetActorLabel()
45       Если (!Types.IsSet())
47         Записывает в Types значение LevelInstanceInterface->GetDetailsFilterTypes()
48         Если (Types == EWorldPartitionActorFilterType::None)
50           Возвращает nullptr
53       Иначе
53         Если (Types != LevelInstanceInterface->GetDetailsFilterTypes())
55           Возвращает nullptr
58       Если (WorldAssetPackage.IsEmpty())
60         Записывает в WorldAssetPackage значение LevelInstanceInterface->GetWorldAssetPackage()
62         Записывает в World значение OuterActor->GetWorld()
65         Если (!World && OuterActor->IsTemplate() && OuterActor->GetClass()->ClassGeneratedBy)
67           Если (FBlueprintEditor* BlueprintEditor = static_cast<FBlueprintEditor*>(GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(OuterActor->GetClass()->ClassGeneratedBy, false)))
69             Если (FPreviewScene* PreviewScene = BlueprintEditor->GetPreviewScene())
71               Записывает в World значение PreviewScene->GetWorld()
72               Выходит из ближайшего цикла или switch — break;
77       Иначе
77         Если (WorldAssetPackage != LevelInstanceInterface->GetWorldAssetPackage())
80           Возвращает nullptr
88 Если (WorldAssetPackage.IsEmpty() || !World)
90   Возвращает nullptr
93 Объявляет — UWorldPartitionSubsystem* WorldPartitionSubsystem = World->GetSubsystem<UWorldPartitionSubsystem>();
96 Объявляет — TSharedPtr<FWorldPartitionActorFilter> Filter = MakeShared<FWorldPartitionActorFilter>(WorldPartitionSubsystem->GetWorldPartitionActorFilter(WorldAssetPackage, Types.GetValue()));
99 Записывает в Filter->DisplayName значение LevelInstances.Num() == 1 ? ActorLabel : TEXT("(Multiple Actors)")
102 Объявляет — TArray<const FWorldPartitionActorFilter*> SelectedFilters;
103 Вызывает Algo::Transform(LevelInstances, SelectedFilters, [](const auto& Pair) { return &Pair.Key->GetFilter(); })
106 Возвращает MakeShared<FWorldPartitionActorFilterMode::FFilter>(Filter, SelectedFilters)
```

<a id="sym-1055146"></a>

## FLevelInstanceFilterPropertyTypeCustomization::CreateModeFilter::__anond022bd8c0102

Source/Editor/LevelInstanceEditor/Private/LevelInstanceFilterPropertyTypeCustomization.cpp, строка 103 · function

```
FLevelInstanceFilterPropertyTypeCustomization::CreateModeFilter::__anond022bd8c0102(const auto& Pair)
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — []
103 Возвращает &Pair.Key->GetFilter()
```

<a id="sym-1055147"></a>

## FLevelInstanceFilterPropertyTypeCustomization::ApplyFilter

Source/Editor/LevelInstanceEditor/Private/LevelInstanceFilterPropertyTypeCustomization.cpp, строка 109 · function

```
void FLevelInstanceFilterPropertyTypeCustomization::ApplyFilter(TSharedRef<IPropertyHandle> PropertyHandle,const FWorldPartitionActorFilterMode & Mode)
```

AST · строки 109–121

```
111 Объявляет — const FScopedTransaction Transaction(LOCTEXT("WorldPartitionActorFilterApply_Transaction", "Apply Level Instance Filter"));
112 Перебор — for (auto& [LevelInstance, ObjectIndex] : LevelInstances)
114   Объявляет — ULevelInstanceComponent* Component = LevelInstance->GetLevelInstanceComponent();
115   Объявляет — FWorldPartitionActorFilter ComponentFilter = Component->GetFilter();
116   Вызывает Mode.Apply(ComponentFilter)
119   Вызывает PropertyHandle->SetPerObjectValue(ObjectIndex, ComponentFilter.ToString(), EPropertyValueSetFlags::DefaultFlags)
```

<a id="sym-1055148"></a>

## FLevelInstancePropertyTypeIdentifier::FLevelInstancePropertyTypeIdentifier

Source/Editor/LevelInstanceEditor/Private/LevelInstanceFilterPropertyTypeCustomization.h, строка 19 · function

```
FLevelInstancePropertyTypeIdentifier::FLevelInstancePropertyTypeIdentifier(bool bInIsEditFilter)
```

AST · строки 19–21

```
20 Инициализирует — : bIsEditFilter(bInIsEditFilter)
21 Пустое тело функции.
```

<a id="sym-1055149"></a>

## FLevelInstancePropertyTypeIdentifier::IsPropertyTypeCustomized

Source/Editor/LevelInstanceEditor/Private/LevelInstanceFilterPropertyTypeCustomization.h, строка 23 · function

```
bool FLevelInstancePropertyTypeIdentifier::IsPropertyTypeCustomized(const IPropertyHandle & PropertyHandle) const
```

AST · строки 23–26

```
25 Возвращает bIsEditFilter ? PropertyHandle.HasMetaData(TEXT("LevelInstanceEditFilter")) : PropertyHandle.HasMetaData(TEXT("LevelInstanceFilter"))
```

<a id="sym-1055150"></a>

## FLevelInstanceFilterPropertyTypeCustomization::MakeInstance

Source/Editor/LevelInstanceEditor/Private/LevelInstanceFilterPropertyTypeCustomization.h, строка 36 · function

```
TSharedRef<IPropertyTypeCustomization> FLevelInstanceFilterPropertyTypeCustomization::MakeInstance(bool bInIsEditFilter)
```

AST · строки 36–39

```
38 Возвращает MakeShareable(new FLevelInstanceFilterPropertyTypeCustomization(bInIsEditFilter))
```

<a id="sym-1055151"></a>

## FLevelInstanceFilterPropertyTypeCustomization::FLevelInstanceFilterPropertyTypeCustomization

Source/Editor/LevelInstanceEditor/Private/LevelInstanceFilterPropertyTypeCustomization.h, строка 41 · function

```
FLevelInstanceFilterPropertyTypeCustomization::FLevelInstanceFilterPropertyTypeCustomization(bool bInIsEditFilter)
```

AST · строки 41–43

```
42 Инициализирует — : bIsEditFilter(bInIsEditFilter)
43 Пустое тело функции.
```

<a id="sym-1055152"></a>

## FLevelInstanceFilterPropertyTypeCustomization::CreateModeFilter

Source/Editor/LevelInstanceEditor/Private/LevelInstanceFilterPropertyTypeCustomization.h, строка 45 · prototype

```
TSharedPtr<FWorldPartitionActorFilterMode::FFilter> FLevelInstanceFilterPropertyTypeCustomization::CreateModeFilter(TArray<UObject * > OuterObjects)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055145)

<a id="sym-1055153"></a>

## FLevelInstanceFilterPropertyTypeCustomization::ApplyFilter

Source/Editor/LevelInstanceEditor/Private/LevelInstanceFilterPropertyTypeCustomization.h, строка 46 · prototype

```
void FLevelInstanceFilterPropertyTypeCustomization::ApplyFilter(TSharedRef<IPropertyHandle> PropertyHandle,const FWorldPartitionActorFilterMode & Mode)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055147)

<a id="sym-1055154"></a>

## FLevelInstancePivotDetails::FLevelInstancePivotDetails

Source/Editor/LevelInstanceEditor/Private/LevelInstancePivotDetails.cpp, строка 21 · function

```
FLevelInstancePivotDetails::FLevelInstancePivotDetails()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-1055155"></a>

## FLevelInstancePivotDetails::MakeInstance

Source/Editor/LevelInstanceEditor/Private/LevelInstancePivotDetails.cpp, строка 25 · function

```
TSharedRef<IDetailCustomization> FLevelInstancePivotDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLevelInstancePivotDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает MakeShareable(new FLevelInstancePivotDetails)
```

<a id="sym-1055156"></a>

## FLevelInstancePivotDetails::CustomizeDetails

Source/Editor/LevelInstanceEditor/Private/LevelInstancePivotDetails.cpp, строка 30 · function

```
void FLevelInstancePivotDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 30–101

```
32 Объявляет — TArray<TWeakObjectPtr<UObject>> EditingObjects;
33 Вызывает DetailBuilder.GetObjectsBeingCustomized(EditingObjects)
35 Если (EditingObjects.Num() > 1)
37   Завершает вызов без значения
40 Объявляет — TWeakObjectPtr<AActor> EditingObject = Cast<AActor>(EditingObjects[0].Get());
42 Объявляет — UWorld* World = EditingObject->GetWorld();
44 Если (!World)
46   Завершает вызов без значения
49 Записывает в PivotActor значение nullptr
50 Записывает в PivotType значение ELevelInstancePivotType::CenterMinZ
52 Объявляет — IDetailCategoryBuilder& ChangePivotCategory = DetailBuilder.EditCategory("Change Pivot", FText::GetEmpty(), ECategoryPriority::Important);
54 Операция — ChangePivotCategory.AddCustomRow(LOCTEXT("PivotTypeRow", "Type"), false) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("PivotTypeText", "Type")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] .ValueContent() [ SNew(SEnumComboBox, StaticEnum<ELevelInstancePivotType>()) .ContentPadding(2.f) .CurrentValue(this, &FLevelInstancePivotDetails::GetSelectedPivotType) .OnEnumSelectionChanged(this, &FLevelInstancePivotDetails::OnSelectedPivotTypeChanged, EditingObject) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ]
70 Операция — ChangePivotCategory.AddCustomRow(LOCTEXT("PivotActorRow", "Actor"), false) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("PivotActorText", "Actor")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] .ValueContent() [ SNew(SLevelInstancePivotPicker) .IsEnabled(this, &FLevelInstancePivotDetails::IsPivotActorSelectionEnabled) .OnPivotActorPicked(this, &FLevelInstancePivotDetails::OnPivotActorPicked, EditingObject) ]
84 Операция — ChangePivotCategory.AddCustomRow(LOCTEXT("ApplyRow", "Apply"), false) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SButton) .IsEnabled(this, &FLevelInstancePivotDetails::IsApplyButtonEnabled, EditingObject) .HAlign(HAlign_Center) .OnClicked(this, &FLevelInstancePivotDetails::OnApplyButtonClicked, EditingObject) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .Text(LOCTEXT("ChangePivotButton", "Apply")) ] ] ]
```

<a id="sym-1055157"></a>

## FLevelInstancePivotDetails::IsApplyButtonEnabled

Source/Editor/LevelInstanceEditor/Private/LevelInstancePivotDetails.cpp, строка 103 · function

```
bool FLevelInstancePivotDetails::IsApplyButtonEnabled(TWeakObjectPtr<AActor> LevelInstancePivot) const
```

AST · строки 103–106

```
105 Возвращает PivotType != ELevelInstancePivotType::Actor || PivotActor.IsValid()
```

<a id="sym-1055158"></a>

## FLevelInstancePivotDetails::OnApplyButtonClicked

Source/Editor/LevelInstanceEditor/Private/LevelInstancePivotDetails.cpp, строка 108 · function

```
FReply FLevelInstancePivotDetails::OnApplyButtonClicked(TWeakObjectPtr<AActor> LevelInstancePivot)
```

AST · строки 108–116

```
110 Если (LevelInstancePivot.IsValid())
112   Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangePivot", "Change Level Instance Pivot"));
113   Вызывает FLevelInstanceEditorPivotHelper::SetPivot(CastChecked<ILevelInstanceEditorPivotInterface>(LevelInstancePivot.Get()), PivotType, PivotActor.Get())
115 Возвращает FReply::Handled()
```

<a id="sym-1055159"></a>

## FLevelInstancePivotDetails::GetSelectedPivotType

Source/Editor/LevelInstanceEditor/Private/LevelInstancePivotDetails.cpp, строка 118 · function

```
int32 FLevelInstancePivotDetails::GetSelectedPivotType() const
```

AST · строки 118–121

```
120 Возвращает (int32)PivotType
```

<a id="sym-1055160"></a>

## FLevelInstancePivotDetails::OnSelectedPivotTypeChanged

Source/Editor/LevelInstanceEditor/Private/LevelInstancePivotDetails.cpp, строка 123 · function

```
void FLevelInstancePivotDetails::OnSelectedPivotTypeChanged(int32 NewValue,ESelectInfo::Type SelectionType,TWeakObjectPtr<AActor> LevelInstancePivot)
```

AST · строки 123–128

```
125 Записывает в PivotType значение (ELevelInstancePivotType)NewValue
127 Вызывает ShowPivotLocation(LevelInstancePivot)
```

<a id="sym-1055161"></a>

## FLevelInstancePivotDetails::IsPivotActorSelectionEnabled

Source/Editor/LevelInstanceEditor/Private/LevelInstancePivotDetails.cpp, строка 130 · function

```
bool FLevelInstancePivotDetails::IsPivotActorSelectionEnabled() const
```

Результат определяет оператор == для левого операнда PivotType и правого операнда ELevelInstancePivotType::Actor.

AST · строки 130–133

```
132 Возвращает PivotType == ELevelInstancePivotType::Actor
```

<a id="sym-1055162"></a>

## FLevelInstancePivotDetails::OnPivotActorPicked

Source/Editor/LevelInstanceEditor/Private/LevelInstancePivotDetails.cpp, строка 135 · function

```
void FLevelInstancePivotDetails::OnPivotActorPicked(AActor * InPivotActor,TWeakObjectPtr<AActor> LevelInstancePivot)
```

AST · строки 135–140

```
137 Записывает в PivotActor значение InPivotActor
139 Вызывает ShowPivotLocation(LevelInstancePivot)
```

<a id="sym-1055163"></a>

## FLevelInstancePivotDetails::ShowPivotLocation

Source/Editor/LevelInstanceEditor/Private/LevelInstancePivotDetails.cpp, строка 142 · function

```
void FLevelInstancePivotDetails::ShowPivotLocation(const TWeakObjectPtr<AActor> & LevelInstancePivot)
```

AST · строки 142–152

```
145 Если (PivotType == ELevelInstancePivotType::Actor && PivotActor == nullptr)
147   Завершает вызов без значения
150 Объявляет — FVector PivotLocation = FLevelInstanceEditorPivotHelper::GetPivot(CastChecked<ILevelInstanceEditorPivotInterface>(LevelInstancePivot.Get()), PivotType, PivotActor.Get());
151 Вызывает FLevelInstanceEditorPivotHelper::ShowPivotLocation(PivotLocation)
```

<a id="sym-1055164"></a>

## FLevelInstancePivotDetails::MakeInstance

Source/Editor/LevelInstanceEditor/Private/LevelInstancePivotDetails.h, строка 17 · prototype

```
TSharedRef<IDetailCustomization> FLevelInstancePivotDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055155)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1055165"></a>

## FLevelInstancePivotDetails::CustomizeDetails

Source/Editor/LevelInstanceEditor/Private/LevelInstancePivotDetails.h, строка 20 · prototype

```
void FLevelInstancePivotDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055156)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1055166"></a>

## FLevelInstancePivotDetails::FLevelInstancePivotDetails

Source/Editor/LevelInstanceEditor/Private/LevelInstancePivotDetails.h, строка 25 · prototype

```
FLevelInstancePivotDetails::FLevelInstancePivotDetails()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055154)

Комментарий исходника

```
Use MakeInstance to create an instance of this class
```

<a id="sym-1055167"></a>

## FLevelInstancePivotDetails::IsApplyButtonEnabled

Source/Editor/LevelInstanceEditor/Private/LevelInstancePivotDetails.h, строка 27 · prototype

```
bool FLevelInstancePivotDetails::IsApplyButtonEnabled(TWeakObjectPtr<AActor> LevelInstancePivot) const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055157)

<a id="sym-1055168"></a>

## FLevelInstancePivotDetails::OnApplyButtonClicked

Source/Editor/LevelInstanceEditor/Private/LevelInstancePivotDetails.h, строка 28 · prototype

```
FReply FLevelInstancePivotDetails::OnApplyButtonClicked(TWeakObjectPtr<AActor> LevelInstancePivot)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055158)

<a id="sym-1055169"></a>

## FLevelInstancePivotDetails::GetSelectedPivotType

Source/Editor/LevelInstanceEditor/Private/LevelInstancePivotDetails.h, строка 30 · prototype

```
int32 FLevelInstancePivotDetails::GetSelectedPivotType() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055159)

<a id="sym-1055170"></a>

## FLevelInstancePivotDetails::OnSelectedPivotTypeChanged

Source/Editor/LevelInstanceEditor/Private/LevelInstancePivotDetails.h, строка 31 · prototype

```
void FLevelInstancePivotDetails::OnSelectedPivotTypeChanged(int32 NewValue,ESelectInfo::Type SelectionType,TWeakObjectPtr<AActor> LevelInstancePivot)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055160)

<a id="sym-1055171"></a>

## FLevelInstancePivotDetails::OnPivotActorPicked

Source/Editor/LevelInstanceEditor/Private/LevelInstancePivotDetails.h, строка 33 · prototype

```
void FLevelInstancePivotDetails::OnPivotActorPicked(AActor * InPivotActor,TWeakObjectPtr<AActor> LevelInstancePivot)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055162)

<a id="sym-1055172"></a>

## FLevelInstancePivotDetails::IsPivotActorSelectionEnabled

Source/Editor/LevelInstanceEditor/Private/LevelInstancePivotDetails.h, строка 34 · prototype

```
bool FLevelInstancePivotDetails::IsPivotActorSelectionEnabled() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055161)

<a id="sym-1055173"></a>

## FLevelInstancePivotDetails::ShowPivotLocation

Source/Editor/LevelInstanceEditor/Private/LevelInstancePivotDetails.h, строка 36 · prototype

```
void FLevelInstancePivotDetails::ShowPivotLocation(const TWeakObjectPtr<AActor> & LevelInstancePivot)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055163)

<a id="sym-1055174"></a>

## LevelInstanceColumnPrivate::GetBrushesAndToolTipForItem

Source/Editor/LevelInstanceEditor/Private/LevelInstanceSceneOutlinerColumn.cpp, строка 25 · function

```
void LevelInstanceColumnPrivate::GetBrushesAndToolTipForItem(const TWeakObjectPtr<AActor> Actor,const FSlateBrush * & OutHasOVerrideBrush,const FSlateBrush * & OutContainsOverrideBrush,const FText * & OutToolTipText)
```

AST · строки 25–58

```
27 Записывает в OutToolTipText значение nullptr
28 Записывает в OutHasOVerrideBrush значение nullptr
29 Записывает в OutContainsOverrideBrush значение nullptr
31 Если (!Actor.IsValid())
33   Завершает вызов без значения
36 Если (const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(Actor); LevelInstance && LevelInstance->GetPropertyOverrideAsset() && !LevelInstance->IsEditing())
38   Объявляет — const bool bIsEditable = !Actor->IsInLevelInstance() || Actor->IsInEditLevelInstance();
40   Записывает в OutContainsOverrideBrush значение bIsEditable ? FAppStyle::GetBrush("LevelInstance.ColumnOverrideContainerInsideEditable") : FAppStyle::GetBrush("LevelInstance.ColumnOverrideContainerInside")
42   Если (Actor->HasLevelInstancePropertyOverrides())
44     Записывает в OutHasOVerrideBrush значение Actor->HasEditableLevelLevelInstancePropertyOverrides() ? FAppStyle::GetBrush("LevelInstance.ColumnOverrideContainerHereEditable") : FAppStyle::GetBrush("LevelInstance.ColumnOverrideContainerHere")
45     Записывает в OutToolTipText значение &ToolTipIsOverridenAndContainsOverrides
47   Иначе
49     Записывает в OutHasOVerrideBrush значение bIsEditable ? FAppStyle::GetBrush("LevelInstance.ColumnOverrideContainerEditable") : FAppStyle::GetBrush("LevelInstance.ColumnOverrideContainer")
50     Записывает в OutToolTipText значение &ToolTipContainsOverrides
53 Иначе
53   Если (Actor->HasLevelInstancePropertyOverrides())
55     Записывает в OutHasOVerrideBrush значение Actor->HasEditableLevelLevelInstancePropertyOverrides() ? FAppStyle::GetBrush("LevelInstance.ColumnOverrideHereEditable") : FAppStyle::GetBrush("LevelInstance.ColumnOverrideHere")
56     Записывает в OutToolTipText значение &ToolTipIsOverriden
```

<a id="sym-1055175"></a>

## FLevelInstanceSceneOutlinerColumn::GetID

Source/Editor/LevelInstanceEditor/Private/LevelInstanceSceneOutlinerColumn.cpp, строка 61 · function

```
FName FLevelInstanceSceneOutlinerColumn::GetID()
```

AST · строки 61–64

```
63 Возвращает LevelInstanceColumnPrivate::Name
```

<a id="sym-1055176"></a>

## FLevelInstanceSceneOutlinerColumn::ConstructHeaderRowColumn

Source/Editor/LevelInstanceEditor/Private/LevelInstanceSceneOutlinerColumn.cpp, строка 66 · function

```
SHeaderRow::FColumn::FArguments FLevelInstanceSceneOutlinerColumn::ConstructHeaderRowColumn()
```

AST · строки 66–80

```
68 Возвращает SHeaderRow::Column(GetColumnID()) .FixedWidth(24.f) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .DefaultTooltip(FText::FromName(GetColumnID())) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FSlateIconFinder::FindIconBrushForClass(ALevelInstance::StaticClass())) ]
```

<a id="sym-1055177"></a>

## FLevelInstanceSceneOutlinerColumn::ConstructRowWidget

Source/Editor/LevelInstanceEditor/Private/LevelInstanceSceneOutlinerColumn.cpp, строка 82 · function

```
const TSharedRef<SWidget> FLevelInstanceSceneOutlinerColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 82–131

```
84 Объявляет — const TWeakObjectPtr<AActor> Actor = SceneOutliner::FSceneOutlinerHelpers::GetActorFromOutlinerTreeItem(*TreeItem, WeakOutliner.Pin());
86 Если (!Actor.IsValid())
88   Возвращает SNullWidget::NullWidget
92 Возвращает SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image_Lambda([Actor]() { const FSlateBrush* OutHasOVerrideBrush; const FSlateBrush* OutContainsOverrideBrush; const FText* OutToolTipText; LevelInstanceColumnPrivate::GetBrushesAndToolTipForItem(Actor, OutHasOVerrideBrush, OutContainsOverrideBrush, OutToolTipText); return OutContainsOverrideBrush; }) ] +SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image_Lambda([Actor]() { const FSlateBrush* OutHasOVerrideBrush; const FSlateBrush* OutContainsOverrideBrush; const FText* OutToolTipText; LevelInstanceColumnPrivate::GetBrushesAndToolTipForItem(Actor, OutHasOVerrideBrush, OutContainsOverrideBrush, OutToolTipText); return OutHasOVerrideBrush; }) .ToolTipText_Lambda([Actor]() { const FSlateBrush* OutHasOVerrideBrush; const FSlateBrush* OutContainsOverrideBrush; const FText* OutToolTipText; LevelInstanceColumnPrivate::GetBrushesAndToolTipForItem(Actor, OutHasOVerrideBrush, OutContainsOverrideBrush, OutToolTipText); return OutToolTipText ? *OutToolTipText : FText(); }) ]
```

<a id="sym-1055178"></a>

## FLevelInstanceSceneOutlinerColumn::ConstructRowWidget::__anonefc186740102

Source/Editor/LevelInstanceEditor/Private/LevelInstanceSceneOutlinerColumn.cpp, строка 100 · function

```
FLevelInstanceSceneOutlinerColumn::ConstructRowWidget::__anonefc186740102()
```

Лямбда AST · строки 100–106

```
99 Захват лямбды — [Actor]
101 Объявляет — const FSlateBrush* OutHasOVerrideBrush;
102 Объявляет — const FSlateBrush* OutContainsOverrideBrush;
103 Объявляет — const FText* OutToolTipText;
104 Вызывает LevelInstanceColumnPrivate::GetBrushesAndToolTipForItem(Actor, OutHasOVerrideBrush, OutContainsOverrideBrush, OutToolTipText)
105 Возвращает OutContainsOverrideBrush
```

<a id="sym-1055179"></a>

## FLevelInstanceSceneOutlinerColumn::ConstructRowWidget::__anonefc186740202

Source/Editor/LevelInstanceEditor/Private/LevelInstanceSceneOutlinerColumn.cpp, строка 115 · function

```
FLevelInstanceSceneOutlinerColumn::ConstructRowWidget::__anonefc186740202()
```

Лямбда AST · строки 115–121

```
114 Захват лямбды — [Actor]
116 Объявляет — const FSlateBrush* OutHasOVerrideBrush;
117 Объявляет — const FSlateBrush* OutContainsOverrideBrush;
118 Объявляет — const FText* OutToolTipText;
119 Вызывает LevelInstanceColumnPrivate::GetBrushesAndToolTipForItem(Actor, OutHasOVerrideBrush, OutContainsOverrideBrush, OutToolTipText)
120 Возвращает OutHasOVerrideBrush
```

<a id="sym-1055180"></a>

## FLevelInstanceSceneOutlinerColumn::ConstructRowWidget::__anonefc186740302

Source/Editor/LevelInstanceEditor/Private/LevelInstanceSceneOutlinerColumn.cpp, строка 123 · function

```
FLevelInstanceSceneOutlinerColumn::ConstructRowWidget::__anonefc186740302()
```

Лямбда AST · строки 123–129

```
122 Захват лямбды — [Actor]
124 Объявляет — const FSlateBrush* OutHasOVerrideBrush;
125 Объявляет — const FSlateBrush* OutContainsOverrideBrush;
126 Объявляет — const FText* OutToolTipText;
127 Вызывает LevelInstanceColumnPrivate::GetBrushesAndToolTipForItem(Actor, OutHasOVerrideBrush, OutContainsOverrideBrush, OutToolTipText)
128 Возвращает OutToolTipText ? *OutToolTipText : FText()
```

<a id="sym-1055181"></a>

## FLevelInstanceSceneOutlinerColumn::FLevelInstanceSceneOutlinerColumn

Source/Editor/LevelInstanceEditor/Private/LevelInstanceSceneOutlinerColumn.h, строка 15 · function

```
FLevelInstanceSceneOutlinerColumn::FLevelInstanceSceneOutlinerColumn(ISceneOutliner & SceneOutliner)
```

AST · строки 15–16

```
16 Инициализирует — : WeakOutliner(StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared()))
16 Пустое тело функции.
```

<a id="sym-1055182"></a>

## FLevelInstanceSceneOutlinerColumn::~FLevelInstanceSceneOutlinerColumn

Source/Editor/LevelInstanceEditor/Private/LevelInstanceSceneOutlinerColumn.h, строка 17 · prototype

```
FLevelInstanceSceneOutlinerColumn::~FLevelInstanceSceneOutlinerColumn()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1055183"></a>

## FLevelInstanceSceneOutlinerColumn::GetID

Source/Editor/LevelInstanceEditor/Private/LevelInstanceSceneOutlinerColumn.h, строка 18 · prototype

```
FName FLevelInstanceSceneOutlinerColumn::GetID()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055175)

<a id="sym-1055184"></a>

## FLevelInstanceSceneOutlinerColumn::GetColumnID

Source/Editor/LevelInstanceEditor/Private/LevelInstanceSceneOutlinerColumn.h, строка 21 · function

```
FName FLevelInstanceSceneOutlinerColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает GetID()
```

<a id="sym-1055185"></a>

## FLevelInstanceSceneOutlinerColumn::ConstructHeaderRowColumn

Source/Editor/LevelInstanceEditor/Private/LevelInstanceSceneOutlinerColumn.h, строка 22 · prototype

```
SHeaderRow::FColumn::FArguments FLevelInstanceSceneOutlinerColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055176)

<a id="sym-1055186"></a>

## FLevelInstanceSceneOutlinerColumn::ConstructRowWidget

Source/Editor/LevelInstanceEditor/Private/LevelInstanceSceneOutlinerColumn.h, строка 23 · prototype

```
const TSharedRef<SWidget> FLevelInstanceSceneOutlinerColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055177)

<a id="sym-1055187"></a>

## FLevelInstanceSceneOutlinerColumn::SupportsSorting

Source/Editor/LevelInstanceEditor/Private/LevelInstanceSceneOutlinerColumn.h, строка 24 · function

```
bool FLevelInstanceSceneOutlinerColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-1055188"></a>

## FPackedLevelActorUtils::GetPackedBlueprintsForWorldAsset

Source/Editor/LevelInstanceEditor/Private/PackedLevelActorUtils.cpp, строка 19 · function

```
void FPackedLevelActorUtils::GetPackedBlueprintsForWorldAsset(const TSoftObjectPtr<UWorld> & InWorldAsset,TSet<TSoftObjectPtr<UBlueprint>> & OutPackedBlueprintAssets,bool bInLoadedOnly)
```

AST · строки 19–82

```
21 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(FName("AssetRegistry"));
22 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
24 Если (InWorldAsset.IsNull())
26   Завершает вызов без значения
29 Объявляет — TArray<FSoftObjectPath> AssetsToProcess;
30 Вызывает AssetsToProcess.Add(InWorldAsset.ToSoftObjectPath())
31 Объявляет — TSet<FSoftObjectPath> ProcessedAssets;
33 Цикл с условием — while (!AssetsToProcess.IsEmpty())
35   Объявляет — FSoftObjectPath ProcessingAsset = AssetsToProcess.Pop();
36   Вызывает ProcessedAssets.Add(ProcessingAsset)
38   Объявляет — TArray<FName> ReferencerPackages;
39   Вызывает AssetRegistry.GetReferencers(*ProcessingAsset.GetLongPackageName(), ReferencerPackages)
41   Перебор — for (FName ReferencerPackage : ReferencerPackages)
43     Объявляет — TArray<FAssetData> Assets;
44     Вызывает AssetRegistry.GetAssetsByPackageName(ReferencerPackage, Assets)
46     Перебор — for (const FAssetData& Asset : Assets)
48       Если (UClass* AssetClass = Asset.GetClass(bInLoadedOnly ? EResolveClass::No : EResolveClass::Yes))
50         Если (TSubclassOf<UBlueprint> BlueprintClass = AssetClass)
52           Если (UBlueprint* Blueprint = Cast<UBlueprint>(Asset.GetAsset()); Blueprint && Blueprint->GeneratedClass && Blueprint->GeneratedClass->IsChildOf<APackedLevelActor>())
54             Объявляет — FSoftObjectPath BlueprintAsset(Blueprint);
55             Если (!ProcessedAssets.Contains(BlueprintAsset) && ProcessedAssets.Contains(Blueprint->GeneratedClass->GetDefaultObject<APackedLevelActor>()->GetWorldAsset().ToSoftObjectPath()))
57               Вызывает OutPackedBlueprintAssets.Add(Blueprint)
58               Вызывает AssetsToProcess.Add(BlueprintAsset)
62         Иначе
62           Если (TSubclassOf<AActor> ActorClass = AssetClass; ActorClass && ActorClass->ImplementsInterface(ULevelInstanceInterface::StaticClass()))
64             Объявляет — FSoftObjectPath ReferencingAsset(Asset.GetSoftObjectPath().GetWithoutSubPath());
65             Если (!ProcessedAssets.Contains(ReferencingAsset))
67               Вызывает AssetsToProcess.Add(ReferencingAsset)
70           Иначе
70             Если (TSubclassOf<UWorld> WorldClass = AssetClass)
72               Объявляет — FSoftObjectPath ReferencingAsset(Asset.GetSoftObjectPath());
73               Если (!ProcessedAssets.Contains(ReferencingAsset))
75                 Вызывает AssetsToProcess.Add(ReferencingAsset)
```

<a id="sym-1055189"></a>

## FPackedLevelActorUtils::CanPack

Source/Editor/LevelInstanceEditor/Private/PackedLevelActorUtils.cpp, строка 84 · function

```
bool FPackedLevelActorUtils::CanPack()
```

AST · строки 84–102

```
86 Если (!GEditor)
88   Возвращает false
91 Если (GEditor->GetPIEWorldContext())
93   Возвращает false
96 Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = GEditor->GetEditorWorldContext().World()->GetSubsystem<ULevelInstanceSubsystem>())
98   Возвращает !LevelInstanceSubsystem->GetEditingLevelInstance()
101 Возвращает false
```

<a id="sym-1055190"></a>

## FPackedLevelActorUtils::PackAllLoadedActors

Source/Editor/LevelInstanceEditor/Private/PackedLevelActorUtils.cpp, строка 104 · function

```
void FPackedLevelActorUtils::PackAllLoadedActors()
```

AST · строки 104–164

```
106 Если (!CanPack())
108   Завершает вызов без значения
111 Объявляет — TSet<APackedLevelActor*> PackedLevelActorsToUpdate;
112 Объявляет — TSet<UBlueprint*> BlueprintsToUpdate;
114 Если (UWorld* EditorWorld = GEditor->GetEditorWorldContext().World())
116   Цикл — for (TActorIterator<APackedLevelActor> PackedLevelActorIt(EditorWorld); PackedLevelActorIt; ++PackedLevelActorIt)
118     Объявляет — APackedLevelActor* PackedLevelActor = *PackedLevelActorIt;
119     Объявляет — UBlueprint* Blueprint = PackedLevelActor->GetRootBlueprint();
120     Если (Blueprint)
122       Вызывает BlueprintsToUpdate.Add(Blueprint)
124     Иначе
126       Вызывает PackedLevelActorsToUpdate.Add(PackedLevelActor)
132 Объявляет — int32 Count = BlueprintsToUpdate.Num() + PackedLevelActorsToUpdate.Num();
133 Если (!Count)
135   Завершает вызов без значения
138 Вызывает GEditor->SelectNone(true, true)
140 Объявляет — FScopedSlowTask SlowTask(Count, (LOCTEXT("TaskPackLevels", "Packing Levels")));
141 Вызывает SlowTask.MakeDialog()
143 Объявляет — auto UpdateProgress = [&SlowTask]() { if (SlowTask.CompletedWork < SlowTask.TotalAmountOfWork) { SlowTask.EnterProgressFrame(1, FText::Format(LOCTEXT("TaskPackLevelProgress", "Packing Level {0} of {1}"), FText::AsNumber(SlowTask.CompletedWork), FText::AsNumber(SlowTask.TotalAmountOfWork))); } };
151 Объявляет — TSharedPtr<FPackedLevelActorBuilder> Builder = FPackedLevelActorBuilder::CreateDefaultBuilder();
152 Объявляет — const bool bCheckoutAndSave = false;
153 Перебор — for (UBlueprint* Blueprint : BlueprintsToUpdate)
155   Вызывает Builder->UpdateBlueprint(Blueprint, bCheckoutAndSave)
156   Вызывает UpdateProgress()
159 Перебор — for (APackedLevelActor* PackedLevelActor : PackedLevelActorsToUpdate)
161   Вызывает PackedLevelActor->UpdateLevelInstanceFromWorldAsset()
162   Вызывает UpdateProgress()
```

<a id="sym-1055191"></a>

## FPackedLevelActorUtils::PackAllLoadedActors::__anon13c869a30102

Source/Editor/LevelInstanceEditor/Private/PackedLevelActorUtils.cpp, строка 144 · function

```
FPackedLevelActorUtils::PackAllLoadedActors::__anon13c869a30102()
```

Лямбда AST · строки 144–149

```
143 Захват лямбды — [&SlowTask]
145 Если (SlowTask.CompletedWork < SlowTask.TotalAmountOfWork)
147   Вызывает SlowTask.EnterProgressFrame(1, FText::Format(LOCTEXT("TaskPackLevelProgress", "Packing Level {0} of {1}"), FText::AsNumber(SlowTask.CompletedWork), FText::AsNumber(SlowTask.TotalAmountOfWork)))
```

<a id="sym-1055192"></a>

## FPackedLevelActorUtils::CreateOrUpdateBlueprint

Source/Editor/LevelInstanceEditor/Private/PackedLevelActorUtils.cpp, строка 166 · function

```
bool FPackedLevelActorUtils::CreateOrUpdateBlueprint(ILevelInstanceInterface * InLevelInstance,TSoftObjectPtr<UBlueprint> InBlueprintAsset,bool bCheckoutAndSave,bool bPromptForSave)
```

AST · строки 166–169

```
168 Возвращает FPackedLevelActorBuilder::CreateDefaultBuilder()->CreateOrUpdateBlueprint(InLevelInstance, InBlueprintAsset, bCheckoutAndSave, bPromptForSave)
```

<a id="sym-1055193"></a>

## FPackedLevelActorUtils::CreateOrUpdateBlueprint

Source/Editor/LevelInstanceEditor/Private/PackedLevelActorUtils.cpp, строка 171 · function

```
bool FPackedLevelActorUtils::CreateOrUpdateBlueprint(TSoftObjectPtr<UWorld> InWorldAsset,TSoftObjectPtr<UBlueprint> InBlueprintAsset,bool bCheckoutAndSave,bool bPromptForSave)
```

AST · строки 171–174

```
173 Возвращает FPackedLevelActorBuilder::CreateDefaultBuilder()->CreateOrUpdateBlueprint(InWorldAsset, InBlueprintAsset, bCheckoutAndSave, bPromptForSave)
```

<a id="sym-1055194"></a>

## FPackedLevelActorUtils::UpdateBlueprint

Source/Editor/LevelInstanceEditor/Private/PackedLevelActorUtils.cpp, строка 176 · function

```
void FPackedLevelActorUtils::UpdateBlueprint(UBlueprint * InBlueprint,bool bCheckoutAndSave)
```

AST · строки 176–179

```
178 Вызывает FPackedLevelActorBuilder::CreateDefaultBuilder()->UpdateBlueprint(InBlueprint, bCheckoutAndSave)
```

<a id="sym-1055195"></a>

## FPackedLevelActorUtils::UpdateAllPackedBlueprintsForWorldAssetBlueprint

Source/Editor/LevelInstanceEditor/Private/PackedLevelActorUtils.cpp, строка 181 · function

```
void FPackedLevelActorUtils::UpdateAllPackedBlueprintsForWorldAssetBlueprint(const TSoftObjectPtr<UWorld> & InWorldAsset,bool bInLoadedOnly)
```

AST · строки 181–194

```
183 Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("UpdatePackedBlueprintsProgress", "Updating Packed Blueprints..."));
184 Объявляет — TSet<TSoftObjectPtr<UBlueprint>> BlueprintAssets;
185 Вызывает FPackedLevelActorUtils::GetPackedBlueprintsForWorldAsset(InWorldAsset, BlueprintAssets, bInLoadedOnly)
186 Объявляет — TSharedPtr<FPackedLevelActorBuilder> Builder = FPackedLevelActorBuilder::CreateDefaultBuilder();
187 Перебор — for (TSoftObjectPtr<UBlueprint> BlueprintAsset : BlueprintAssets)
189   Если (UBlueprint* Blueprint = BlueprintAsset.Get())
191     Вызывает Builder->UpdateBlueprint(Blueprint, false)
```

<a id="sym-1055196"></a>

## SLevelInstancePivotPicker::Construct

Source/Editor/LevelInstanceEditor/Private/SLevelInstancePivotPicker.cpp, строка 14 · function

```
void SLevelInstancePivotPicker::Construct(const FArguments & InArgs)
```

AST · строки 14–73

```
16 Записывает в OnPivotActorPickedEvent значение InArgs._OnPivotActorPicked
18 Объявляет — FOnSceneOutlinerItemPicked OnItemPicked = FOnSceneOutlinerItemPicked::CreateLambda([this](TSharedRef<ISceneOutlinerTreeItem> Item) { if (FActorTreeItem* ActorItem = Item->CastTo<FActorTreeItem>()) { if (ActorItem->IsValid()) { OnPivotActorPicked(ActorItem->Actor.Get()); } } });
29 Объявляет — FCreateSceneOutlinerMode ModeFactory = FCreateSceneOutlinerMode::CreateLambda([OnItemPicked](SSceneOutliner* Outliner) { FActorModeParams Params; Params.SceneOutliner = Outliner; Params.bHideComponents = true; Params.bHideLevelInstanceHierarchy = false; Params.bHideUnloadedActors = true; Params.bHideEmptyFolders = true; Params.bCanInteractWithSelectableActorsOnly = false; return new FActorPickingMode(Params, OnItemPicked); });
41 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
43 Записывает в InitOptions.bShowHeaderRow значение false
44 Записывает в InitOptions.bFocusSearchBoxWhenOpened значение true
45 Записывает в InitOptions.bShowTransient значение true
46 Записывает в InitOptions.ModeFactory значение ModeFactory
50 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
52 Операция — this->ChildSlot [ SAssignNew(PivotActorPicker, SComboButton) .ContentPadding(2.f) .HasDownArrow(false) .ButtonContent() [ SNew(STextBlock) .Text(this, &SLevelInstancePivotPicker::GetSelectedPivotActorText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] .MenuContent() [ SNew(SBox) .MaxDesiredHeight(400.0f) .WidthOverride(300.0f) [ SceneOutlinerModule.CreateActorPicker(InitOptions, FOnActorPicked()) ] ] ]
```

<a id="sym-1055197"></a>

## SLevelInstancePivotPicker::Construct::__anon3c2cc7090102

Source/Editor/LevelInstanceEditor/Private/SLevelInstancePivotPicker.cpp, строка 19 · function

```
SLevelInstancePivotPicker::Construct::__anon3c2cc7090102(TSharedRef<ISceneOutlinerTreeItem> Item)
```

Лямбда AST · строки 19–27

```
18 Захват лямбды — [this]
20 Если (FActorTreeItem* ActorItem = Item->CastTo<FActorTreeItem>())
22   Если (ActorItem->IsValid())
24     Вызывает OnPivotActorPicked(ActorItem->Actor.Get())
```

<a id="sym-1055198"></a>

## SLevelInstancePivotPicker::Construct::__anon3c2cc7090202

Source/Editor/LevelInstanceEditor/Private/SLevelInstancePivotPicker.cpp, строка 30 · function

```
SLevelInstancePivotPicker::Construct::__anon3c2cc7090202(SSceneOutliner* Outliner)
```

Лямбда AST · строки 30–39

```
29 Захват лямбды — [OnItemPicked]
31 Объявляет — FActorModeParams Params;
32 Записывает в Params.SceneOutliner значение Outliner
33 Записывает в Params.bHideComponents значение true
34 Записывает в Params.bHideLevelInstanceHierarchy значение false
35 Записывает в Params.bHideUnloadedActors значение true
36 Записывает в Params.bHideEmptyFolders значение true
37 Записывает в Params.bCanInteractWithSelectableActorsOnly значение false
38 Возвращает new FActorPickingMode(Params, OnItemPicked)
```

<a id="sym-1055199"></a>

## SLevelInstancePivotPicker::GetSelectedPivotActorText

Source/Editor/LevelInstanceEditor/Private/SLevelInstancePivotPicker.cpp, строка 75 · function

```
FText SLevelInstancePivotPicker::GetSelectedPivotActorText() const
```

AST · строки 75–78

```
77 Возвращает PivotActor.IsValid() ? FText::FromString(PivotActor->GetActorLabel()) : LOCTEXT("none", "None")
```

<a id="sym-1055200"></a>

## SLevelInstancePivotPicker::OnPivotActorPicked

Source/Editor/LevelInstanceEditor/Private/SLevelInstancePivotPicker.cpp, строка 80 · function

```
void SLevelInstancePivotPicker::OnPivotActorPicked(AActor * PickedActor)
```

AST · строки 80–86

```
82 Записывает в PivotActor значение PickedActor
83 Вызывает PivotActorPicker->SetIsOpen(false)
85 Вызывает OnPivotActorPickedEvent.ExecuteIfBound(PickedActor)
```

<a id="sym-1055201"></a>

## SLevelInstancePivotPicker::SLATE_BEGIN_ARGS

Source/Editor/LevelInstanceEditor/Private/SLevelInstancePivotPicker.h, строка 16 · function

```
SLevelInstancePivotPicker::SLATE_BEGIN_ARGS(SLevelInstancePivotPicker)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1055202"></a>

## SLevelInstancePivotPicker::Construct

Source/Editor/LevelInstanceEditor/Private/SLevelInstancePivotPicker.h, строка 21 · prototype

```
void SLevelInstancePivotPicker::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055196)

<a id="sym-1055203"></a>

## SLevelInstancePivotPicker::GetSelectedPivotActorText

Source/Editor/LevelInstanceEditor/Private/SLevelInstancePivotPicker.h, строка 24 · prototype

```
FText SLevelInstancePivotPicker::GetSelectedPivotActorText() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055199)

<a id="sym-1055204"></a>

## SLevelInstancePivotPicker::OnPivotActorPicked

Source/Editor/LevelInstanceEditor/Private/SLevelInstancePivotPicker.h, строка 25 · prototype

```
void SLevelInstancePivotPicker::OnPivotActorPicked(AActor * PickedActor)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055200)

<a id="sym-1055205"></a>

## SNewLevelInstanceDialog::Construct

Source/Editor/LevelInstanceEditor/Private/SNewLevelInstanceDialog.cpp, строка 56 · function

```
void SNewLevelInstanceDialog::Construct(const FArguments & InArgs)
```

AST · строки 56–165

```
58 Записывает в ParentWindowPtr значение InArgs._ParentWindow.Get()
59 Записывает в bClickedOk значение false
61 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
63 Объявляет — TSharedPtr<IStructureDetailsView> StructureDetailsView;
65 Объявляет — FDetailsViewArgs DetailsViewArgs;
67 Записывает в DetailsViewArgs.bAllowSearch значение false
68 Записывает в DetailsViewArgs.bHideSelectionTip значение true
69 Записывает в DetailsViewArgs.bLockable значение false
70 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
71 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
72 Записывает в DetailsViewArgs.NotifyHook значение nullptr
73 Записывает в DetailsViewArgs.bShowOptions значение true
74 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
75 Записывает в DetailsViewArgs.bShowScrollBar значение false
78 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
80 Записывает в StructureViewArgs.bShowObjects значение true
81 Записывает в StructureViewArgs.bShowAssets значение true
82 Записывает в StructureViewArgs.bShowClasses значение true
83 Записывает в StructureViewArgs.bShowInterfaces значение true
86 Записывает в StructureDetailsView значение PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructureViewArgs, nullptr)
87 Вызывает StructureDetailsView->GetDetailsView()->SetGenericLayoutDetailsDelegate(FOnGetDetailCustomizationInstance::CreateStatic(&FNewLevelInstanceParamsDetails::MakeInstance, InArgs._PivotActors.Get()))
89 Объявляет — FStructOnScope* Struct = new FStructOnScope(FNewLevelInstanceParams::StaticStruct(), (uint8*)&CreationParams);
90 Вызывает StructureDetailsView->SetStructureData(MakeShareable(Struct))
92 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ StructureDetailsView->GetWidget()->AsShared() ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SButton) .HAlign(HAlign_Center) .IsEnabled(this, &SNewLevelInstanceDialog::IsOkEnabled) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SNewLevelInstanceDialog::OnOkClicked) .Text(LOCTEXT("OkButton", "Ok")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SNewLevelInstanceDialog::OnCancelClicked) .Text(LOCTEXT("CancelButton", "Cancel")) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SCheckBox) .IsChecked_Lambda([this]() -> ECheckBoxState { return CreationParams.bAlwaysShowDialog ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { CreationParams.bAlwaysShowDialog = State == ECheckBoxState::Checked; }) [ SNew(STextBlock) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) .Text(LOCTEXT("AlwaysShowDialog", "Always show dialog")) .ToolTipText(LOCTEXT("AlwaysShowDialogToolTip", "Show this dialog everytime a level instance is created. Can be changed in editor preferences (Content Editors > Level Instance).")) ] ] ] ] ]
```

<a id="sym-1055206"></a>

## SNewLevelInstanceDialog::Construct::__anone2760d130102

Source/Editor/LevelInstanceEditor/Private/SNewLevelInstanceDialog.cpp, строка 148 · function

```
ECheckBoxState SNewLevelInstanceDialog::Construct::__anone2760d130102()
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [this]
149 Возвращает CreationParams.bAlwaysShowDialog ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1055207"></a>

## SNewLevelInstanceDialog::Construct::__anone2760d130202

Source/Editor/LevelInstanceEditor/Private/SNewLevelInstanceDialog.cpp, строка 152 · function

```
SNewLevelInstanceDialog::Construct::__anone2760d130202(ECheckBoxState State)
```

Лямбда AST · строки 152–154

```
151 Захват лямбды — [this]
153 Записывает в CreationParams.bAlwaysShowDialog значение State == ECheckBoxState::Checked
```

<a id="sym-1055208"></a>

## SNewLevelInstanceDialog::IsOkEnabled

Source/Editor/LevelInstanceEditor/Private/SNewLevelInstanceDialog.cpp, строка 167 · function

```
bool SNewLevelInstanceDialog::IsOkEnabled() const
```

AST · строки 167–175

```
169 Если (CreationParams.PivotType == ELevelInstancePivotType::Actor && !CreationParams.PivotActor)
171   Возвращает false
174 Возвращает true
```

<a id="sym-1055209"></a>

## SNewLevelInstanceDialog::OnOkClicked

Source/Editor/LevelInstanceEditor/Private/SNewLevelInstanceDialog.cpp, строка 177 · function

```
FReply SNewLevelInstanceDialog::OnOkClicked()
```

AST · строки 177–182

```
179 Записывает в bClickedOk значение true
180 Вызывает ParentWindowPtr.Pin()->RequestDestroyWindow()
181 Возвращает FReply::Handled()
```

<a id="sym-1055210"></a>

## SNewLevelInstanceDialog::OnCancelClicked

Source/Editor/LevelInstanceEditor/Private/SNewLevelInstanceDialog.cpp, строка 184 · function

```
FReply SNewLevelInstanceDialog::OnCancelClicked()
```

AST · строки 184–189

```
186 Записывает в bClickedOk значение false
187 Вызывает ParentWindowPtr.Pin()->RequestDestroyWindow()
188 Возвращает FReply::Handled()
```

<a id="sym-1055211"></a>

## FNewLevelInstanceParamsDetails::OnSelectedPivotActorChanged

Source/Editor/LevelInstanceEditor/Private/SNewLevelInstanceDialog.cpp, строка 191 · function

```
void FNewLevelInstanceParamsDetails::OnSelectedPivotActorChanged(AActor * NewValue)
```

Выполняет присваивание CreationParams->PivotActor из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 191–194

```
193 Записывает в CreationParams->PivotActor значение NewValue
```

<a id="sym-1055212"></a>

## FNewLevelInstanceParamsDetails::IsPivotActorSelectionEnabled

Source/Editor/LevelInstanceEditor/Private/SNewLevelInstanceDialog.cpp, строка 196 · function

```
bool FNewLevelInstanceParamsDetails::IsPivotActorSelectionEnabled() const
```

Результат определяет оператор == для левого операнда CreationParams->PivotType и правого операнда ELevelInstancePivotType::Actor.

AST · строки 196–199

```
198 Возвращает CreationParams->PivotType == ELevelInstancePivotType::Actor
```

<a id="sym-1055213"></a>

## FNewLevelInstanceParamsDetails::CustomizeDetails

Source/Editor/LevelInstanceEditor/Private/SNewLevelInstanceDialog.cpp, строка 201 · function

```
void FNewLevelInstanceParamsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 201–252

```
204 Объявляет — TArray<TSharedPtr<FStructOnScope>> Structs;
205 Вызывает DetailBuilder.GetStructsBeingCustomized(Structs)
207 Если (Structs.Num() == 0)
210   Завершает вызов без значения
213 Объявляет — const UStruct* Struct = Structs[0]->GetStruct();
214 Если (!Struct || Struct != FNewLevelInstanceParams::StaticStruct())
217   Завершает вызов без значения
221 Записывает в CreationParams значение (FNewLevelInstanceParams*)Structs[0]->GetStructMemory()
223 Объявляет — TSharedPtr<IPropertyHandle> PivotTypeProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FNewLevelInstanceParams, PivotType), (UClass*)FNewLevelInstanceParams::StaticStruct());
224 Объявляет — TSharedPtr<IPropertyHandle> PivotActorProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(FNewLevelInstanceParams, PivotActor), (UClass*)FNewLevelInstanceParams::StaticStruct());
227 Объявляет — IDetailCategoryBuilder& PivotCategoryBuilder = DetailBuilder.EditCategory("Pivot", FText::GetEmpty(), ECategoryPriority::Uncommon);
228 Вызывает PivotCategoryBuilder.AddProperty(PivotTypeProperty)
229 Объявляет — IDetailPropertyRow& PivotActorPropertyRow = PivotCategoryBuilder.AddProperty(PivotActorProperty);
231 Объявляет — TSharedPtr<SWidget> NameWidget;
232 Объявляет — TSharedPtr<SWidget> ValueWidget;
233 Объявляет — FDetailWidgetRow Row;
234 Вызывает PivotActorPropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
236 Объявляет — const bool bShowChildren = true;
237 Операция — PivotActorPropertyRow.CustomWidget(bShowChildren) .NameContent() .MinDesiredWidth(Row.NameWidget.MinWidth) .MaxDesiredWidth(Row.NameWidget.MaxWidth) [ NameWidget.ToSharedRef() ] .ValueContent() .MinDesiredWidth(Row.ValueWidget.MinWidth) .MaxDesiredWidth(Row.ValueWidget.MaxWidth) [ SNew(SLevelInstancePivotPicker) .OnPivotActorPicked(this, &FNewLevelInstanceParamsDetails::OnSelectedPivotActorChanged) .IsEnabled(this, &FNewLevelInstanceParamsDetails::IsPivotActorSelectionEnabled) ]
```

<a id="sym-1055214"></a>

## SNewLevelInstanceDialog::SLATE_BEGIN_ARGS

Source/Editor/LevelInstanceEditor/Private/SNewLevelInstanceDialog.h, строка 28 · function

```
SNewLevelInstanceDialog::SLATE_BEGIN_ARGS(SNewLevelInstanceDialog)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1055215"></a>

## SNewLevelInstanceDialog::SLATE_ATTRIBUTE

Source/Editor/LevelInstanceEditor/Private/SNewLevelInstanceDialog.h, строка 30 · prototype

```
SNewLevelInstanceDialog::SLATE_ATTRIBUTE(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
A pointer to the parent window
```

<a id="sym-1055216"></a>

## SNewLevelInstanceDialog::Construct

Source/Editor/LevelInstanceEditor/Private/SNewLevelInstanceDialog.h, строка 42 · prototype

```
void SNewLevelInstanceDialog::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055205)

Комментарий исходника

```
Construct this widget.  Called by the SNew() Slate macro.

@param	InArgs				Declaration used by the SNew() macro to construct this widget
@param	InViewModel			The UI logic not specific to slate
```

<a id="sym-1055217"></a>

## SNewLevelInstanceDialog::ClickedOk

Source/Editor/LevelInstanceEditor/Private/SNewLevelInstanceDialog.h, строка 46 · function

```
bool SNewLevelInstanceDialog::ClickedOk() const
```

AST · строки 46–46

```
46 Возвращает bClickedOk
```

<a id="sym-1055218"></a>

## SNewLevelInstanceDialog::GetCreationParams

Source/Editor/LevelInstanceEditor/Private/SNewLevelInstanceDialog.h, строка 48 · function

```
FNewLevelInstanceParams & SNewLevelInstanceDialog::GetCreationParams()
```

Границы Ctags · строки 48–48

```
48 Возвращает CreationParams
```

<a id="sym-1055219"></a>

## SNewLevelInstanceDialog::OnOkClicked

Source/Editor/LevelInstanceEditor/Private/SNewLevelInstanceDialog.h, строка 51 · prototype

```
FReply SNewLevelInstanceDialog::OnOkClicked()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055209)

<a id="sym-1055220"></a>

## SNewLevelInstanceDialog::IsOkEnabled

Source/Editor/LevelInstanceEditor/Private/SNewLevelInstanceDialog.h, строка 52 · prototype

```
bool SNewLevelInstanceDialog::IsOkEnabled() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055208)

<a id="sym-1055221"></a>

## SNewLevelInstanceDialog::OnCancelClicked

Source/Editor/LevelInstanceEditor/Private/SNewLevelInstanceDialog.h, строка 54 · prototype

```
FReply SNewLevelInstanceDialog::OnCancelClicked()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055210)

<a id="sym-1055222"></a>

## FNewLevelInstanceParamsDetails::FNewLevelInstanceParamsDetails

Source/Editor/LevelInstanceEditor/Private/SNewLevelInstanceDialog.h, строка 70 · function

```
FNewLevelInstanceParamsDetails::FNewLevelInstanceParamsDetails(TArray<AActor * > InPivotActors)
```

AST · строки 70–72

```
71 Инициализирует — : CreationParams(nullptr), PivotActors(InPivotActors)
72 Пустое тело функции.
```

<a id="sym-1055223"></a>

## FNewLevelInstanceParamsDetails::MakeInstance

Source/Editor/LevelInstanceEditor/Private/SNewLevelInstanceDialog.h, строка 74 · function

```
TSharedRef<IDetailCustomization> FNewLevelInstanceParamsDetails::MakeInstance(TArray<AActor * > InPivotActors)
```

AST · строки 74–77

```
76 Возвращает MakeShareable(new FNewLevelInstanceParamsDetails(InPivotActors))
```

<a id="sym-1055224"></a>

## FNewLevelInstanceParamsDetails::CustomizeDetails

Source/Editor/LevelInstanceEditor/Private/SNewLevelInstanceDialog.h, строка 79 · prototype

```
void FNewLevelInstanceParamsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055213)

<a id="sym-1055225"></a>

## FNewLevelInstanceParamsDetails::OnSelectedPivotActorChanged

Source/Editor/LevelInstanceEditor/Private/SNewLevelInstanceDialog.h, строка 81 · prototype

```
void FNewLevelInstanceParamsDetails::OnSelectedPivotActorChanged(AActor * NewValue)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055211)

<a id="sym-1055226"></a>

## FNewLevelInstanceParamsDetails::IsPivotActorSelectionEnabled

Source/Editor/LevelInstanceEditor/Private/SNewLevelInstanceDialog.h, строка 82 · prototype

```
bool FNewLevelInstanceParamsDetails::IsPivotActorSelectionEnabled() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055212)

<a id="sym-1055227"></a>

## ULevelInstanceEditorSettings::ULevelInstanceEditorSettings

Source/Editor/LevelInstanceEditor/Public/LevelInstanceEditorSettings.h, строка 19 · prototype

```
ULevelInstanceEditorSettings::ULevelInstanceEditorSettings()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055142)

<a id="sym-1055228"></a>

## ULevelInstanceEditorPerProjectUserSettings::ULevelInstanceEditorPerProjectUserSettings

Source/Editor/LevelInstanceEditor/Public/LevelInstanceEditorSettings.h, строка 41 · prototype

```
ULevelInstanceEditorPerProjectUserSettings::ULevelInstanceEditorPerProjectUserSettings()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055143)

<a id="sym-1055229"></a>

## ULevelInstanceEditorPerProjectUserSettings::UpdateFrom

Source/Editor/LevelInstanceEditor/Public/LevelInstanceEditorSettings.h, строка 43 · prototype

```
void ULevelInstanceEditorPerProjectUserSettings::UpdateFrom(const FNewLevelInstanceParams & Params)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055144)

<a id="sym-1055230"></a>

## ULevelInstanceEditorPerProjectUserSettings::GetCategoryName

Source/Editor/LevelInstanceEditor/Public/LevelInstanceEditorSettings.h, строка 46 · function

```
FName ULevelInstanceEditorPerProjectUserSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "ContentEditors". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает TEXT("ContentEditors")
```

<a id="sym-1055231"></a>

## FPackedLevelActorUtils::GetPackedBlueprintsForWorldAsset

Source/Editor/LevelInstanceEditor/Public/PackedLevelActorUtils.h, строка 15 · prototype

```
void FPackedLevelActorUtils::GetPackedBlueprintsForWorldAsset(const TSoftObjectPtr<UWorld> & InWorldAsset,TSet<TSoftObjectPtr<UBlueprint>> & OutPackedBlueprintAssets,bool bInLoadedOnly=false)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055188)

<a id="sym-1055232"></a>

## FPackedLevelActorUtils::CanPack

Source/Editor/LevelInstanceEditor/Public/PackedLevelActorUtils.h, строка 17 · prototype

```
bool FPackedLevelActorUtils::CanPack()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055189)

<a id="sym-1055233"></a>

## FPackedLevelActorUtils::PackAllLoadedActors

Source/Editor/LevelInstanceEditor/Public/PackedLevelActorUtils.h, строка 19 · prototype

```
void FPackedLevelActorUtils::PackAllLoadedActors()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055190)

<a id="sym-1055234"></a>

## FPackedLevelActorUtils::CreateOrUpdateBlueprint

Source/Editor/LevelInstanceEditor/Public/PackedLevelActorUtils.h, строка 21 · prototype

```
bool FPackedLevelActorUtils::CreateOrUpdateBlueprint(ILevelInstanceInterface * InLevelInstance,TSoftObjectPtr<UBlueprint> InBlueprintAsset,bool bCheckoutAndSave=true,bool bPromptForSave=true)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055192)

<a id="sym-1055235"></a>

## FPackedLevelActorUtils::CreateOrUpdateBlueprint

Source/Editor/LevelInstanceEditor/Public/PackedLevelActorUtils.h, строка 23 · prototype

```
bool FPackedLevelActorUtils::CreateOrUpdateBlueprint(TSoftObjectPtr<UWorld> InWorldAsset,TSoftObjectPtr<UBlueprint> InBlueprintAsset,bool bCheckoutAndSave=true,bool bPromptForSave=true)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055193)

<a id="sym-1055236"></a>

## FPackedLevelActorUtils::UpdateBlueprint

Source/Editor/LevelInstanceEditor/Public/PackedLevelActorUtils.h, строка 25 · prototype

```
void FPackedLevelActorUtils::UpdateBlueprint(UBlueprint * InBlueprint,bool bCheckoutAndSave=true)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055194)

<a id="sym-1055237"></a>

## FPackedLevelActorUtils::UpdateAllPackedBlueprintsForWorldAssetBlueprint

Source/Editor/LevelInstanceEditor/Public/PackedLevelActorUtils.h, строка 27 · prototype

```
void FPackedLevelActorUtils::UpdateAllPackedBlueprintsForWorldAssetBlueprint(const TSoftObjectPtr<UWorld> & InWorldAsset,bool bInLoadedOnly=false)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055195)

<a id="sym-1055238"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::SLATE_BEGIN_ARGS

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 49 · function

```
__anond0ef5f470111::SLocalizationCommandletExecutor::SLATE_BEGIN_ARGS(SLocalizationCommandletExecutor)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1055239"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::FTaskListModel::FTaskListModel

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 63 · function

```
__anond0ef5f470111::SLocalizationCommandletExecutor::FTaskListModel::FTaskListModel()
```

AST · строки 63–66

```
64 Инициализирует — : State(EState::Queued)
65 Пустое тело функции.
```

<a id="sym-1055240"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::SLocalizationCommandletExecutor

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 77 · prototype

```
__anond0ef5f470111::SLocalizationCommandletExecutor::SLocalizationCommandletExecutor()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055262)

<a id="sym-1055241"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::~SLocalizationCommandletExecutor

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 78 · prototype

```
__anond0ef5f470111::SLocalizationCommandletExecutor::~SLocalizationCommandletExecutor()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055263)

<a id="sym-1055242"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::Construct

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 80 · prototype

```
void __anond0ef5f470111::SLocalizationCommandletExecutor::Construct(const FArguments & Arguments,const TSharedRef<SWindow> & ParentWindow,const TArray<LocalizationCommandletExecution::FTask> & Tasks)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055264)

<a id="sym-1055243"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::Tick

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 81 · prototype

```
void __anond0ef5f470111::SLocalizationCommandletExecutor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055265)

<a id="sym-1055244"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::WasSuccessful

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 82 · prototype

```
bool __anond0ef5f470111::SLocalizationCommandletExecutor::WasSuccessful() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055266)

<a id="sym-1055245"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::Log

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 83 · prototype

```
void __anond0ef5f470111::SLocalizationCommandletExecutor::Log(const FString & String)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055268)

<a id="sym-1055246"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::ExecuteCommandlet

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 86 · prototype

```
void __anond0ef5f470111::SLocalizationCommandletExecutor::ExecuteCommandlet(const TSharedRef<FTaskListModel> & TaskListModel)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055270)

<a id="sym-1055247"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::OnCommandletProcessCompletion

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 87 · prototype

```
void __anond0ef5f470111::SLocalizationCommandletExecutor::OnCommandletProcessCompletion(const int32 ReturnCode)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055269)

<a id="sym-1055248"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::CancelCommandlet

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 88 · prototype

```
void __anond0ef5f470111::SLocalizationCommandletExecutor::CancelCommandlet()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055273)

<a id="sym-1055249"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::CleanUpProcessAndPump

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 89 · prototype

```
void __anond0ef5f470111::SLocalizationCommandletExecutor::CleanUpProcessAndPump()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055274)

<a id="sym-1055250"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::HasCompleted

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 91 · prototype

```
bool __anond0ef5f470111::SLocalizationCommandletExecutor::HasCompleted() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055275)

<a id="sym-1055251"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::GetProgressMessageText

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 93 · prototype

```
FText __anond0ef5f470111::SLocalizationCommandletExecutor::GetProgressMessageText() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055276)

<a id="sym-1055252"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::GetProgressPercentage

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 94 · prototype

```
TOptional<float> __anond0ef5f470111::SLocalizationCommandletExecutor::GetProgressPercentage() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055277)

<a id="sym-1055253"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::OnGenerateTaskListRow

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 96 · prototype

```
TSharedRef<ITableRow> __anond0ef5f470111::SLocalizationCommandletExecutor::OnGenerateTaskListRow(TSharedPtr<FTaskListModel> TaskListModel,const TSharedRef<STableViewBase> & Table)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055289)

<a id="sym-1055254"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::GetCurrentTaskToView

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 97 · prototype

```
TSharedPtr<FTaskListModel> __anond0ef5f470111::SLocalizationCommandletExecutor::GetCurrentTaskToView() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1055255"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::GetCurrentTaskProcessArguments

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 99 · prototype

```
FText __anond0ef5f470111::SLocalizationCommandletExecutor::GetCurrentTaskProcessArguments() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055291)

<a id="sym-1055256"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::GetLogString

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 100 · prototype

```
FText __anond0ef5f470111::SLocalizationCommandletExecutor::GetLogString() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055292)

<a id="sym-1055257"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::OnCopyLogClicked

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 102 · prototype

```
FReply __anond0ef5f470111::SLocalizationCommandletExecutor::OnCopyLogClicked()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055293)

<a id="sym-1055258"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::CopyLogToClipboard

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 103 · prototype

```
void __anond0ef5f470111::SLocalizationCommandletExecutor::CopyLogToClipboard()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055294)

<a id="sym-1055259"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::OnSaveLogClicked

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 105 · prototype

```
FReply __anond0ef5f470111::SLocalizationCommandletExecutor::OnSaveLogClicked()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055295)

<a id="sym-1055260"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::GetCloseButtonText

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 107 · prototype

```
FText __anond0ef5f470111::SLocalizationCommandletExecutor::GetCloseButtonText() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055296)

<a id="sym-1055261"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::OnCloseButtonClicked

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 108 · prototype

```
FReply __anond0ef5f470111::SLocalizationCommandletExecutor::OnCloseButtonClicked()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055297)

<a id="sym-1055262"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::SLocalizationCommandletExecutor

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 129 · function

```
__anond0ef5f470111::SLocalizationCommandletExecutor::SLocalizationCommandletExecutor()
```

AST · строки 129–134

```
130 Инициализирует — : CurrentTaskIndex(INDEX_NONE) , Runnable(nullptr) , RunnableThread(nullptr)
133 Пустое тело функции.
```

<a id="sym-1055263"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::~SLocalizationCommandletExecutor

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 136 · function

```
__anond0ef5f470111::SLocalizationCommandletExecutor::~SLocalizationCommandletExecutor()
```

Передаёт управление CancelCommandlet без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает CancelCommandlet()
```

<a id="sym-1055264"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::Construct

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 141 · function

```
void __anond0ef5f470111::SLocalizationCommandletExecutor::Construct(const FArguments & Arguments,const TSharedRef<SWindow> & InParentWindow,const TArray<LocalizationCommandletExecution::FTask> & Tasks)
```

AST · строки 141–287

```
143 Записывает в ParentWindow значение InParentWindow
145 Перебор — for (const LocalizationCommandletExecution::FTask& Task : Tasks)
147   Объявляет — const TSharedRef<FTaskListModel> Model = MakeShareable(new FTaskListModel());
148   Записывает в Model->Task значение Task
149   Вызывает TaskListModels.Add(Model)
152 Объявляет — TSharedRef<SScrollBar> VerticalScrollBar = SNew(SScrollBar) .Orientation(Orient_Vertical);
154 Объявляет — TSharedRef<SScrollBar> HorizontalScrollBar = SNew(SScrollBar) .Orientation(Orient_Horizontal);
157 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(8.0, 16.0, 16.0, 0.0) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(this, &SLocalizationCommandletExecutor::GetProgressMessageText) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0, 4.0, 0.0, 0.0) [ SAssignNew(ProgressBar, SProgressBar) .Percent(this, &SLocalizationCommandletExecutor::GetProgressPercentage) ] ] + SVerticalBox::Slot() .FillHeight(0.5) .Padding(0.0, 32.0, 8.0, 0.0) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ SAssignNew(TaskListView, SListView< TSharedPtr<FTaskListModel> >) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("StatusIcon") .DefaultLabel(FText::GetEmpty()) .FixedWidth(20.0) + SHeaderRow::Column("TaskName") .DefaultLabel(LOCTEXT("TaskListNameColumnLabel", "Task")) .FillWidth(1.0) ) .ListItemsSource(&TaskListModels) .OnGenerateRow(this, &SLocalizationCommandletExecutor::OnGenerateTaskListRow) .SelectionMode(ESelectionMode::Single) ] ] + SVerticalBox::Slot() .FillHeight(0.5) .Padding(0.0, 32.0, 8.0, 0.0) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SMultiLineEditableText) .TextStyle(FAppStyle::Get(), "LocalizationDashboard.CommandletLog.Text") .Text(this, &SLocalizationCommandletExecutor::GetLogString) .IsReadOnly(true) .HScrollBar(HorizontalScrollBar) .VScrollBar(VerticalScrollBar) ] +SVerticalBox::Slot() .AutoHeight() [ HorizontalScrollBar ] ] +SHorizontalBox::Slot() .AutoWidth() [ VerticalScrollBar ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 5.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ContentPadding(FMargin(6.0f, 2.0f)) .Text(LOCTEXT("CopyLogButtonText", "Copy Log")) .ToolTipText(LOCTEXT("CopyLogButtonTooltip", "Copy the logged text to the clipboard.")) .OnClicked(this, &SLocalizationCommandletExecutor::OnCopyLogClicked) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ContentPadding(FMargin(6.0f, 2.0f)) .Text(LOCTEXT("SaveLogButtonText", "Save Log...")) .ToolTipText(LOCTEXT("SaveLogButtonToolTip", "Save the logged text to a file.")) .OnClicked(this, &SLocalizationCommandletExecutor::OnSaveLogClicked) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ContentPadding(FMargin(6.0f, 2.0f)) .OnClicked(this, &SLocalizationCommandletExecutor::OnCloseButtonClicked) [ SNew(STextBlock) .Text(this, &SLocalizationCommandletExecutor::GetCloseButtonText) ] ] ] ]
277 Если (TaskListModels.Num() > 0)
279   Записывает в CurrentTaskIndex значение 0
280   Вызывает ExecuteCommandlet(TaskListModels[CurrentTaskIndex].ToSharedRef())
282   Если (TaskListView.IsValid())
284     Вызывает TaskListView->SetSelection(TaskListModels[CurrentTaskIndex])
```

<a id="sym-1055265"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::Tick

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 289 · function

```
void __anond0ef5f470111::SLocalizationCommandletExecutor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 289–323

```
291 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
294 Если (!PendingLogData.String.IsEmpty())
296   Объявляет — FString String;
300   Объявляет — FScopeLock ScopeLock(&PendingLogData.CriticalSection);
301   Записывает в String значение PendingLogData.String
302   Вызывает PendingLogData.String.Empty()
306   Если (TaskListModels.IsValidIndex(CurrentTaskIndex))
308     Объявляет — const TSharedPtr<FTaskListModel> CurrentTaskModel = TaskListModels[CurrentTaskIndex];
309     Вызывает CurrentTaskModel->LogOutput.Append(String)
314 Если (CommandletProcess.IsValid())
316   Объявляет — FProcHandle CurrentProcessHandle = CommandletProcess->GetHandle();
317   Объявляет — int32 ReturnCode;
318   Если (CurrentProcessHandle.IsValid() && FPlatformProcess::GetProcReturnCode(CurrentProcessHandle, &ReturnCode))
320     Вызывает OnCommandletProcessCompletion(ReturnCode)
```

<a id="sym-1055266"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::WasSuccessful

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 325 · function

```
bool __anond0ef5f470111::SLocalizationCommandletExecutor::WasSuccessful() const
```

AST · строки 325–328

```
327 Возвращает HasCompleted() && !TaskListModels.ContainsByPredicate([](const TSharedPtr<FTaskListModel>& TaskListModel){return TaskListModel->State != FTaskListModel::EState::Succeeded;})
```

<a id="sym-1055267"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::WasSuccessful::__anond0ef5f470302

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 327 · function

```
__anond0ef5f470111::SLocalizationCommandletExecutor::WasSuccessful::__anond0ef5f470302(const TSharedPtr<FTaskListModel>& TaskListModel)
```

Лямбда AST · строки 327–327

```
327 Захват лямбды — []
327 Возвращает TaskListModel->State != FTaskListModel::EState::Succeeded
```

<a id="sym-1055268"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::Log

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 330 · function

```
void __anond0ef5f470111::SLocalizationCommandletExecutor::Log(const FString & String)
```

AST · строки 330–334

```
332 Объявляет — FScopeLock ScopeLock(&PendingLogData.CriticalSection);
333 Обновляет PendingLogData.String операцией += с String
```

<a id="sym-1055269"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::OnCommandletProcessCompletion

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 336 · function

```
void __anond0ef5f470111::SLocalizationCommandletExecutor::OnCommandletProcessCompletion(const int32 ReturnCode)
```

AST · строки 336–378

```
338 Вызывает CleanUpProcessAndPump()
341 Объявляет — TSharedPtr<FTaskListModel> CurrentTaskModel = TaskListModels[CurrentTaskIndex];
344 Если (!CurrentTaskModel->Task.ShouldUseProjectFile)
346   Объявляет — const FString& EngineIniFile = SourceControlHelpers::GetGlobalSettingsIni();
347   Объявляет — const FString BackupEngineIniFile = FPaths::EngineSavedDir() / FPaths::GetCleanFilename(EngineIniFile) + TEXT(".bak");
348   Если (!IFileManager::Get().Move(*EngineIniFile, *BackupEngineIniFile))
355 Если (ReturnCode == 0)
357   Записывает в CurrentTaskModel->State значение FTaskListModel::EState::Succeeded
359   Операция — ++CurrentTaskIndex
362   Если (TaskListModels.IsValidIndex(CurrentTaskIndex))
364     Записывает в CurrentTaskModel значение TaskListModels[CurrentTaskIndex]
365     Вызывает ExecuteCommandlet(CurrentTaskModel.ToSharedRef())
367     Если (TaskListView.IsValid())
369       Вызывает TaskListView->SetSelection(TaskListModels[CurrentTaskIndex])
374 Иначе
376   Записывает в CurrentTaskModel->State значение FTaskListModel::EState::Failed
```

<a id="sym-1055270"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::ExecuteCommandlet

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 380 · function

```
void __anond0ef5f470111::SLocalizationCommandletExecutor::ExecuteCommandlet(const TSharedRef<FTaskListModel> & TaskListModel)
```

AST · строки 380–466

```
383 Если (!TaskListModel->Task.ShouldUseProjectFile)
385   Объявляет — const FString& EngineIniFile = SourceControlHelpers::GetGlobalSettingsIni();
388   Объявляет — const FString BackupEngineIniFile = FPaths::EngineSavedDir() / FPaths::GetCleanFilename(EngineIniFile) + TEXT(".bak");
389   Если (COPY_OK == IFileManager::Get().Copy(*BackupEngineIniFile, *EngineIniFile))
392     Объявляет — const FString& ProjectIniFile = SourceControlHelpers::GetSettingsIni();
393     Если (COPY_OK == IFileManager::Get().Copy(*EngineIniFile, *ProjectIniFile))
398   Иначе
404 Записывает в CommandletProcess значение FLocalizationCommandletProcess::Execute(TaskListModel->Task.ScriptPath, TaskListModel->Task.ShouldUseProjectFile)
405 Если (CommandletProcess.IsValid())
407   Записывает в TaskListModel->State значение FTaskListModel::EState::InProgress
408   Записывает в TaskListModel->ProcessArguments значение CommandletProcess->GetProcessArguments()
410 Иначе
412   Записывает в TaskListModel->State значение FTaskListModel::EState::Failed
413   Завершает вызов без значения
416 Операция — class FCommandletLogPump : public FRunnable { public: FCommandletLogPump(void* const InReadPipe, const FProcHandle& InCommandletProcessHandle, SLocalizationCommandletExecutor& InCommandletWidget) : ReadPipe(InReadPipe) , CommandletProcessHandle(InCommandletProcessHandle) , CommandletWidget(&InCommandletWidget) { } uint32 Run() override { for(;;) { // Read from pipe. const FString PipeString = FPlatformProcess::ReadPipe(ReadPipe); // Process buffer. if (!PipeString.IsEmpty()) { // Add strings to log. if (CommandletWidget) { CommandletWidget->Log(PipeString); } } // If the process isn't running and there's no data in the pipe, we're done. if (!FPlatformProcess::IsProcRunning(CommandletProcessHandle) && PipeString.IsEmpty()) { break; } // Sleep. FPlatformProcess::Sleep(0.0f); } int32 ReturnCode = 0; return FPlatformProcess::GetProcReturnCode(CommandletProcessHandle, &ReturnCode) ? ReturnCode : -1; } private: void* const ReadPipe; FProcHandle CommandletProcessHandle; SLocalizationCommandletExecutor* const CommandletWidget; }
464 Записывает в Runnable значение new FCommandletLogPump(CommandletProcess->GetReadPipe(), CommandletProcess->GetHandle(), *this)
465 Записывает в RunnableThread значение FRunnableThread::Create(Runnable, TEXT("Localization Commandlet Log Pump Thread"))
```

<a id="sym-1055271"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::ExecuteCommandlet::FCommandletLogPump::FCommandletLogPump

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 419 · function

```
__anond0ef5f470111::SLocalizationCommandletExecutor::ExecuteCommandlet::FCommandletLogPump::FCommandletLogPump(void * const InReadPipe,const FProcHandle & InCommandletProcessHandle,SLocalizationCommandletExecutor & InCommandletWidget)
```

AST · строки 419–424

```
420 Инициализирует — : ReadPipe(InReadPipe) , CommandletProcessHandle(InCommandletProcessHandle) , CommandletWidget(&InCommandletWidget)
423 Пустое тело функции.
```

<a id="sym-1055272"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::ExecuteCommandlet::FCommandletLogPump::Run

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 426 · function

```
uint32 __anond0ef5f470111::SLocalizationCommandletExecutor::ExecuteCommandlet::FCommandletLogPump::Run()
```

AST · строки 426–455

```
428 Цикл — for(;;)
431   Объявляет — const FString PipeString = FPlatformProcess::ReadPipe(ReadPipe);
434   Если (!PipeString.IsEmpty())
437     Если (CommandletWidget)
439       Вызывает CommandletWidget->Log(PipeString)
444   Если (!FPlatformProcess::IsProcRunning(CommandletProcessHandle) && PipeString.IsEmpty())
446     Выходит из ближайшего цикла или switch — break;
450   Вызывает FPlatformProcess::Sleep(0.0f)
453 Объявляет — int32 ReturnCode = 0;
454 Возвращает FPlatformProcess::GetProcReturnCode(CommandletProcessHandle, &ReturnCode) ? ReturnCode : -1
```

<a id="sym-1055273"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::CancelCommandlet

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 468 · function

```
void __anond0ef5f470111::SLocalizationCommandletExecutor::CancelCommandlet()
```

Передаёт управление CleanUpProcessAndPump без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 468–471

```
470 Вызывает CleanUpProcessAndPump()
```

<a id="sym-1055274"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::CleanUpProcessAndPump

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 473 · function

```
void __anond0ef5f470111::SLocalizationCommandletExecutor::CleanUpProcessAndPump()
```

AST · строки 473–499

```
475 Если (CommandletProcess.IsValid())
477   Объявляет — FProcHandle CommandletProcessHandle = CommandletProcess->GetHandle();
478   Если (CommandletProcessHandle.IsValid() && FPlatformProcess::IsProcRunning(CommandletProcessHandle))
480     Вызывает FPlatformProcess::TerminateProc(CommandletProcessHandle, true)
484 Если (RunnableThread)
486   Вызывает RunnableThread->WaitForCompletion()
487   Операция — delete RunnableThread
488   Записывает в RunnableThread значение nullptr
491 Если (Runnable)
493   Операция — delete Runnable
494   Записывает в Runnable значение nullptr
498 Вызывает CommandletProcess.Reset()
```

<a id="sym-1055275"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::HasCompleted

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 501 · function

```
bool __anond0ef5f470111::SLocalizationCommandletExecutor::HasCompleted() const
```

AST · строки 501–504

```
503 Возвращает CurrentTaskIndex == TaskListModels.Num()
```

<a id="sym-1055276"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::GetProgressMessageText

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 506 · function

```
FText __anond0ef5f470111::SLocalizationCommandletExecutor::GetProgressMessageText() const
```

AST · строки 506–509

```
508 Возвращает TaskListModels.IsValidIndex(CurrentTaskIndex) ? TaskListModels[CurrentTaskIndex]->Task.Name : FText::GetEmpty()
```

<a id="sym-1055277"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::GetProgressPercentage

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 511 · function

```
TOptional<float> __anond0ef5f470111::SLocalizationCommandletExecutor::GetProgressPercentage() const
```

AST · строки 511–514

```
513 Возвращает TOptional<float>(float(CurrentTaskIndex) / float(TaskListModels.Num()))
```

<a id="sym-1055278"></a>

## __anond0ef5f470111::STaskRow::Construct

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 519 · prototype

```
void __anond0ef5f470111::STaskRow::Construct(const FTableRowArgs & InArgs,const TSharedRef<STableViewBase> & OwnerTableView,const TSharedRef<SLocalizationCommandletExecutor::FTaskListModel> & InTaskListModel)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055283)

<a id="sym-1055279"></a>

## __anond0ef5f470111::STaskRow::GenerateWidgetForColumn

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 520 · prototype

```
TSharedRef<SWidget> __anond0ef5f470111::STaskRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055284)

<a id="sym-1055280"></a>

## __anond0ef5f470111::STaskRow::HandleIconColorAndOpacity

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 523 · prototype

```
FSlateColor __anond0ef5f470111::STaskRow::HandleIconColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055286)

<a id="sym-1055281"></a>

## __anond0ef5f470111::STaskRow::HandleIconImage

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 524 · prototype

```
const FSlateBrush * __anond0ef5f470111::STaskRow::HandleIconImage() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055287)

<a id="sym-1055282"></a>

## __anond0ef5f470111::STaskRow::HandleThrobberVisibility

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 525 · prototype

```
EVisibility __anond0ef5f470111::STaskRow::HandleThrobberVisibility() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055288)

<a id="sym-1055283"></a>

## __anond0ef5f470111::STaskRow::Construct

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 531 · function

```
void __anond0ef5f470111::STaskRow::Construct(const FTableRowArgs & InArgs,const TSharedRef<STableViewBase> & OwnerTableView,const TSharedRef<SLocalizationCommandletExecutor::FTaskListModel> & InTaskListModel)
```

AST · строки 531–536

```
533 Записывает в TaskListModel значение InTaskListModel
535 Вызывает FSuperRowType::Construct(InArgs, OwnerTableView)
```

<a id="sym-1055284"></a>

## __anond0ef5f470111::STaskRow::GenerateWidgetForColumn

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 538 · function

```
TSharedRef<SWidget> __anond0ef5f470111::STaskRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 538–572

```
540 Если (ColumnName == "StatusIcon")
542   Возвращает SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SThrobber) .Animate(SThrobber::VerticalAndOpacity) .NumPieces(1) .Visibility(this, &STaskRow::HandleThrobberVisibility) ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(this, &STaskRow::HandleIconColorAndOpacity) .Image(this, &STaskRow::HandleIconImage) ]
562 Иначе
562   Если (ColumnName == "TaskName")
564     Возвращает SNew(STextBlock) .Text(TaskListModel->Task.Name) .ToolTipText_Lambda( [this]{ return FText::FromString(TaskListModel->ProcessArguments); } )
568   Иначе
570     Возвращает SNullWidget::NullWidget
```

<a id="sym-1055285"></a>

## __anond0ef5f470111::STaskRow::GenerateWidgetForColumn::__anond0ef5f470402

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 566 · function

```
__anond0ef5f470111::STaskRow::GenerateWidgetForColumn::__anond0ef5f470402
```

Лямбда AST · строки 566–566

```
566 Захват лямбды — [this]
566 Возвращает FText::FromString(TaskListModel->ProcessArguments)
```

<a id="sym-1055286"></a>

## __anond0ef5f470111::STaskRow::HandleIconColorAndOpacity

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 574 · function

```
FSlateColor __anond0ef5f470111::STaskRow::HandleIconColorAndOpacity() const
```

AST · строки 574–590

```
576 Если (TaskListModel.IsValid())
578   Выбор ветви — switch(TaskListModel->State)
580     Ветка SLocalizationCommandletExecutor::FTaskListModel::EState::InProgress
581       Возвращает FLinearColor::Yellow
582     Ветка SLocalizationCommandletExecutor::FTaskListModel::EState::Succeeded
583       Возвращает FLinearColor::Green
584     Ветка SLocalizationCommandletExecutor::FTaskListModel::EState::Failed
585       Возвращает FLinearColor::Red
589 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1055287"></a>

## __anond0ef5f470111::STaskRow::HandleIconImage

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 592 · function

```
const FSlateBrush * __anond0ef5f470111::STaskRow::HandleIconImage() const
```

AST · строки 592–606

```
594 Если (TaskListModel.IsValid())
596   Выбор ветви — switch(TaskListModel->State)
598     Ветка SLocalizationCommandletExecutor::FTaskListModel::EState::Succeeded
599       Возвращает FAppStyle::GetBrush("Symbols.Check")
600     Ветка SLocalizationCommandletExecutor::FTaskListModel::EState::Failed
601       Возвращает FAppStyle::GetBrush("Icons.Cross")
605 Возвращает NULL
```

<a id="sym-1055288"></a>

## __anond0ef5f470111::STaskRow::HandleThrobberVisibility

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 608 · function

```
EVisibility __anond0ef5f470111::STaskRow::HandleThrobberVisibility() const
```

AST · строки 608–620

```
610 Если (TaskListModel.IsValid())
612   Выбор ветви — switch(TaskListModel->State)
614     Ветка SLocalizationCommandletExecutor::FTaskListModel::EState::InProgress
615       Возвращает EVisibility::Visible
619 Возвращает EVisibility::Hidden
```

<a id="sym-1055289"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::OnGenerateTaskListRow

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 622 · function

```
TSharedRef<ITableRow> __anond0ef5f470111::SLocalizationCommandletExecutor::OnGenerateTaskListRow(TSharedPtr<FTaskListModel> TaskListModel,const TSharedRef<STableViewBase> & Table)
```

AST · строки 622–625

```
624 Возвращает SNew(STaskRow, Table, TaskListModel.ToSharedRef())
```

<a id="sym-1055290"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::GetCurrentTaskToView

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 627 · function

```
TSharedPtr<SLocalizationCommandletExecutor::FTaskListModel> __anond0ef5f470111::SLocalizationCommandletExecutor::GetCurrentTaskToView() const
```

AST · строки 627–635

```
629 Если (TaskListView.IsValid())
631   Объявляет — const TArray< TSharedPtr<FTaskListModel> > Selection = TaskListView->GetSelectedItems();
632   Возвращает Selection.Num() > 0 ? Selection.Top() : nullptr
634 Возвращает nullptr
```

<a id="sym-1055291"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::GetCurrentTaskProcessArguments

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 637 · function

```
FText __anond0ef5f470111::SLocalizationCommandletExecutor::GetCurrentTaskProcessArguments() const
```

AST · строки 637–641

```
639 Объявляет — const TSharedPtr<SLocalizationCommandletExecutor::FTaskListModel> TaskToView = GetCurrentTaskToView();
640 Возвращает TaskToView.IsValid() ? FText::FromString(TaskToView->ProcessArguments) : FText::GetEmpty()
```

<a id="sym-1055292"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::GetLogString

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 643 · function

```
FText __anond0ef5f470111::SLocalizationCommandletExecutor::GetLogString() const
```

AST · строки 643–647

```
645 Объявляет — const TSharedPtr<SLocalizationCommandletExecutor::FTaskListModel> TaskToView = GetCurrentTaskToView();
646 Возвращает TaskToView.IsValid() ? FText::FromString(TaskToView->LogOutput) : FText::GetEmpty()
```

<a id="sym-1055293"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::OnCopyLogClicked

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 649 · function

```
FReply __anond0ef5f470111::SLocalizationCommandletExecutor::OnCopyLogClicked()
```

AST · строки 649–654

```
651 Вызывает CopyLogToClipboard()
653 Возвращает FReply::Handled()
```

<a id="sym-1055294"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::CopyLogToClipboard

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 656 · function

```
void __anond0ef5f470111::SLocalizationCommandletExecutor::CopyLogToClipboard()
```

AST · строки 656–659

```
658 Вызывает FPlatformApplicationMisc::ClipboardCopy(*(GetLogString().ToString()))
```

<a id="sym-1055295"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::OnSaveLogClicked

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 661 · function

```
FReply __anond0ef5f470111::SLocalizationCommandletExecutor::OnSaveLogClicked()
```

AST · строки 661–700

```
663 Объявляет — const FString TextFileDescription = LOCTEXT("TextFileDescription", "Text File").ToString();
664 Объявляет — const FString TextFileExtension = TEXT("txt");
665 Объявляет — const FString TextFileExtensionWildcard = FString::Printf(TEXT("*.%s"), *TextFileExtension);
666 Объявляет — const FString FileTypes = FString::Printf(TEXT("%s (%s)|%s"), *TextFileDescription, *TextFileExtensionWildcard, *TextFileExtensionWildcard);
667 Объявляет — const FString DefaultFilename = FString::Printf(TEXT("%s.%s"), TEXT("Log"), *TextFileExtension);
668 Объявляет — const FString DefaultPath = FPaths::ProjectSavedDir();
670 Объявляет — TArray<FString> SaveFilenames;
671 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
674 Если (DesktopPlatform)
676   Объявляет — void* ParentWindowWindowHandle = NULL;
678   Объявляет — const TSharedPtr<SWindow>& ParentWindowPtr = FSlateApplication::Get().FindWidgetWindow(AsShared());
679   Если (ParentWindowPtr.IsValid() && ParentWindowPtr->GetNativeWindow().IsValid())
681     Записывает в ParentWindowWindowHandle значение ParentWindowPtr->GetNativeWindow()->GetOSWindowHandle()
684   Если (DesktopPlatform->SaveFileDialog( ParentWindowWindowHandle, LOCTEXT("SaveLogDialogTitle", "Save Log to File").ToString(), DefaultPath, DefaultFilename, FileTypes, EFileDialogFlags::None, SaveFilenames ))
695     Вызывает FFileHelper::SaveStringToFile( GetLogString().ToString(), *(SaveFilenames.Last()) )
699 Возвращает FReply::Handled()
```

<a id="sym-1055296"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::GetCloseButtonText

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 702 · function

```
FText __anond0ef5f470111::SLocalizationCommandletExecutor::GetCloseButtonText() const
```

AST · строки 702–705

```
704 Возвращает HasCompleted() ? LOCTEXT("OkButtonText", "OK") : LOCTEXT("CancelButtonText", "Cancel")
```

<a id="sym-1055297"></a>

## __anond0ef5f470111::SLocalizationCommandletExecutor::OnCloseButtonClicked

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 707 · function

```
FReply __anond0ef5f470111::SLocalizationCommandletExecutor::OnCloseButtonClicked()
```

AST · строки 707–715

```
709 Если (!HasCompleted())
711   Вызывает CancelCommandlet()
713 Вызывает ParentWindow->RequestDestroyWindow()
714 Возвращает FReply::Handled()
```

<a id="sym-1055298"></a>

## LocalizationCommandletExecution::Execute

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 718 · function

```
bool LocalizationCommandletExecution::Execute(const TSharedRef<SWindow> & ParentWindow,const FText & Title,const TArray<FTask> & Tasks)
```

AST · строки 718–732

```
720 Объявляет — const TSharedRef<SWindow> CommandletWindow = SNew(SWindow) .Title(Title) .SupportsMinimize(false) .AutoCenter(EAutoCenter::PreferredWorkArea) .ClientSize(FVector2D(600,400)) .ActivationPolicy(EWindowActivationPolicy::Always) .FocusWhenFirstShown(true);
727 Объявляет — const TSharedRef<SLocalizationCommandletExecutor> CommandletExecutor = SNew(SLocalizationCommandletExecutor, CommandletWindow, Tasks);
728 Вызывает CommandletWindow->SetContent(CommandletExecutor)
730 Вызывает FSlateApplication::Get().AddModalWindow(CommandletWindow, ParentWindow, false)
731 Возвращает CommandletExecutor->WasSuccessful()
```

<a id="sym-1055299"></a>

## FLocalizationCommandletProcess::Execute

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 734 · function

```
TSharedPtr<FLocalizationCommandletProcess> FLocalizationCommandletProcess::Execute(const FString & ConfigFilePath,const bool UseProjectFile)
```

AST · строки 734–774

```
737 Объявляет — void* ReadPipe;
738 Объявляет — void* WritePipe;
739 Если (!FPlatformProcess::CreatePipe(ReadPipe, WritePipe))
741   Возвращает nullptr
745 Объявляет — FString CommandletArguments;
747 Объявляет — const FString ConfigFileRelativeToGameDir = LocalizationConfigurationScript::MakePathRelativeForCommandletProcess(ConfigFilePath, UseProjectFile);
748 Записывает в CommandletArguments значение FString::Printf( TEXT("-config=\"%s\""), *ConfigFileRelativeToGameDir )
750 Если (FLocalizationSourceControlSettings::IsSourceControlEnabled())
752   Обновляет CommandletArguments операцией += с TEXT(" -EnableSCC")
754   Если (!FLocalizationSourceControlSettings::IsSourceControlAutoSubmitEnabled())
756     Обновляет CommandletArguments операцией += с TEXT(" -DisableSCCSubmit")
760 Обновляет CommandletArguments операцией += с TEXT(" -Unattended")
762 Объявляет — const FString ProjectFilePath = FString::Printf(TEXT("\"%s\""), *FPaths::ConvertRelativePathToFull(FPaths::GetProjectFilePath()));
763 Объявляет — const FString ProcessArguments = CommandletHelpers::BuildCommandletProcessArguments(TEXT("GatherText"), UseProjectFile ? *ProjectFilePath : nullptr, *CommandletArguments);
764 Объявляет — FProcHandle CommandletProcessHandle = FPlatformProcess::CreateProc(*FUnrealEdMisc::Get().GetExecutableForCommandlets(), *ProcessArguments, true, true, true, nullptr, 0, nullptr, WritePipe);
767 Если (!CommandletProcessHandle.IsValid())
769   Вызывает FPlatformProcess::ClosePipe(ReadPipe, WritePipe)
770   Возвращает nullptr
773 Возвращает MakeShareable(new FLocalizationCommandletProcess(ReadPipe, WritePipe, CommandletProcessHandle, ProcessArguments))
```

<a id="sym-1055300"></a>

## FLocalizationCommandletProcess::~FLocalizationCommandletProcess

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecution.cpp, строка 776 · function

```
FLocalizationCommandletProcess::~FLocalizationCommandletProcess()
```

AST · строки 776–783

```
778 Если (ProcessHandle.IsValid() && FPlatformProcess::IsProcRunning(ProcessHandle))
780   Вызывает FPlatformProcess::TerminateProc(ProcessHandle)
782 Вызывает FPlatformProcess::ClosePipe(ReadPipe, WritePipe)
```

<a id="sym-1055301"></a>

## IMPLEMENT_MODULE

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletExecutionModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,LocalizationCommandletExecution)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1055302"></a>

## LocalizationCommandletTasks::BroadcastLocalizationTargetsDataUpdated

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 21 · function

```
void LocalizationCommandletTasks::BroadcastLocalizationTargetsDataUpdated(TArrayView<ULocalizationTarget * const> Targets)
```

AST · строки 21–28

```
23 Перебор — for (ULocalizationTarget* Target : Targets)
25   Объявляет — const FString TargetContentPath = FPaths::Combine(Target->IsMemberOfEngineTargetSet() ? FPaths::EngineContentDir() : FPaths::ProjectContentDir(), TEXT("Localization"), Target->Settings.Name);
26   Вызывает LocalizationDelegates::OnLocalizationTargetDataUpdated.Broadcast(TargetContentPath)
```

<a id="sym-1055303"></a>

## LocalizationCommandletTasks::ExecuteTasksAndBroadcastLocalizationTargetsDataUpdated

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 30 · function

```
bool LocalizationCommandletTasks::ExecuteTasksAndBroadcastLocalizationTargetsDataUpdated(const TSharedRef<SWindow> & ParentWindow,const FText & Title,const TArray<LocalizationCommandletExecution::FTask> & Tasks,TArrayView<ULocalizationTarget * const> Targets)
```

AST · строки 30–38

```
32 Если (LocalizationCommandletExecution::Execute(ParentWindow, Title, Tasks))
34   Вызывает BroadcastLocalizationTargetsDataUpdated(Targets)
35   Возвращает true
37 Возвращает false
```

<a id="sym-1055304"></a>

## LocalizationCommandletTasks::ExecuteTasksAndBroadcastLocalizationTargetDataUpdated

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 40 · function

```
bool LocalizationCommandletTasks::ExecuteTasksAndBroadcastLocalizationTargetDataUpdated(const TSharedRef<SWindow> & ParentWindow,const FText & Title,const TArray<LocalizationCommandletExecution::FTask> & Tasks,ULocalizationTarget * const Target)
```

AST · строки 40–48

```
42 Если (LocalizationCommandletExecution::Execute(ParentWindow, Title, Tasks))
44   Вызывает BroadcastLocalizationTargetsDataUpdated(MakeArrayView(&Target, 1))
45   Возвращает true
47 Возвращает false
```

<a id="sym-1055305"></a>

## LocalizationCommandletTasks::GatherTextForTargets

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 52 · function

```
bool LocalizationCommandletTasks::GatherTextForTargets(const TSharedRef<SWindow> & ParentWindow,const TArray<ULocalizationTarget * > & Targets)
```

AST · строки 52–70

```
54 Объявляет — TArray<LocalizationCommandletExecution::FTask> Tasks;
56 Перебор — for (ULocalizationTarget* Target : Targets)
58   Объявляет — const bool ShouldUseProjectFile = !Target->IsMemberOfEngineTargetSet();
60   Объявляет — FFormatNamedArguments Arguments;
61   Вызывает Arguments.Add(TEXT("TargetName"), FText::FromString(Target->Settings.Name))
63   Объявляет — const FText GatherTaskName = FText::Format(LOCTEXT("GatherTaskNameFormat", "Gather Text for {TargetName}"), Arguments);
64   Объявляет — const FString GatherScriptPath = LocalizationConfigurationScript::GetGatherTextConfigPath(Target);
65   Вызывает LocalizationConfigurationScript::GenerateGatherTextConfigFile(Target).WriteWithSCC(GatherScriptPath)
66   Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(GatherTaskName, GatherScriptPath, ShouldUseProjectFile))
69 Возвращает ExecuteTasksAndBroadcastLocalizationTargetsDataUpdated(ParentWindow, LOCTEXT("GatherAllTargetsWindowTitle", "Gather Text for All Targets"), Tasks, Targets)
```

<a id="sym-1055306"></a>

## LocalizationCommandletTasks::GatherTextForTarget

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 72 · function

```
bool LocalizationCommandletTasks::GatherTextForTarget(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target)
```

AST · строки 72–86

```
74 Объявляет — TArray<LocalizationCommandletExecution::FTask> Tasks;
75 Объявляет — const bool ShouldUseProjectFile = !Target->IsMemberOfEngineTargetSet();
77 Объявляет — const FString GatherScriptPath = LocalizationConfigurationScript::GetGatherTextConfigPath(Target);
78 Вызывает LocalizationConfigurationScript::GenerateGatherTextConfigFile(Target).WriteWithSCC(GatherScriptPath)
79 Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(LOCTEXT("GatherTaskName", "Gather Text"), GatherScriptPath, ShouldUseProjectFile))
81 Объявляет — FFormatNamedArguments Arguments;
82 Вызывает Arguments.Add(TEXT("TargetName"), FText::FromString(Target->Settings.Name))
84 Объявляет — const FText WindowTitle = FText::Format(LOCTEXT("GatherTargetWindowTitle", "Gather Text for Target {TargetName}"), Arguments);
85 Возвращает ExecuteTasksAndBroadcastLocalizationTargetDataUpdated(ParentWindow, WindowTitle, Tasks, Target)
```

<a id="sym-1055307"></a>

## LocalizationCommandletTasks::ImportTextForTargets

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 89 · function

```
bool LocalizationCommandletTasks::ImportTextForTargets(const TSharedRef<SWindow> & ParentWindow,const TArray<ULocalizationTarget * > & Targets,const TOptional<FString> DirectoryPath)
```

AST · строки 89–113

```
91 Объявляет — TArray<LocalizationCommandletExecution::FTask> Tasks;
93 Перебор — for (ULocalizationTarget* Target : Targets)
95   Объявляет — const bool ShouldUseProjectFile = !Target->IsMemberOfEngineTargetSet();
97   Объявляет — FFormatNamedArguments Arguments;
98   Вызывает Arguments.Add(TEXT("TargetName"), FText::FromString(Target->Settings.Name))
100   Объявляет — const FText ImportTaskName = FText::Format(LOCTEXT("ImportTaskNameFormat", "Import Translations for {TargetName}"), Arguments);
101   Объявляет — const FString ImportScriptPath = LocalizationConfigurationScript::GetImportTextConfigPath(Target, TOptional<FString>());
102   Объявляет — const TOptional<FString> DirectoryPathForTarget = DirectoryPath.IsSet() ? DirectoryPath.GetValue() / Target->Settings.Name : TOptional<FString>();
103   Вызывает LocalizationConfigurationScript::GenerateImportTextConfigFile(Target, TOptional<FString>(), DirectoryPathForTarget).WriteWithSCC(ImportScriptPath)
104   Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(ImportTaskName, ImportScriptPath, ShouldUseProjectFile))
106   Объявляет — const FText ReportTaskName = FText::Format(LOCTEXT("ReportTaskNameFormat", "Generate Reports for {TargetName}"), Arguments);
107   Объявляет — const FString ReportScriptPath = LocalizationConfigurationScript::GetWordCountReportConfigPath(Target);
108   Вызывает LocalizationConfigurationScript::GenerateWordCountReportConfigFile(Target).WriteWithSCC(ReportScriptPath)
109   Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(ReportTaskName, ReportScriptPath, ShouldUseProjectFile))
112 Возвращает ExecuteTasksAndBroadcastLocalizationTargetsDataUpdated(ParentWindow, LOCTEXT("ImportForAllTargetsWindowTitle", "Import Translations for All Targets"), Tasks, Targets)
```

<a id="sym-1055308"></a>

## LocalizationCommandletTasks::ImportTextForTarget

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 115 · function

```
bool LocalizationCommandletTasks::ImportTextForTarget(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target,const TOptional<FString> DirectoryPath)
```

AST · строки 115–133

```
117 Объявляет — TArray<LocalizationCommandletExecution::FTask> Tasks;
118 Объявляет — const bool ShouldUseProjectFile = !Target->IsMemberOfEngineTargetSet();
120 Объявляет — const FString ImportScriptPath = LocalizationConfigurationScript::GetImportTextConfigPath(Target, TOptional<FString>());
121 Вызывает LocalizationConfigurationScript::GenerateImportTextConfigFile(Target, TOptional<FString>(), DirectoryPath).WriteWithSCC(ImportScriptPath)
122 Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(LOCTEXT("ImportTaskName", "Import Translations"), ImportScriptPath, ShouldUseProjectFile))
124 Объявляет — const FString ReportScriptPath = LocalizationConfigurationScript::GetWordCountReportConfigPath(Target);
125 Вызывает LocalizationConfigurationScript::GenerateWordCountReportConfigFile(Target).WriteWithSCC(ReportScriptPath)
126 Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(LOCTEXT("ReportTaskName", "Generate Reports"), ReportScriptPath, ShouldUseProjectFile))
128 Объявляет — FFormatNamedArguments Arguments;
129 Вызывает Arguments.Add(TEXT("TargetName"), FText::FromString(Target->Settings.Name))
131 Объявляет — const FText WindowTitle = FText::Format(LOCTEXT("ImportForTargetWindowTitle", "Import Translations for Target {TargetName}"), Arguments);
132 Возвращает ExecuteTasksAndBroadcastLocalizationTargetDataUpdated(ParentWindow, WindowTitle, Tasks, Target)
```

<a id="sym-1055309"></a>

## LocalizationCommandletTasks::ImportTextForCulture

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 135 · function

```
bool LocalizationCommandletTasks::ImportTextForCulture(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target,const FString & CultureName,const TOptional<FString> FilePath)
```

AST · строки 135–164

```
137 Объявляет — FCulturePtr Culture = FInternationalization::Get().GetCulture(CultureName);
138 Если (!Culture.IsValid())
140   Возвращает false
143 Объявляет — TArray<LocalizationCommandletExecution::FTask> Tasks;
144 Объявляет — const bool ShouldUseProjectFile = !Target->IsMemberOfEngineTargetSet();
146 Объявляет — const FString DefaultImportScriptPath = LocalizationConfigurationScript::GetImportTextConfigPath(Target, TOptional<FString>(CultureName));
147 Объявляет — const FString ImportScriptPath = FPaths::CreateTempFilename(*FPaths::GetPath(DefaultImportScriptPath), *FPaths::GetBaseFilename(DefaultImportScriptPath), *FPaths::GetExtension(DefaultImportScriptPath, true));
148 Вызывает LocalizationConfigurationScript::GenerateImportTextConfigFile(Target, TOptional<FString>(CultureName), FilePath).Write(ImportScriptPath)
149 Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(LOCTEXT("ImportTaskName", "Import Translations"), ImportScriptPath, ShouldUseProjectFile))
151 Объявляет — const FString ReportScriptPath = LocalizationConfigurationScript::GetWordCountReportConfigPath(Target);
152 Вызывает LocalizationConfigurationScript::GenerateWordCountReportConfigFile(Target).Write(ReportScriptPath)
153 Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(LOCTEXT("ReportTaskName", "Generate Reports"), ReportScriptPath, ShouldUseProjectFile))
155 Объявляет — FFormatNamedArguments Arguments;
156 Вызывает Arguments.Add(TEXT("CultureName"), FText::FromString(Culture->GetDisplayName()))
157 Вызывает Arguments.Add(TEXT("TargetName"), FText::FromString(Target->Settings.Name))
159 Объявляет — const FText WindowTitle = FText::Format(LOCTEXT("ImportCultureForTargetWindowTitle", "Import {CultureName} Translations for Target {TargetName}"), Arguments);
161 Объявляет — bool HasSucceeeded = ExecuteTasksAndBroadcastLocalizationTargetDataUpdated(ParentWindow, WindowTitle, Tasks, Target);
162 Вызывает IFileManager::Get().Delete(*ImportScriptPath)
163 Возвращает HasSucceeeded
```

<a id="sym-1055310"></a>

## LocalizationCommandletTasks::ExportTextForTargets

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 166 · function

```
bool LocalizationCommandletTasks::ExportTextForTargets(const TSharedRef<SWindow> & ParentWindow,const TArray<ULocalizationTarget * > & Targets,const TOptional<FString> DirectoryPath)
```

AST · строки 166–185

```
168 Объявляет — TArray<LocalizationCommandletExecution::FTask> Tasks;
170 Перебор — for (ULocalizationTarget* Target : Targets)
172   Объявляет — const bool ShouldUseProjectFile = !Target->IsMemberOfEngineTargetSet();
174   Объявляет — FFormatNamedArguments Arguments;
175   Вызывает Arguments.Add(TEXT("TargetName"), FText::FromString(Target->Settings.Name))
177   Объявляет — const FText ExportTaskName = FText::Format(LOCTEXT("ExportTaskNameFormat", "Export Translations for {TargetName}"), Arguments);
178   Объявляет — const FString ExportScriptPath = LocalizationConfigurationScript::GetExportTextConfigPath(Target, TOptional<FString>());
179   Объявляет — const TOptional<FString> DirectoryPathForTarget = DirectoryPath.IsSet() ? DirectoryPath.GetValue() / Target->Settings.Name : TOptional<FString>();
180   Вызывает LocalizationConfigurationScript::GenerateExportTextConfigFile(Target, TOptional<FString>(), DirectoryPathForTarget).WriteWithSCC(ExportScriptPath)
181   Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(ExportTaskName, ExportScriptPath, ShouldUseProjectFile))
184 Возвращает ExecuteTasksAndBroadcastLocalizationTargetsDataUpdated(ParentWindow, LOCTEXT("ExportForAllTargetsWindowTitle", "Export Translations for All Targets"), Tasks, Targets)
```

<a id="sym-1055311"></a>

## LocalizationCommandletTasks::ExportTextForTarget

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 187 · function

```
bool LocalizationCommandletTasks::ExportTextForTarget(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target,const TOptional<FString> DirectoryPath)
```

AST · строки 187–201

```
189 Объявляет — TArray<LocalizationCommandletExecution::FTask> Tasks;
190 Объявляет — const bool ShouldUseProjectFile = !Target->IsMemberOfEngineTargetSet();
192 Объявляет — const FString ExportScriptPath = LocalizationConfigurationScript::GetExportTextConfigPath(Target, TOptional<FString>());
193 Вызывает LocalizationConfigurationScript::GenerateExportTextConfigFile(Target, TOptional<FString>(), DirectoryPath).WriteWithSCC(ExportScriptPath)
194 Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(LOCTEXT("ExportTaskName", "Export Translations"), ExportScriptPath, ShouldUseProjectFile))
196 Объявляет — FFormatNamedArguments Arguments;
197 Вызывает Arguments.Add(TEXT("TargetName"), FText::FromString(Target->Settings.Name))
199 Объявляет — const FText WindowTitle = FText::Format(LOCTEXT("ExportForTargetWindowTitle", "Export Translations for Target {TargetName}"), Arguments);
200 Возвращает ExecuteTasksAndBroadcastLocalizationTargetDataUpdated(ParentWindow, WindowTitle, Tasks, Target)
```

<a id="sym-1055312"></a>

## LocalizationCommandletTasks::ExportTextForCulture

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 203 · function

```
bool LocalizationCommandletTasks::ExportTextForCulture(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target,const FString & CultureName,const TOptional<FString> FilePath)
```

AST · строки 203–228

```
205 Объявляет — FCulturePtr Culture = FInternationalization::Get().GetCulture(CultureName);
206 Если (!Culture.IsValid())
208   Возвращает false
211 Объявляет — TArray<LocalizationCommandletExecution::FTask> Tasks;
212 Объявляет — const bool ShouldUseProjectFile = !Target->IsMemberOfEngineTargetSet();
214 Объявляет — const FString DefaultExportScriptPath = LocalizationConfigurationScript::GetExportTextConfigPath(Target, TOptional<FString>(CultureName));
215 Объявляет — const FString ExportScriptPath = FPaths::CreateTempFilename(*FPaths::GetPath(DefaultExportScriptPath), *FPaths::GetBaseFilename(DefaultExportScriptPath), *FPaths::GetExtension(DefaultExportScriptPath, true));
216 Вызывает LocalizationConfigurationScript::GenerateExportTextConfigFile(Target, TOptional<FString>(CultureName), FilePath).Write(ExportScriptPath)
217 Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(LOCTEXT("ExportTaskName", "Export Translations"), ExportScriptPath, ShouldUseProjectFile))
219 Объявляет — FFormatNamedArguments Arguments;
220 Вызывает Arguments.Add(TEXT("CultureName"), FText::FromString(Culture->GetDisplayName()))
221 Вызывает Arguments.Add(TEXT("TargetName"), FText::FromString(Target->Settings.Name))
223 Объявляет — const FText WindowTitle = FText::Format(LOCTEXT("ExportCultureForTargetWindowTitle", "Export {CultureName} Translations for Target {TargetName}"), Arguments);
225 Объявляет — bool HasSucceeeded = ExecuteTasksAndBroadcastLocalizationTargetDataUpdated(ParentWindow, WindowTitle, Tasks, Target);
226 Вызывает IFileManager::Get().Delete(*ExportScriptPath)
227 Возвращает HasSucceeeded
```

<a id="sym-1055313"></a>

## LocalizationCommandletTasks::ImportDialogueScriptForTargets

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 230 · function

```
bool LocalizationCommandletTasks::ImportDialogueScriptForTargets(const TSharedRef<SWindow> & ParentWindow,const TArray<ULocalizationTarget * > & Targets,const TOptional<FString> DirectoryPath)
```

AST · строки 230–254

```
232 Объявляет — TArray<LocalizationCommandletExecution::FTask> Tasks;
234 Перебор — for (ULocalizationTarget* Target : Targets)
236   Объявляет — const bool ShouldUseProjectFile = !Target->IsMemberOfEngineTargetSet();
238   Объявляет — FFormatNamedArguments Arguments;
239   Вызывает Arguments.Add(TEXT("TargetName"), FText::FromString(Target->Settings.Name))
241   Объявляет — const FText ImportTaskName = FText::Format(LOCTEXT("ImportDialogueScriptsTaskNameFormat", "Import Dialogue Scripts for {TargetName}"), Arguments);
242   Объявляет — const FString ImportScriptPath = LocalizationConfigurationScript::GetImportDialogueScriptConfigPath(Target, TOptional<FString>());
243   Объявляет — const TOptional<FString> DirectoryPathForTarget = DirectoryPath.IsSet() ? DirectoryPath.GetValue() / Target->Settings.Name : TOptional<FString>();
244   Вызывает LocalizationConfigurationScript::GenerateImportDialogueScriptConfigFile(Target, TOptional<FString>(), DirectoryPathForTarget).WriteWithSCC(ImportScriptPath)
245   Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(ImportTaskName, ImportScriptPath, ShouldUseProjectFile))
247   Объявляет — const FText ReportTaskName = FText::Format(LOCTEXT("ReportTaskNameFormat", "Generate Reports for {TargetName}"), Arguments);
248   Объявляет — const FString ReportScriptPath = LocalizationConfigurationScript::GetWordCountReportConfigPath(Target);
249   Вызывает LocalizationConfigurationScript::GenerateWordCountReportConfigFile(Target).WriteWithSCC(ReportScriptPath)
250   Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(ReportTaskName, ReportScriptPath, ShouldUseProjectFile))
253 Возвращает ExecuteTasksAndBroadcastLocalizationTargetsDataUpdated(ParentWindow, LOCTEXT("ImportDialogueScriptsForAllTargetsWindowTitle", "Import Dialogue Scripts for All Targets"), Tasks, Targets)
```

<a id="sym-1055314"></a>

## LocalizationCommandletTasks::ImportDialogueScriptForTarget

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 256 · function

```
bool LocalizationCommandletTasks::ImportDialogueScriptForTarget(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target,const TOptional<FString> DirectoryPath)
```

AST · строки 256–274

```
258 Объявляет — TArray<LocalizationCommandletExecution::FTask> Tasks;
259 Объявляет — const bool ShouldUseProjectFile = !Target->IsMemberOfEngineTargetSet();
261 Объявляет — const FString ImportScriptPath = LocalizationConfigurationScript::GetImportDialogueScriptConfigPath(Target, TOptional<FString>());
262 Вызывает LocalizationConfigurationScript::GenerateImportDialogueScriptConfigFile(Target, TOptional<FString>(), DirectoryPath).WriteWithSCC(ImportScriptPath)
263 Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(LOCTEXT("ImportDialogueScriptsTaskName", "Import Dialogue Scripts"), ImportScriptPath, ShouldUseProjectFile))
265 Объявляет — const FString ReportScriptPath = LocalizationConfigurationScript::GetWordCountReportConfigPath(Target);
266 Вызывает LocalizationConfigurationScript::GenerateWordCountReportConfigFile(Target).WriteWithSCC(ReportScriptPath)
267 Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(LOCTEXT("ReportTaskName", "Generate Reports"), ReportScriptPath, ShouldUseProjectFile))
269 Объявляет — FFormatNamedArguments Arguments;
270 Вызывает Arguments.Add(TEXT("TargetName"), FText::FromString(Target->Settings.Name))
272 Объявляет — const FText WindowTitle = FText::Format(LOCTEXT("ImportDialogueScriptsForTargetWindowTitle", "Import Dialogue Scripts for Target {TargetName}"), Arguments);
273 Возвращает ExecuteTasksAndBroadcastLocalizationTargetDataUpdated(ParentWindow, WindowTitle, Tasks, Target)
```

<a id="sym-1055315"></a>

## LocalizationCommandletTasks::ImportDialogueScriptForCulture

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 276 · function

```
bool LocalizationCommandletTasks::ImportDialogueScriptForCulture(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target,const FString & CultureName,const TOptional<FString> FilePath)
```

AST · строки 276–305

```
278 Объявляет — FCulturePtr Culture = FInternationalization::Get().GetCulture(CultureName);
279 Если (!Culture.IsValid())
281   Возвращает false
284 Объявляет — TArray<LocalizationCommandletExecution::FTask> Tasks;
285 Объявляет — const bool ShouldUseProjectFile = !Target->IsMemberOfEngineTargetSet();
287 Объявляет — const FString DefaultImportScriptPath = LocalizationConfigurationScript::GetImportDialogueScriptConfigPath(Target, TOptional<FString>(CultureName));
288 Объявляет — const FString ImportScriptPath = FPaths::CreateTempFilename(*FPaths::GetPath(DefaultImportScriptPath), *FPaths::GetBaseFilename(DefaultImportScriptPath), *FPaths::GetExtension(DefaultImportScriptPath, true));
289 Вызывает LocalizationConfigurationScript::GenerateImportDialogueScriptConfigFile(Target, TOptional<FString>(CultureName), FilePath).Write(ImportScriptPath)
290 Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(LOCTEXT("ImportDialogueScriptsTaskName", "Import Dialogue Scripts"), ImportScriptPath, ShouldUseProjectFile))
292 Объявляет — const FString ReportScriptPath = LocalizationConfigurationScript::GetWordCountReportConfigPath(Target);
293 Вызывает LocalizationConfigurationScript::GenerateWordCountReportConfigFile(Target).Write(ReportScriptPath)
294 Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(LOCTEXT("ReportTaskName", "Generate Reports"), ReportScriptPath, ShouldUseProjectFile))
296 Объявляет — FFormatNamedArguments Arguments;
297 Вызывает Arguments.Add(TEXT("CultureName"), FText::FromString(Culture->GetDisplayName()))
298 Вызывает Arguments.Add(TEXT("TargetName"), FText::FromString(Target->Settings.Name))
300 Объявляет — const FText WindowTitle = FText::Format(LOCTEXT("ImportDialogueScriptsForCultureForTargetWindowTitle", "Import {CultureName} Dialogue Scripts for Target {TargetName}"), Arguments);
302 Объявляет — bool HasSucceeeded = ExecuteTasksAndBroadcastLocalizationTargetDataUpdated(ParentWindow, WindowTitle, Tasks, Target);
303 Вызывает IFileManager::Get().Delete(*ImportScriptPath)
304 Возвращает HasSucceeeded
```

<a id="sym-1055316"></a>

## LocalizationCommandletTasks::ExportDialogueScriptForTargets

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 307 · function

```
bool LocalizationCommandletTasks::ExportDialogueScriptForTargets(const TSharedRef<SWindow> & ParentWindow,const TArray<ULocalizationTarget * > & Targets,const TOptional<FString> DirectoryPath)
```

AST · строки 307–326

```
309 Объявляет — TArray<LocalizationCommandletExecution::FTask> Tasks;
311 Перебор — for (ULocalizationTarget* Target : Targets)
313   Объявляет — const bool ShouldUseProjectFile = !Target->IsMemberOfEngineTargetSet();
315   Объявляет — FFormatNamedArguments Arguments;
316   Вызывает Arguments.Add(TEXT("TargetName"), FText::FromString(Target->Settings.Name))
318   Объявляет — const FText ExportTaskName = FText::Format(LOCTEXT("ExportDialogueScriptsTaskNameFormat", "Export Dialogue Scripts for {TargetName}"), Arguments);
319   Объявляет — const FString ExportScriptPath = LocalizationConfigurationScript::GetExportDialogueScriptConfigPath(Target, TOptional<FString>());
320   Объявляет — const TOptional<FString> DirectoryPathForTarget = DirectoryPath.IsSet() ? DirectoryPath.GetValue() / Target->Settings.Name : TOptional<FString>();
321   Вызывает LocalizationConfigurationScript::GenerateExportDialogueScriptConfigFile(Target, TOptional<FString>(), DirectoryPathForTarget).WriteWithSCC(ExportScriptPath)
322   Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(ExportTaskName, ExportScriptPath, ShouldUseProjectFile))
325 Возвращает ExecuteTasksAndBroadcastLocalizationTargetsDataUpdated(ParentWindow, LOCTEXT("ExportDialogueScriptsForAllTargetsWindowTitle", "Export Dialogue Scripts for All Targets"), Tasks, Targets)
```

<a id="sym-1055317"></a>

## LocalizationCommandletTasks::ExportDialogueScriptForTarget

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 328 · function

```
bool LocalizationCommandletTasks::ExportDialogueScriptForTarget(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target,const TOptional<FString> DirectoryPath)
```

AST · строки 328–342

```
330 Объявляет — TArray<LocalizationCommandletExecution::FTask> Tasks;
331 Объявляет — const bool ShouldUseProjectFile = !Target->IsMemberOfEngineTargetSet();
333 Объявляет — const FString ExportScriptPath = LocalizationConfigurationScript::GetExportDialogueScriptConfigPath(Target, TOptional<FString>());
334 Вызывает LocalizationConfigurationScript::GenerateExportDialogueScriptConfigFile(Target, TOptional<FString>(), DirectoryPath).WriteWithSCC(ExportScriptPath)
335 Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(LOCTEXT("ExportDialogueScriptsTaskName", "Export Dialogue Scripts"), ExportScriptPath, ShouldUseProjectFile))
337 Объявляет — FFormatNamedArguments Arguments;
338 Вызывает Arguments.Add(TEXT("TargetName"), FText::FromString(Target->Settings.Name))
340 Объявляет — const FText WindowTitle = FText::Format(LOCTEXT("ExportDialogueScriptsForTargetWindowTitle", "Export Dialogue Scripts for Target {TargetName}"), Arguments);
341 Возвращает ExecuteTasksAndBroadcastLocalizationTargetDataUpdated(ParentWindow, WindowTitle, Tasks, Target)
```

<a id="sym-1055318"></a>

## LocalizationCommandletTasks::ExportDialogueScriptForCulture

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 344 · function

```
bool LocalizationCommandletTasks::ExportDialogueScriptForCulture(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target,const FString & CultureName,const TOptional<FString> FilePath)
```

AST · строки 344–369

```
346 Объявляет — FCulturePtr Culture = FInternationalization::Get().GetCulture(CultureName);
347 Если (!Culture.IsValid())
349   Возвращает false
352 Объявляет — TArray<LocalizationCommandletExecution::FTask> Tasks;
353 Объявляет — const bool ShouldUseProjectFile = !Target->IsMemberOfEngineTargetSet();
355 Объявляет — const FString DefaultExportScriptPath = LocalizationConfigurationScript::GetExportDialogueScriptConfigPath(Target, TOptional<FString>(CultureName));
356 Объявляет — const FString ExportScriptPath = FPaths::CreateTempFilename(*FPaths::GetPath(DefaultExportScriptPath), *FPaths::GetBaseFilename(DefaultExportScriptPath), *FPaths::GetExtension(DefaultExportScriptPath, true));
357 Вызывает LocalizationConfigurationScript::GenerateExportDialogueScriptConfigFile(Target, TOptional<FString>(CultureName), FilePath).Write(ExportScriptPath)
358 Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(LOCTEXT("ExportDialogueScriptsTaskName", "Export Dialogue Scripts"), ExportScriptPath, ShouldUseProjectFile))
360 Объявляет — FFormatNamedArguments Arguments;
361 Вызывает Arguments.Add(TEXT("CultureName"), FText::FromString(Culture->GetDisplayName()))
362 Вызывает Arguments.Add(TEXT("TargetName"), FText::FromString(Target->Settings.Name))
364 Объявляет — const FText WindowTitle = FText::Format(LOCTEXT("ExportDialogueScriptsForCultureForTargetWindowTitle", "Export {CultureName} Dialogue Scripts for Target {TargetName}"), Arguments);
366 Объявляет — bool HasSucceeeded = ExecuteTasksAndBroadcastLocalizationTargetDataUpdated(ParentWindow, WindowTitle, Tasks, Target);
367 Вызывает IFileManager::Get().Delete(*ExportScriptPath)
368 Возвращает HasSucceeeded
```

<a id="sym-1055319"></a>

## LocalizationCommandletTasks::ImportDialogueForTargets

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 371 · function

```
bool LocalizationCommandletTasks::ImportDialogueForTargets(const TSharedRef<SWindow> & ParentWindow,const TArray<ULocalizationTarget * > & Targets)
```

AST · строки 371–389

```
373 Объявляет — TArray<LocalizationCommandletExecution::FTask> Tasks;
375 Перебор — for (ULocalizationTarget* Target : Targets)
377   Объявляет — const bool ShouldUseProjectFile = !Target->IsMemberOfEngineTargetSet();
379   Объявляет — FFormatNamedArguments Arguments;
380   Вызывает Arguments.Add(TEXT("TargetName"), FText::FromString(Target->Settings.Name))
382   Объявляет — const FText ImportDialogueTaskName = FText::Format(LOCTEXT("ImportDialogueTaskNameFormat", "Import Dialogue for {TargetName}"), Arguments);
383   Объявляет — const FString ImportDialogueScriptPath = LocalizationConfigurationScript::GetImportDialogueConfigPath(Target);
384   Вызывает LocalizationConfigurationScript::GenerateImportDialogueConfigFile(Target).WriteWithSCC(ImportDialogueScriptPath)
385   Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(ImportDialogueTaskName, ImportDialogueScriptPath, ShouldUseProjectFile))
388 Возвращает ExecuteTasksAndBroadcastLocalizationTargetsDataUpdated(ParentWindow, LOCTEXT("ImportDialogueForAllTargetsWindowTitle", "Import Dialogue for All Targets"), Tasks, Targets)
```

<a id="sym-1055320"></a>

## LocalizationCommandletTasks::ImportDialogueForTarget

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 391 · function

```
bool LocalizationCommandletTasks::ImportDialogueForTarget(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target)
```

AST · строки 391–405

```
393 Объявляет — TArray<LocalizationCommandletExecution::FTask> Tasks;
394 Объявляет — const bool ShouldUseProjectFile = !Target->IsMemberOfEngineTargetSet();
396 Объявляет — const FString ImportDialogueScriptPath = LocalizationConfigurationScript::GetImportDialogueConfigPath(Target);
397 Вызывает LocalizationConfigurationScript::GenerateImportDialogueConfigFile(Target).WriteWithSCC(ImportDialogueScriptPath)
398 Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(LOCTEXT("ImportDialogueTaskName", "Import Dialogue"), ImportDialogueScriptPath, ShouldUseProjectFile))
400 Объявляет — FFormatNamedArguments Arguments;
401 Вызывает Arguments.Add(TEXT("TargetName"), FText::FromString(Target->Settings.Name))
403 Объявляет — const FText WindowTitle = FText::Format(LOCTEXT("ImportDialogueForTargetWindowTitle", "Import Dialogue for Target {TargetName}"), Arguments);
404 Возвращает ExecuteTasksAndBroadcastLocalizationTargetDataUpdated(ParentWindow, WindowTitle, Tasks, Target)
```

<a id="sym-1055321"></a>

## LocalizationCommandletTasks::ImportDialogueForCulture

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 407 · function

```
bool LocalizationCommandletTasks::ImportDialogueForCulture(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target,const FString & CultureName)
```

AST · строки 407–432

```
409 Объявляет — FCulturePtr Culture = FInternationalization::Get().GetCulture(CultureName);
410 Если (!Culture.IsValid())
412   Возвращает false
415 Объявляет — TArray<LocalizationCommandletExecution::FTask> Tasks;
416 Объявляет — const bool ShouldUseProjectFile = !Target->IsMemberOfEngineTargetSet();
418 Объявляет — const FString DefaultImportDialogueScriptPath = LocalizationConfigurationScript::GetImportDialogueConfigPath(Target, TOptional<FString>(CultureName));
419 Объявляет — const FString ImportDialogueScriptPath = FPaths::CreateTempFilename(*FPaths::GetPath(DefaultImportDialogueScriptPath), *FPaths::GetBaseFilename(DefaultImportDialogueScriptPath), *FPaths::GetExtension(DefaultImportDialogueScriptPath, true));
420 Вызывает LocalizationConfigurationScript::GenerateImportDialogueConfigFile(Target, TOptional<FString>(CultureName)).Write(ImportDialogueScriptPath)
421 Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(LOCTEXT("ImportDialogueTaskName", "Import Dialogue"), ImportDialogueScriptPath, ShouldUseProjectFile))
423 Объявляет — FFormatNamedArguments Arguments;
424 Вызывает Arguments.Add(TEXT("CultureName"), FText::FromString(Culture->GetDisplayName()))
425 Вызывает Arguments.Add(TEXT("TargetName"), FText::FromString(Target->Settings.Name))
427 Объявляет — const FText WindowTitle = FText::Format(LOCTEXT("ImportCultureDialogueForTargetWindowTitle", "Import {CultureName} Dialogue for Target {TargetName}"), Arguments);
429 Объявляет — bool HasSucceeeded = ExecuteTasksAndBroadcastLocalizationTargetDataUpdated(ParentWindow, WindowTitle, Tasks, Target);
430 Вызывает IFileManager::Get().Delete(*ImportDialogueScriptPath)
431 Возвращает HasSucceeeded
```

<a id="sym-1055322"></a>

## LocalizationCommandletTasks::GenerateWordCountReportsForTargets

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 434 · function

```
bool LocalizationCommandletTasks::GenerateWordCountReportsForTargets(const TSharedRef<SWindow> & ParentWindow,const TArray<ULocalizationTarget * > & Targets)
```

AST · строки 434–452

```
436 Объявляет — TArray<LocalizationCommandletExecution::FTask> Tasks;
438 Перебор — for (ULocalizationTarget* Target : Targets)
440   Объявляет — const bool ShouldUseProjectFile = !Target->IsMemberOfEngineTargetSet();
442   Объявляет — FFormatNamedArguments Arguments;
443   Вызывает Arguments.Add(TEXT("TargetName"), FText::FromString(Target->Settings.Name))
445   Объявляет — const FText ReportTaskName = FText::Format(LOCTEXT("WordCountReportTaskNameFormat", "Generate Word Count Report for {TargetName}"), Arguments);
446   Объявляет — const FString ReportScriptPath = LocalizationConfigurationScript::GetWordCountReportConfigPath(Target);
447   Вызывает LocalizationConfigurationScript::GenerateWordCountReportConfigFile(Target).WriteWithSCC(ReportScriptPath)
448   Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(ReportTaskName, ReportScriptPath, ShouldUseProjectFile))
451 Возвращает ExecuteTasksAndBroadcastLocalizationTargetsDataUpdated(ParentWindow, LOCTEXT("GenerateReportsForAllTargetsWindowTitle", "Generate Word Count Reports for All Targets"), Tasks, Targets)
```

<a id="sym-1055323"></a>

## LocalizationCommandletTasks::GenerateWordCountReportForTarget

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 454 · function

```
bool LocalizationCommandletTasks::GenerateWordCountReportForTarget(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target)
```

AST · строки 454–468

```
456 Объявляет — TArray<LocalizationCommandletExecution::FTask> Tasks;
457 Объявляет — const bool ShouldUseProjectFile = !Target->IsMemberOfEngineTargetSet();
459 Объявляет — const FString ReportScriptPath = LocalizationConfigurationScript::GetWordCountReportConfigPath(Target);
460 Вызывает LocalizationConfigurationScript::GenerateWordCountReportConfigFile(Target).WriteWithSCC(ReportScriptPath)
461 Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(LOCTEXT("WordCountReportTaskName_NoTarget", "Generate Word Count Report"), ReportScriptPath, ShouldUseProjectFile))
463 Объявляет — FFormatNamedArguments Arguments;
464 Вызывает Arguments.Add(TEXT("TargetName"), FText::FromString(Target->Settings.Name))
466 Объявляет — const FText WindowTitle = FText::Format(LOCTEXT("GenerateReportForTargetWindowTitle", "Generate Word Count Report for Target {TargetName}"), Arguments);
467 Возвращает ExecuteTasksAndBroadcastLocalizationTargetDataUpdated(ParentWindow, WindowTitle, Tasks, Target)
```

<a id="sym-1055324"></a>

## LocalizationCommandletTasks::CompileTextForTargets

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 470 · function

```
bool LocalizationCommandletTasks::CompileTextForTargets(const TSharedRef<SWindow> & ParentWindow,const TArray<ULocalizationTarget * > & Targets)
```

AST · строки 470–488

```
472 Объявляет — TArray<LocalizationCommandletExecution::FTask> Tasks;
474 Перебор — for (ULocalizationTarget* Target : Targets)
476   Объявляет — const bool ShouldUseProjectFile = !Target->IsMemberOfEngineTargetSet();
478   Объявляет — FFormatNamedArguments Arguments;
479   Вызывает Arguments.Add(TEXT("TargetName"), FText::FromString(Target->Settings.Name))
481   Объявляет — const FText CompileTaskName = FText::Format(LOCTEXT("CompileTaskNameFormat", "Compile Translations for {TargetName}"), Arguments);
482   Объявляет — const FString CompileScriptPath = LocalizationConfigurationScript::GetCompileTextConfigPath(Target);
483   Вызывает LocalizationConfigurationScript::GenerateCompileTextConfigFile(Target).WriteWithSCC(CompileScriptPath)
484   Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(CompileTaskName, CompileScriptPath, ShouldUseProjectFile))
487 Возвращает ExecuteTasksAndBroadcastLocalizationTargetsDataUpdated(ParentWindow, LOCTEXT("GenerateLocResForAllTargetsWindowTitle", "Compile Translations for All Targets"), Tasks, Targets)
```

<a id="sym-1055325"></a>

## LocalizationCommandletTasks::CompileTextForTarget

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 490 · function

```
bool LocalizationCommandletTasks::CompileTextForTarget(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target)
```

AST · строки 490–504

```
492 Объявляет — TArray<LocalizationCommandletExecution::FTask> Tasks;
493 Объявляет — const bool ShouldUseProjectFile = !Target->IsMemberOfEngineTargetSet();
495 Объявляет — const FString CompileScriptPath = LocalizationConfigurationScript::GetCompileTextConfigPath(Target);
496 Вызывает LocalizationConfigurationScript::GenerateCompileTextConfigFile(Target).WriteWithSCC(CompileScriptPath)
497 Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(LOCTEXT("CompileTaskName", "Compile Translations"), CompileScriptPath, ShouldUseProjectFile))
499 Объявляет — FFormatNamedArguments Arguments;
500 Вызывает Arguments.Add(TEXT("TargetName"), FText::FromString(Target->Settings.Name))
502 Объявляет — const FText WindowTitle = FText::Format(LOCTEXT("GenerateLocResForTargetWindowTitle", "Compile Translations for Target {TargetName}"), Arguments);
503 Возвращает ExecuteTasksAndBroadcastLocalizationTargetDataUpdated(ParentWindow, WindowTitle, Tasks, Target)
```

<a id="sym-1055326"></a>

## LocalizationCommandletTasks::CompileTextForCulture

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 506 · function

```
bool LocalizationCommandletTasks::CompileTextForCulture(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target,const FString & CultureName)
```

AST · строки 506–531

```
508 Объявляет — FCulturePtr Culture = FInternationalization::Get().GetCulture(CultureName);
509 Если (!Culture.IsValid())
511   Возвращает false
514 Объявляет — TArray<LocalizationCommandletExecution::FTask> Tasks;
515 Объявляет — const bool ShouldUseProjectFile = !Target->IsMemberOfEngineTargetSet();
517 Объявляет — const FString DefaultCompileScriptPath = LocalizationConfigurationScript::GetCompileTextConfigPath(Target, TOptional<FString>(CultureName));
518 Объявляет — const FString CompileScriptPath = FPaths::CreateTempFilename(*FPaths::GetPath(DefaultCompileScriptPath), *FPaths::GetBaseFilename(DefaultCompileScriptPath), *FPaths::GetExtension(DefaultCompileScriptPath, true));
519 Вызывает LocalizationConfigurationScript::GenerateCompileTextConfigFile(Target, TOptional<FString>(CultureName)).Write(CompileScriptPath)
520 Вызывает Tasks.Add(LocalizationCommandletExecution::FTask(LOCTEXT("CompileTaskName", "Compile Translations"), CompileScriptPath, ShouldUseProjectFile))
522 Объявляет — FFormatNamedArguments Arguments;
523 Вызывает Arguments.Add(TEXT("CultureName"), FText::FromString(Culture->GetDisplayName()))
524 Вызывает Arguments.Add(TEXT("TargetName"), FText::FromString(Target->Settings.Name))
526 Объявляет — const FText WindowTitle = FText::Format(LOCTEXT("CompileCultureForTargetWindowTitle", "Compile {CultureName} Translations for Target {TargetName}"), Arguments);
528 Объявляет — bool HasSucceeeded = ExecuteTasksAndBroadcastLocalizationTargetDataUpdated(ParentWindow, WindowTitle, Tasks, Target);
529 Вызывает IFileManager::Get().Delete(*CompileScriptPath)
530 Возвращает HasSucceeeded
```

<a id="sym-1055327"></a>

## LocalizationCommandletTasks::ReportLoadedAudioAssets

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 533 · function

```
bool LocalizationCommandletTasks::ReportLoadedAudioAssets(const TArray<ULocalizationTarget * > & Targets,const TOptional<FString> & CultureName)
```

AST · строки 533–656

```
535 Объявляет — TSet<FString> LoadedDialogueWaveAssets;
536 Объявляет — TSet<FString> LoadedSoundWaveAssets;
538 Перебор — for (const ULocalizationTarget* Target : Targets)
540   Объявляет — const FString RootAssetPath = Target->IsMemberOfEngineTargetSet() ? TEXT("/Engine") : TEXT("/Game");
542   Объявляет — TArray<FString> CulturesToTest;
544   Если (CultureName.IsSet())
546     Вызывает CulturesToTest.Add(CultureName.GetValue())
548   Иначе
550     Вызывает CulturesToTest.Reserve(Target->Settings.SupportedCulturesStatistics.Num())
551     Перебор — for (const FCultureStatistics& CultureData : Target->Settings.SupportedCulturesStatistics)
553       Вызывает CulturesToTest.Add(CultureData.CultureName)
558   Объявляет — TArray<FString> DialogueWavePathsToTest;
559   Объявляет — TArray<FString> SoundWavePathsToTest;
561   Объявляет — const FString NativeCulture = Target->Settings.SupportedCulturesStatistics.IsValidIndex(Target->Settings.NativeCultureIndex) ? Target->Settings.SupportedCulturesStatistics[Target->Settings.NativeCultureIndex].CultureName : FString();
562   Объявляет — const bool bImportNativeAsSource = Target->Settings.ImportDialogueSettings.bImportNativeAsSource && !NativeCulture.IsEmpty();
563   Если (bImportNativeAsSource)
565     Вызывает DialogueWavePathsToTest.Add(RootAssetPath)
566     Вызывает SoundWavePathsToTest.Add(RootAssetPath / Target->Settings.ImportDialogueSettings.ImportedDialogueFolder)
569   Перебор — for (const FString& Culture : CulturesToTest)
571     Если (bImportNativeAsSource && Culture == NativeCulture)
573       Переходит к следующей итерации — continue;
577     Вызывает DialogueWavePathsToTest.Add(RootAssetPath / TEXT("L10N") / Culture)
578     Вызывает SoundWavePathsToTest.Add(RootAssetPath / TEXT("L10N") / Culture / Target->Settings.ImportDialogueSettings.ImportedDialogueFolder)
579     Если (const FString VerseIdentifier = FCulture::CultureNameToVerseIdentifier(Culture); VerseIdentifier != Culture)
582       Вызывает DialogueWavePathsToTest.Add(RootAssetPath / TEXT("L10N") / VerseIdentifier)
583       Вызывает SoundWavePathsToTest.Add(RootAssetPath / TEXT("L10N") / VerseIdentifier / Target->Settings.ImportDialogueSettings.ImportedDialogueFolder)
588   Вызывает ForEachObjectOfClass(UDialogueWave::StaticClass(), [&](UObject* InObject) { const FString ObjectPath = InObject->GetPathName(); auto FindAssetPathPredicate = [&](const FString& InAssetPath) -> bool { return ObjectPath.StartsWith(InAssetPath, ESearchCase::IgnoreCase); }; if (DialogueWavePathsToTest.ContainsByPredicate(FindAssetPathPredicate)) { LoadedDialogueWaveAssets.Add(ObjectPath); } })
603   Вызывает ForEachObjectOfClass(USoundWave::StaticClass(), [&](UObject* InObject) { const FString ObjectPath = InObject->GetPathName(); auto FindAssetPathPredicate = [&](const FString& InAssetPath) -> bool { return ObjectPath.StartsWith(InAssetPath, ESearchCase::IgnoreCase); }; if (SoundWavePathsToTest.ContainsByPredicate(FindAssetPathPredicate)) { LoadedSoundWaveAssets.Add(ObjectPath); } })
619 Если (LoadedDialogueWaveAssets.Num() > 0 || LoadedSoundWaveAssets.Num() > 0)
621   Объявляет — FTextBuilder MsgBuilder;
622   Вызывает MsgBuilder.AppendLine(LOCTEXT("Warning_LoadedAudioAssetsMsg", "The following audio assets have been loaded by the editor and may cause the dialogue import to fail as their files will be read-only."))
623   Вызывает MsgBuilder.AppendLine(FText::GetEmpty())
624   Вызывает MsgBuilder.AppendLine(LOCTEXT("Warning_LoadedAudioAssetsMsg_Continue", "Do you want to continue?"))
626   Если (LoadedDialogueWaveAssets.Num() > 0)
628     Вызывает MsgBuilder.AppendLine(FText::GetEmpty())
629     Вызывает MsgBuilder.AppendLine(LOCTEXT("Warning_LoadedAudioAssetsMsg_DialogueWaves", "Dialogue Waves:"))
631     Вызывает MsgBuilder.Indent()
632     Перебор — for (const FString& LoadedDialogueWaveAsset : LoadedDialogueWaveAssets)
634       Вызывает MsgBuilder.AppendLine(LoadedDialogueWaveAsset)
636     Вызывает MsgBuilder.Unindent()
639   Если (LoadedSoundWaveAssets.Num() > 0)
641     Вызывает MsgBuilder.AppendLine(FText::GetEmpty())
642     Вызывает MsgBuilder.AppendLine(LOCTEXT("Warning_LoadedAudioAssetsMsg_SoundWaves", "Sound Waves:"))
644     Вызывает MsgBuilder.Indent()
645     Перебор — for (const FString& LoadedSoundWaveAsset : LoadedSoundWaveAssets)
647       Вызывает MsgBuilder.AppendLine(LoadedSoundWaveAsset)
649     Вызывает MsgBuilder.Unindent()
652   Возвращает FMessageDialog::Open(EAppMsgType::YesNo, MsgBuilder.ToText(), LOCTEXT("Warning_LoadedAudioAssetsTitle", "Warning - Loaded Audio Assets")) == EAppReturnType::Yes
655 Возвращает true
```

<a id="sym-1055328"></a>

## LocalizationCommandletTasks::ReportLoadedAudioAssets::__anon6b9760590102

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 589 · function

```
LocalizationCommandletTasks::ReportLoadedAudioAssets::__anon6b9760590102(UObject* InObject)
```

Лямбда AST · строки 589–601

```
588 Захват лямбды — [&]
590 Объявляет — const FString ObjectPath = InObject->GetPathName();
592 Объявляет — auto FindAssetPathPredicate = [&](const FString& InAssetPath) -> bool { return ObjectPath.StartsWith(InAssetPath, ESearchCase::IgnoreCase); };
597 Если (DialogueWavePathsToTest.ContainsByPredicate(FindAssetPathPredicate))
599   Вызывает LoadedDialogueWaveAssets.Add(ObjectPath)
```

<a id="sym-1055329"></a>

## LocalizationCommandletTasks::ReportLoadedAudioAssets::__anon6b9760590102::__anon6b9760590202

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 593 · function

```
bool LocalizationCommandletTasks::ReportLoadedAudioAssets::__anon6b9760590102::__anon6b9760590202(const FString& InAssetPath)
```

Лямбда AST · строки 593–595

```
592 Захват лямбды — [&]
594 Возвращает ObjectPath.StartsWith(InAssetPath, ESearchCase::IgnoreCase)
```

<a id="sym-1055330"></a>

## LocalizationCommandletTasks::ReportLoadedAudioAssets::__anon6b9760590302

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 604 · function

```
LocalizationCommandletTasks::ReportLoadedAudioAssets::__anon6b9760590302(UObject* InObject)
```

Лямбда AST · строки 604–616

```
603 Захват лямбды — [&]
605 Объявляет — const FString ObjectPath = InObject->GetPathName();
607 Объявляет — auto FindAssetPathPredicate = [&](const FString& InAssetPath) -> bool { return ObjectPath.StartsWith(InAssetPath, ESearchCase::IgnoreCase); };
612 Если (SoundWavePathsToTest.ContainsByPredicate(FindAssetPathPredicate))
614   Вызывает LoadedSoundWaveAssets.Add(ObjectPath)
```

<a id="sym-1055331"></a>

## LocalizationCommandletTasks::ReportLoadedAudioAssets::__anon6b9760590302::__anon6b9760590402

Source/Editor/LocalizationCommandletExecution/Private/LocalizationCommandletTasks.cpp, строка 608 · function

```
bool LocalizationCommandletTasks::ReportLoadedAudioAssets::__anon6b9760590302::__anon6b9760590402(const FString& InAssetPath)
```

Лямбда AST · строки 608–610

```
607 Захват лямбды — [&]
609 Возвращает ObjectPath.StartsWith(InAssetPath, ESearchCase::IgnoreCase)
```

<a id="sym-1055332"></a>

## LocalizationCommandletExecution::FTask::FTask

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletExecution.h, строка 15 · function

```
LocalizationCommandletExecution::FTask::FTask()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1055333"></a>

## LocalizationCommandletExecution::FTask::FTask

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletExecution.h, строка 17 · function

```
LocalizationCommandletExecution::FTask::FTask(const FText & InName,const FString & InScriptPath,const bool InShouldUseProjectFile)
```

AST · строки 17–21

```
18 Инициализирует — : Name(InName) , ScriptPath(InScriptPath) , ShouldUseProjectFile(InShouldUseProjectFile)
21 Пустое тело функции.
```

<a id="sym-1055334"></a>

## LocalizationCommandletExecution::Execute

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletExecution.h, строка 28 · prototype

```
bool LocalizationCommandletExecution::Execute(const TSharedRef<SWindow> & ParentWindow,const FText & Title,const TArray<FTask> & Tasks)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055298)

<a id="sym-1055335"></a>

## FLocalizationCommandletProcess::Execute

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletExecution.h, строка 34 · prototype

```
UE_API TSharedPtr<FLocalizationCommandletProcess> FLocalizationCommandletProcess::Execute(const FString & ConfigFilePath,const bool UseProjectFile=true)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055299)

<a id="sym-1055336"></a>

## FLocalizationCommandletProcess::FLocalizationCommandletProcess

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletExecution.h, строка 37 · function

```
FLocalizationCommandletProcess::FLocalizationCommandletProcess(void * const InReadPipe,void * const InWritePipe,const FProcHandle InProcessHandle,const FString & InProcessArguments)
```

AST · строки 37–43

```
38 Инициализирует — : ReadPipe(InReadPipe) , WritePipe(InWritePipe) , ProcessHandle(InProcessHandle) , ProcessArguments(InProcessArguments)
42 Пустое тело функции.
```

<a id="sym-1055337"></a>

## FLocalizationCommandletProcess::~FLocalizationCommandletProcess

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletExecution.h, строка 46 · prototype

```
UE_API FLocalizationCommandletProcess::~FLocalizationCommandletProcess()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055300)

<a id="sym-1055338"></a>

## FLocalizationCommandletProcess::GetReadPipe

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletExecution.h, строка 48 · function

```
void * FLocalizationCommandletProcess::GetReadPipe() const
```

AST · строки 48–51

```
50 Возвращает ReadPipe
```

<a id="sym-1055339"></a>

## FLocalizationCommandletProcess::GetHandle

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletExecution.h, строка 53 · function

```
FProcHandle & FLocalizationCommandletProcess::GetHandle()
```

Границы Ctags · строки 53–56

```
55 Возвращает ProcessHandle
```

<a id="sym-1055340"></a>

## FLocalizationCommandletProcess::GetProcessArguments

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletExecution.h, строка 58 · function

```
const FString & FLocalizationCommandletProcess::GetProcessArguments() const
```

Границы Ctags · строки 58–61

```
60 Возвращает ProcessArguments
```

<a id="sym-1055341"></a>

## LocalizationCommandletTasks::GatherTextForTargets

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletTasks.h, строка 11 · prototype

```
bool LocalizationCommandletTasks::GatherTextForTargets(const TSharedRef<SWindow> & ParentWindow,const TArray<ULocalizationTarget * > & Targets)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055305)

<a id="sym-1055342"></a>

## LocalizationCommandletTasks::GatherTextForTarget

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletTasks.h, строка 12 · prototype

```
bool LocalizationCommandletTasks::GatherTextForTarget(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055306)

<a id="sym-1055343"></a>

## LocalizationCommandletTasks::ImportTextForTargets

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletTasks.h, строка 14 · prototype

```
bool LocalizationCommandletTasks::ImportTextForTargets(const TSharedRef<SWindow> & ParentWindow,const TArray<ULocalizationTarget * > & Targets,const TOptional<FString> DirectoryPath=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-1056.md#sym-1055307)

<a id="sym-1055344"></a>

## LocalizationCommandletTasks::ImportTextForTarget

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletTasks.h, строка 15 · prototype

```
bool LocalizationCommandletTasks::ImportTextForTarget(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target,const TOptional<FString> DirectoryPath=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-1056.md#sym-1055308)

<a id="sym-1055345"></a>

## LocalizationCommandletTasks::ImportTextForCulture

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletTasks.h, строка 16 · prototype

```
bool LocalizationCommandletTasks::ImportTextForCulture(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target,const FString & CultureName,const TOptional<FString> FilePath=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-1056.md#sym-1055309)

<a id="sym-1055346"></a>

## LocalizationCommandletTasks::ExportTextForTargets

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletTasks.h, строка 18 · prototype

```
bool LocalizationCommandletTasks::ExportTextForTargets(const TSharedRef<SWindow> & ParentWindow,const TArray<ULocalizationTarget * > & Targets,const TOptional<FString> DirectoryPath=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-1056.md#sym-1055310)

<a id="sym-1055347"></a>

## LocalizationCommandletTasks::ExportTextForTarget

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletTasks.h, строка 19 · prototype

```
bool LocalizationCommandletTasks::ExportTextForTarget(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target,const TOptional<FString> DirectoryPath=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-1056.md#sym-1055311)

<a id="sym-1055348"></a>

## LocalizationCommandletTasks::ExportTextForCulture

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletTasks.h, строка 20 · prototype

```
bool LocalizationCommandletTasks::ExportTextForCulture(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target,const FString & CultureName,const TOptional<FString> FilePath=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-1056.md#sym-1055312)

<a id="sym-1055349"></a>

## LocalizationCommandletTasks::ImportDialogueScriptForTargets

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletTasks.h, строка 22 · prototype

```
bool LocalizationCommandletTasks::ImportDialogueScriptForTargets(const TSharedRef<SWindow> & ParentWindow,const TArray<ULocalizationTarget * > & Targets,const TOptional<FString> DirectoryPath=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-1056.md#sym-1055313)

<a id="sym-1055350"></a>

## LocalizationCommandletTasks::ImportDialogueScriptForTarget

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletTasks.h, строка 23 · prototype

```
bool LocalizationCommandletTasks::ImportDialogueScriptForTarget(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target,const TOptional<FString> DirectoryPath=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-1056.md#sym-1055314)

<a id="sym-1055351"></a>

## LocalizationCommandletTasks::ImportDialogueScriptForCulture

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletTasks.h, строка 24 · prototype

```
bool LocalizationCommandletTasks::ImportDialogueScriptForCulture(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target,const FString & CultureName,const TOptional<FString> FilePath=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-1056.md#sym-1055315)

<a id="sym-1055352"></a>

## LocalizationCommandletTasks::ExportDialogueScriptForTargets

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletTasks.h, строка 26 · prototype

```
bool LocalizationCommandletTasks::ExportDialogueScriptForTargets(const TSharedRef<SWindow> & ParentWindow,const TArray<ULocalizationTarget * > & Targets,const TOptional<FString> DirectoryPath=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-1056.md#sym-1055316)

<a id="sym-1055353"></a>

## LocalizationCommandletTasks::ExportDialogueScriptForTarget

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletTasks.h, строка 27 · prototype

```
bool LocalizationCommandletTasks::ExportDialogueScriptForTarget(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target,const TOptional<FString> DirectoryPath=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-1056.md#sym-1055317)

<a id="sym-1055354"></a>

## LocalizationCommandletTasks::ExportDialogueScriptForCulture

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletTasks.h, строка 28 · prototype

```
bool LocalizationCommandletTasks::ExportDialogueScriptForCulture(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target,const FString & CultureName,const TOptional<FString> FilePath=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-1056.md#sym-1055318)

<a id="sym-1055355"></a>

## LocalizationCommandletTasks::ImportDialogueForTargets

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletTasks.h, строка 30 · prototype

```
bool LocalizationCommandletTasks::ImportDialogueForTargets(const TSharedRef<SWindow> & ParentWindow,const TArray<ULocalizationTarget * > & Targets)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055319)

<a id="sym-1055356"></a>

## LocalizationCommandletTasks::ImportDialogueForTarget

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletTasks.h, строка 31 · prototype

```
bool LocalizationCommandletTasks::ImportDialogueForTarget(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055320)

<a id="sym-1055357"></a>

## LocalizationCommandletTasks::ImportDialogueForCulture

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletTasks.h, строка 32 · prototype

```
bool LocalizationCommandletTasks::ImportDialogueForCulture(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target,const FString & CultureName)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055321)

<a id="sym-1055358"></a>

## LocalizationCommandletTasks::GenerateWordCountReportsForTargets

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletTasks.h, строка 34 · prototype

```
bool LocalizationCommandletTasks::GenerateWordCountReportsForTargets(const TSharedRef<SWindow> & ParentWindow,const TArray<ULocalizationTarget * > & Targets)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055322)

<a id="sym-1055359"></a>

## LocalizationCommandletTasks::GenerateWordCountReportForTarget

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletTasks.h, строка 35 · prototype

```
bool LocalizationCommandletTasks::GenerateWordCountReportForTarget(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055323)

<a id="sym-1055360"></a>

## LocalizationCommandletTasks::CompileTextForTargets

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletTasks.h, строка 37 · prototype

```
bool LocalizationCommandletTasks::CompileTextForTargets(const TSharedRef<SWindow> & ParentWindow,const TArray<ULocalizationTarget * > & Targets)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055324)

<a id="sym-1055361"></a>

## LocalizationCommandletTasks::CompileTextForTarget

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletTasks.h, строка 38 · prototype

```
bool LocalizationCommandletTasks::CompileTextForTarget(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055325)

<a id="sym-1055362"></a>

## LocalizationCommandletTasks::CompileTextForCulture

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletTasks.h, строка 39 · prototype

```
bool LocalizationCommandletTasks::CompileTextForCulture(const TSharedRef<SWindow> & ParentWindow,ULocalizationTarget * const Target,const FString & CultureName)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055326)

<a id="sym-1055363"></a>

## LocalizationCommandletTasks::ReportLoadedAudioAssets

Source/Editor/LocalizationCommandletExecution/Public/LocalizationCommandletTasks.h, строка 41 · prototype

```
bool LocalizationCommandletTasks::ReportLoadedAudioAssets(const TArray<ULocalizationTarget * > & Targets,const TOptional<FString> & CultureName=TOptional<FString> ())
```

[Разбор связанной реализации](symbols-1056.md#sym-1055327)

<a id="sym-1055364"></a>

## __anone26171550111::SGatherTextConfigurationErrorHint::SLATE_BEGIN_ARGS

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 67 · function

```
__anone26171550111::SGatherTextConfigurationErrorHint::SLATE_BEGIN_ARGS(SGatherTextConfigurationErrorHint)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1055365"></a>

## __anone26171550111::SGatherTextConfigurationErrorHint::Construct

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 72 · prototype

```
void __anone26171550111::SGatherTextConfigurationErrorHint::Construct(const FArguments & Arguments)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055367)

<a id="sym-1055366"></a>

## __anone26171550111::SGatherTextConfigurationErrorHint::Tick

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 73 · prototype

```
void __anone26171550111::SGatherTextConfigurationErrorHint::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055368)

<a id="sym-1055367"></a>

## __anone26171550111::SGatherTextConfigurationErrorHint::Construct

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 80 · function

```
void __anone26171550111::SGatherTextConfigurationErrorHint::Construct(const FArguments & Arguments)
```

AST · строки 80–88

```
82 Записывает в ErrorText значение Arguments._ErrorText
84 Операция — ChildSlot [ SAssignNew(ErrorHint, SErrorHint) ]
```

<a id="sym-1055368"></a>

## __anone26171550111::SGatherTextConfigurationErrorHint::Tick

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 90 · function

```
void __anone26171550111::SGatherTextConfigurationErrorHint::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 90–98

```
92 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
94 Если (ErrorText.IsSet() && ErrorHint.IsValid())
96   Вызывает ErrorHint->SetError(ErrorText.Get())
```

<a id="sym-1055369"></a>

## __anone26171550211::SGatherTextPathPicker::SLATE_BEGIN_ARGS

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 105 · function

```
__anone26171550211::SGatherTextPathPicker::SLATE_BEGIN_ARGS(SGatherTextPathPicker)
```

AST · строки 105–108

```
106 Инициализирует — : _Font() , _ShouldCoercePathAsWildcardPattern(false)
108 Пустое тело функции.
```

<a id="sym-1055370"></a>

## __anone26171550211::SGatherTextPathPicker::Construct

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 114 · prototype

```
void __anone26171550211::SGatherTextPathPicker::Construct(const FArguments & Args,const TSharedRef<IPropertyHandle> & InPathRootPropertyHandle,const TSharedRef<IPropertyHandle> & InPathStringPropertyHandle)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055376)

<a id="sym-1055371"></a>

## __anone26171550211::SGatherTextPathPicker::PathPickerOnClicked

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 117 · prototype

```
FReply __anone26171550211::SGatherTextPathPicker::PathPickerOnClicked()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055377)

<a id="sym-1055372"></a>

## __anone26171550211::SGatherTextPathPicker::GetLocalizationTarget

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 118 · prototype

```
ULocalizationTarget * __anone26171550211::SGatherTextPathPicker::GetLocalizationTarget() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055378)

<a id="sym-1055373"></a>

## __anone26171550211::SGatherTextPathPicker::GetPathRoot

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 119 · prototype

```
ELocalizationGatherPathRoot __anone26171550211::SGatherTextPathPicker::GetPathRoot() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055379)

<a id="sym-1055374"></a>

## __anone26171550211::SGatherTextPathPicker::GetResolvedPathRoot

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 120 · prototype

```
FString __anone26171550211::SGatherTextPathPicker::GetResolvedPathRoot() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055380)

<a id="sym-1055375"></a>

## __anone26171550211::SGatherTextPathPicker::GetResolvedPathRootDisplayName

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 121 · prototype

```
FText __anone26171550211::SGatherTextPathPicker::GetResolvedPathRootDisplayName() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055381)

<a id="sym-1055376"></a>

## __anone26171550211::SGatherTextPathPicker::Construct

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 129 · function

```
void __anone26171550211::SGatherTextPathPicker::Construct(const FArguments & Args,const TSharedRef<IPropertyHandle> & InPathRootPropertyHandle,const TSharedRef<IPropertyHandle> & InPathStringPropertyHandle)
```

AST · строки 129–191

```
131 Записывает в PathRootPropertyHandle значение InPathRootPropertyHandle
132 Записывает в PathStringPropertyHandle значение InPathStringPropertyHandle
133 Записывает в ShouldCoercePathAsWildcardPattern значение Args._ShouldCoercePathAsWildcardPattern
135 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ PathRootPropertyHandle.IsValid() && PathRootPropertyHandle->IsValidHandle() ? PathRootPropertyHandle->CreatePropertyValueWidget() : SNullWidget::NullWidget ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SNew(STextBlock) .Font(Args._Font) .Text(LOCTEXT("Colon", ":")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SNew(STextBlock) .Font(Args._Font) .Text(this, &SGatherTextPathPicker::GetResolvedPathRootDisplayName) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .MinDesiredWidth(125.0f) [ PathStringPropertyHandle.IsValid() && PathStringPropertyHandle->IsValidHandle() ? PathStringPropertyHandle->CreatePropertyValueWidget() : SNullWidget::NullWidget ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "HoverHintOnly" ) .ToolTipText( LOCTEXT( "PatchPickerToolTipText", "Choose a directory.") ) .OnClicked(this, &SGatherTextPathPicker::PathPickerOnClicked) .ContentPadding( 2.0f ) .ForegroundColor( FSlateColor::UseForeground() ) .IsFocusable( false ) [ SNew( SImage ) .Image( FAppStyle::GetBrush("LocalizationTargetEditor.DirectoryPicker") ) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] ]
```

<a id="sym-1055377"></a>

## __anone26171550211::SGatherTextPathPicker::PathPickerOnClicked

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 193 · function

```
FReply __anone26171550211::SGatherTextPathPicker::PathPickerOnClicked()
```

AST · строки 193–241

```
195 Если (!PathStringPropertyHandle.IsValid() || !PathStringPropertyHandle->IsValidHandle())
197   Возвращает FReply::Handled()
200 Объявляет — IDesktopPlatform* const DesktopPlatform = FDesktopPlatformModule::Get();
201 Вызывает check(DesktopPlatform)
203 Объявляет — const FString DesiredRootPath = FPaths::ConvertRelativePathToFull(GetResolvedPathRoot());
205 Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
206 Объявляет — const TSharedPtr<FGenericWindow> ParentGenericWindow = ParentWindow.IsValid() ? ParentWindow->GetNativeWindow() : nullptr;
207 Объявляет — const void* ParentWindowHandle = ParentGenericWindow.IsValid() ? ParentGenericWindow->GetOSWindowHandle() : nullptr;
208 Объявляет — const FText DialogTitle = LOCTEXT("SelectSearchDirectoryDialogTitle", "Select Directory Containing Text Files");
210 Объявляет — FString CurrentPath;
211 Вызывает PathStringPropertyHandle->GetValue(CurrentPath)
212 Если (FPaths::IsRelative(CurrentPath))
214   Записывает в CurrentPath значение FPaths::Combine(*DesiredRootPath, *CurrentPath)
215   Объявляет — int32 WildcardStarIndex;
216   Вызывает CurrentPath.FindLastChar(TEXT('*'), WildcardStarIndex)
217   Если (WildcardStarIndex != INDEX_NONE)
219     Вызывает CurrentPath.LeftInline(WildcardStarIndex, EAllowShrinking::No)
223 Объявляет — const FString DefaultPath = CurrentPath.IsEmpty() ? DesiredRootPath : CurrentPath;
225 Объявляет — FString NewPath = DefaultPath;
226 Если (DesktopPlatform->OpenDirectoryDialog(ParentWindowHandle, DialogTitle.ToString(), DefaultPath, NewPath))
228   Вызывает FPaths::MakePathRelativeTo(NewPath, *DesiredRootPath)
230   Если (ShouldCoercePathAsWildcardPattern)
232     Если (!NewPath.Contains(TEXT("*")))
234       Записывает в NewPath значение FPaths::Combine(*NewPath, TEXT("*"))
237   Вызывает PathStringPropertyHandle->SetValue(NewPath)
240 Возвращает FReply::Handled()
```

<a id="sym-1055378"></a>

## __anone26171550211::SGatherTextPathPicker::GetLocalizationTarget

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 243 · function

```
ULocalizationTarget * __anone26171550211::SGatherTextPathPicker::GetLocalizationTarget() const
```

AST · строки 243–253

```
245 Если (!PathStringPropertyHandle.IsValid() || !PathStringPropertyHandle->IsValidHandle())
247   Возвращает nullptr
250 Объявляет — TArray<UObject*> OuterObjects;
251 Вызывает PathStringPropertyHandle->GetOuterObjects(OuterObjects)
252 Возвращает CastChecked<ULocalizationTarget>(OuterObjects.Top())
```

<a id="sym-1055379"></a>

## __anone26171550211::SGatherTextPathPicker::GetPathRoot

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 255 · function

```
ELocalizationGatherPathRoot __anone26171550211::SGatherTextPathPicker::GetPathRoot() const
```

AST · строки 255–267

```
257 Если (!PathRootPropertyHandle.IsValid() || !PathRootPropertyHandle->IsValidHandle())
259   Возвращает ELocalizationGatherPathRoot::Auto
262 Объявляет — TArray<const void*> RawData;
263 Вызывает PathRootPropertyHandle->AccessRawData(RawData)
264 Возвращает RawData.Top() ? *(ELocalizationGatherPathRoot*)RawData.Top() : ELocalizationGatherPathRoot::Auto
```

<a id="sym-1055380"></a>

## __anone26171550211::SGatherTextPathPicker::GetResolvedPathRoot

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 269 · function

```
FString __anone26171550211::SGatherTextPathPicker::GetResolvedPathRoot() const
```

AST · строки 269–273

```
271 Объявляет — ULocalizationTarget* LocalizationTarget = GetLocalizationTarget();
272 Возвращает FLocalizationGatherPathRootUtil::GetResolvedPathRoot(GetPathRoot(), LocalizationTarget && LocalizationTarget->IsMemberOfEngineTargetSet())
```

<a id="sym-1055381"></a>

## __anone26171550211::SGatherTextPathPicker::GetResolvedPathRootDisplayName

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 275 · function

```
FText __anone26171550211::SGatherTextPathPicker::GetResolvedPathRootDisplayName() const
```

AST · строки 275–279

```
277 Объявляет — ULocalizationTarget* LocalizationTarget = GetLocalizationTarget();
278 Возвращает FLocalizationGatherPathRootUtil::GetResolvedPathRootDisplayName(GetPathRoot(), LocalizationTarget && LocalizationTarget->IsMemberOfEngineTargetSet())
```

<a id="sym-1055382"></a>

## FGatherTextSearchDirectoryStructCustomization::CustomizeStructHeader

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 282 · function

```
void FGatherTextSearchDirectoryStructCustomization::CustomizeStructHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IStructCustomizationUtils & StructCustomizationUtils)
```

AST · строки 282–334

```
284 Объявляет — const TSharedPtr<IPropertyHandle> PathRootPropertyHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGatherTextSearchDirectory, PathRoot));
285 Объявляет — const TSharedPtr<IPropertyHandle> PathStringPropertyHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGatherTextSearchDirectory, Path));
287 Объявляет — const auto& GetErrorText = [StructPropertyHandle]() -> FText { if (StructPropertyHandle->IsValidHandle()) { TArray<const void*> RawData; StructPropertyHandle->AccessRawData(RawData); if (const FGatherTextSearchDirectory* Struct = (reinterpret_cast<const FGatherTextSearchDirectory*>(RawData.Top()))) { TArray<UObject*> OuterObjects; StructPropertyHandle->GetOuterObjects(OuterObjects); ULocalizationTarget* const LocalizationTarget = Cast<ULocalizationTarget>(OuterObjects.Top()); if (LocalizationTarget) { FText Error; if (!Struct->Validate(LocalizationTarget->IsMemberOfEngineTargetSet(), Error)) { return Error; } } } } return FText::GetEmpty(); };
312 Операция — HeaderRow .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ StructPropertyHandle->CreatePropertyNameWidget() ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SGatherTextConfigurationErrorHint) .ErrorText_Lambda(GetErrorText) ] ] .ValueContent() .MaxDesiredWidth(TOptional<float>()) [ SNew(SGatherTextPathPicker, PathRootPropertyHandle.ToSharedRef(), PathStringPropertyHandle.ToSharedRef()) .Font(StructCustomizationUtils.GetRegularFont()) ]
```

<a id="sym-1055383"></a>

## FGatherTextSearchDirectoryStructCustomization::CustomizeStructHeader::__anone26171550302

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 288 · function

```
FText FGatherTextSearchDirectoryStructCustomization::CustomizeStructHeader::__anone26171550302()
```

Лямбда AST · строки 288–310

```
287 Захват лямбды — [StructPropertyHandle]
289 Если (StructPropertyHandle->IsValidHandle())
291   Объявляет — TArray<const void*> RawData;
292   Вызывает StructPropertyHandle->AccessRawData(RawData)
293   Если (const FGatherTextSearchDirectory* Struct = (reinterpret_cast<const FGatherTextSearchDirectory*>(RawData.Top())))
295     Объявляет — TArray<UObject*> OuterObjects;
296     Вызывает StructPropertyHandle->GetOuterObjects(OuterObjects)
297     Объявляет — ULocalizationTarget* const LocalizationTarget = Cast<ULocalizationTarget>(OuterObjects.Top());
298     Если (LocalizationTarget)
300       Объявляет — FText Error;
301       Если (!Struct->Validate(LocalizationTarget->IsMemberOfEngineTargetSet(), Error))
303         Возвращает Error
309 Возвращает FText::GetEmpty()
```

<a id="sym-1055384"></a>

## FGatherTextIncludePathStructCustomization::CustomizeStructHeader

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 336 · function

```
void FGatherTextIncludePathStructCustomization::CustomizeStructHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IStructCustomizationUtils & StructCustomizationUtils)
```

AST · строки 336–388

```
338 Объявляет — const TSharedPtr<IPropertyHandle> PathRootPropertyHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGatherTextIncludePath, PathRoot));
339 Объявляет — const TSharedPtr<IPropertyHandle> PatternPropertyHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGatherTextIncludePath, Pattern));
341 Объявляет — const auto& GetErrorText = [StructPropertyHandle]() -> FText { if (StructPropertyHandle->IsValidHandle()) { TArray<const void*> RawData; StructPropertyHandle->AccessRawData(RawData); const FGatherTextIncludePath& Struct = *(reinterpret_cast<const FGatherTextIncludePath*>(RawData.Top())); TArray<UObject*> OuterObjects; StructPropertyHandle->GetOuterObjects(OuterObjects); ULocalizationTarget* const LocalizationTarget = Cast<ULocalizationTarget>(OuterObjects.Top()); if (LocalizationTarget) { FText Error; if (!Struct.Validate(LocalizationTarget->IsMemberOfEngineTargetSet(), Error)) { return Error; } } } return FText::GetEmpty(); };
365 Операция — HeaderRow .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ StructPropertyHandle->CreatePropertyNameWidget() ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SGatherTextConfigurationErrorHint) .ErrorText_Lambda(GetErrorText) ] ] .ValueContent() .MaxDesiredWidth(TOptional<float>()) [ SNew(SGatherTextPathPicker, PathRootPropertyHandle.ToSharedRef(), PatternPropertyHandle.ToSharedRef()) .Font(StructCustomizationUtils.GetRegularFont()) .ShouldCoercePathAsWildcardPattern(true) ]
```

<a id="sym-1055385"></a>

## FGatherTextIncludePathStructCustomization::CustomizeStructHeader::__anone26171550402

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 342 · function

```
FText FGatherTextIncludePathStructCustomization::CustomizeStructHeader::__anone26171550402()
```

Лямбда AST · строки 342–363

```
341 Захват лямбды — [StructPropertyHandle]
343 Если (StructPropertyHandle->IsValidHandle())
345   Объявляет — TArray<const void*> RawData;
346   Вызывает StructPropertyHandle->AccessRawData(RawData)
347   Объявляет — const FGatherTextIncludePath& Struct = *(reinterpret_cast<const FGatherTextIncludePath*>(RawData.Top()));
349   Объявляет — TArray<UObject*> OuterObjects;
350   Вызывает StructPropertyHandle->GetOuterObjects(OuterObjects)
351   Объявляет — ULocalizationTarget* const LocalizationTarget = Cast<ULocalizationTarget>(OuterObjects.Top());
352   Если (LocalizationTarget)
354     Объявляет — FText Error;
355     Если (!Struct.Validate(LocalizationTarget->IsMemberOfEngineTargetSet(), Error))
357       Возвращает Error
362 Возвращает FText::GetEmpty()
```

<a id="sym-1055386"></a>

## FGatherTextExcludePathStructCustomization::CustomizeStructHeader

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 390 · function

```
void FGatherTextExcludePathStructCustomization::CustomizeStructHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IStructCustomizationUtils & StructCustomizationUtils)
```

AST · строки 390–442

```
392 Объявляет — const TSharedPtr<IPropertyHandle> PathRootPropertyHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGatherTextExcludePath, PathRoot));
393 Объявляет — const TSharedPtr<IPropertyHandle> PatternPropertyHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGatherTextExcludePath, Pattern));
395 Объявляет — const auto& GetErrorText = [StructPropertyHandle]() -> FText { if (StructPropertyHandle->IsValidHandle()) { TArray<const void*> RawData; StructPropertyHandle->AccessRawData(RawData); const FGatherTextExcludePath& Struct = *(reinterpret_cast<const FGatherTextExcludePath*>(RawData.Top())); TArray<UObject*> OuterObjects; StructPropertyHandle->GetOuterObjects(OuterObjects); ULocalizationTarget* const LocalizationTarget = Cast<ULocalizationTarget>(OuterObjects.Top()); if (LocalizationTarget) { FText Error; if (!Struct.Validate(LocalizationTarget->IsMemberOfEngineTargetSet(), Error)) { return Error; } } } return FText::GetEmpty(); };
419 Операция — HeaderRow .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ StructPropertyHandle->CreatePropertyNameWidget() ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SGatherTextConfigurationErrorHint) .ErrorText_Lambda(GetErrorText) ] ] .ValueContent() .MaxDesiredWidth(TOptional<float>()) [ SNew(SGatherTextPathPicker, PathRootPropertyHandle.ToSharedRef(), PatternPropertyHandle.ToSharedRef()) .Font(StructCustomizationUtils.GetRegularFont()) .ShouldCoercePathAsWildcardPattern(true) ]
```

<a id="sym-1055387"></a>

## FGatherTextExcludePathStructCustomization::CustomizeStructHeader::__anone26171550502

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 396 · function

```
FText FGatherTextExcludePathStructCustomization::CustomizeStructHeader::__anone26171550502()
```

Лямбда AST · строки 396–417

```
395 Захват лямбды — [StructPropertyHandle]
397 Если (StructPropertyHandle->IsValidHandle())
399   Объявляет — TArray<const void*> RawData;
400   Вызывает StructPropertyHandle->AccessRawData(RawData)
401   Объявляет — const FGatherTextExcludePath& Struct = *(reinterpret_cast<const FGatherTextExcludePath*>(RawData.Top()));
403   Объявляет — TArray<UObject*> OuterObjects;
404   Вызывает StructPropertyHandle->GetOuterObjects(OuterObjects)
405   Объявляет — ULocalizationTarget* const LocalizationTarget = Cast<ULocalizationTarget>(OuterObjects.Top());
406   Если (LocalizationTarget)
408     Объявляет — FText Error;
409     Если (!Struct.Validate(LocalizationTarget->IsMemberOfEngineTargetSet(), Error))
411       Возвращает Error
416 Возвращает FText::GetEmpty()
```

<a id="sym-1055388"></a>

## FGatherTextFileExtensionStructCustomization::CustomizeStructHeader

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 444 · function

```
void FGatherTextFileExtensionStructCustomization::CustomizeStructHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IStructCustomizationUtils & StructCustomizationUtils)
```

AST · строки 444–506

```
446 Объявляет — const TSharedPtr<IPropertyHandle> PatternPropertyHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGatherTextFileExtension, Pattern));
448 Объявляет — const auto& GetErrorText = [StructPropertyHandle]() -> FText { if (StructPropertyHandle->IsValidHandle()) { TArray<const void*> RawData; StructPropertyHandle->AccessRawData(RawData); const FGatherTextFileExtension& Struct = *(reinterpret_cast<const FGatherTextFileExtension*>(RawData.Top())); TArray<UObject*> OuterObjects; StructPropertyHandle->GetOuterObjects(OuterObjects); ULocalizationTarget* const LocalizationTarget = Cast<ULocalizationTarget>(OuterObjects.Top()); if (LocalizationTarget) { FText Error; if (!Struct.Validate(LocalizationTarget->IsMemberOfEngineTargetSet(), Error)) { return Error; } } } return FText::GetEmpty(); };
472 Операция — HeaderRow .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ StructPropertyHandle->CreatePropertyNameWidget() ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SGatherTextConfigurationErrorHint) .ErrorText_Lambda(GetErrorText) ] ] .ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SNew(STextBlock) .Text(FText::FromString(TEXT("*."))) ] +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ PatternPropertyHandle.IsValid() && PatternPropertyHandle->IsValidHandle() ? PatternPropertyHandle->CreatePropertyValueWidget() : SNullWidget::NullWidget ] ]
```

<a id="sym-1055389"></a>

## FGatherTextFileExtensionStructCustomization::CustomizeStructHeader::__anone26171550602

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 449 · function

```
FText FGatherTextFileExtensionStructCustomization::CustomizeStructHeader::__anone26171550602()
```

Лямбда AST · строки 449–470

```
448 Захват лямбды — [StructPropertyHandle]
450 Если (StructPropertyHandle->IsValidHandle())
452   Объявляет — TArray<const void*> RawData;
453   Вызывает StructPropertyHandle->AccessRawData(RawData)
454   Объявляет — const FGatherTextFileExtension& Struct = *(reinterpret_cast<const FGatherTextFileExtension*>(RawData.Top()));
456   Объявляет — TArray<UObject*> OuterObjects;
457   Вызывает StructPropertyHandle->GetOuterObjects(OuterObjects)
458   Объявляет — ULocalizationTarget* const LocalizationTarget = Cast<ULocalizationTarget>(OuterObjects.Top());
459   Если (LocalizationTarget)
461     Объявляет — FText Error;
462     Если (!Struct.Validate(LocalizationTarget->IsMemberOfEngineTargetSet(), Error))
464       Возвращает Error
469 Возвращает FText::GetEmpty()
```

<a id="sym-1055390"></a>

## __anone26171550711::SConfigurationValidity::SLATE_BEGIN_ARGS

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 512 · function

```
__anone26171550711::SConfigurationValidity::SLATE_BEGIN_ARGS(SConfigurationValidity)
```

AST · строки 512–512

```
512 Пустое тело функции.
```

<a id="sym-1055391"></a>

## __anone26171550711::SConfigurationValidity::Construct

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 517 · prototype

```
void __anone26171550711::SConfigurationValidity::Construct(const FArguments & Arguments)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055393)

<a id="sym-1055392"></a>

## __anone26171550711::SConfigurationValidity::GetImageBrush

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 520 · prototype

```
const FSlateBrush * __anone26171550711::SConfigurationValidity::GetImageBrush() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055395)

<a id="sym-1055393"></a>

## __anone26171550711::SConfigurationValidity::Construct

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 526 · function

```
void __anone26171550711::SConfigurationValidity::Construct(const FArguments & Arguments)
```

AST · строки 526–548

```
528 Записывает в ConfigurationError значение Arguments._ConfigurationError
530 Объявляет — const auto& GetToolTipText = [this]() -> FText { FText ToolTipText = ConfigurationError.Get(FText::GetEmpty()); if (ToolTipText.IsEmpty()) { ToolTipText = LOCTEXT("ValidGatherConfigurationToolTip", "Configuration settings are valid."); } return ToolTipText; };
540 Операция — ChildSlot .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &SConfigurationValidity::GetImageBrush) .ToolTipText_Lambda(GetToolTipText) ]
```

<a id="sym-1055394"></a>

## __anone26171550711::SConfigurationValidity::Construct::__anone26171550802

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 531 · function

```
FText __anone26171550711::SConfigurationValidity::Construct::__anone26171550802()
```

Лямбда AST · строки 531–538

```
530 Захват лямбды — [this]
532 Объявляет — FText ToolTipText = ConfigurationError.Get(FText::GetEmpty());
533 Если (ToolTipText.IsEmpty())
535   Записывает в ToolTipText значение LOCTEXT("ValidGatherConfigurationToolTip", "Configuration settings are valid.")
537 Возвращает ToolTipText
```

<a id="sym-1055395"></a>

## __anone26171550711::SConfigurationValidity::GetImageBrush

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 550 · function

```
const FSlateBrush * __anone26171550711::SConfigurationValidity::GetImageBrush() const
```

AST · строки 550–553

```
552 Возвращает ConfigurationError.Get(FText::GetEmpty()).IsEmpty() ? FAppStyle::GetBrush("LocalizationTargetEditor.GatherSettingsIcon_Valid") : FAppStyle::GetBrush("LocalizationTargetEditor.GatherSettingsIcon_Warning")
```

<a id="sym-1055396"></a>

## FGatherTextFromTextFilesConfigurationStructCustomization::CustomizeStructHeader

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 556 · function

```
void FGatherTextFromTextFilesConfigurationStructCustomization::CustomizeStructHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IStructCustomizationUtils & StructCustomizationUtils)
```

AST · строки 556–629

```
558 Объявляет — const TSharedPtr<IPropertyHandle> IsEnabledPropertyHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGatherTextFromTextFilesConfiguration, IsEnabled));
559 Если (IsEnabledPropertyHandle.IsValid() && IsEnabledPropertyHandle->IsValidHandle())
561   Вызывает IsEnabledPropertyHandle->MarkHiddenByCustomization()
564 Объявляет — const auto& GetConfigurationError = [StructPropertyHandle]() -> FText { TArray<const void*> RawData; StructPropertyHandle->AccessRawData(RawData); const FGatherTextFromTextFilesConfiguration& Struct = *(reinterpret_cast<const FGatherTextFromTextFilesConfiguration*>(RawData.Top())); TArray<UObject*> OuterObjects; StructPropertyHandle->GetOuterObjects(OuterObjects); ULocalizationTarget* const LocalizationTarget = Cast<ULocalizationTarget>(OuterObjects.Top()); if (LocalizationTarget) { FText Error; if (!Struct.Validate(LocalizationTarget->IsMemberOfEngineTargetSet(), Error)) { return Error; } } return FText::GetEmpty(); };
585 Объявляет — const auto& GetValidityWidgetVisibility = [IsEnabledPropertyHandle]() -> EVisibility { bool Value = false; if (IsEnabledPropertyHandle.IsValid() && IsEnabledPropertyHandle->IsValidHandle()) { IsEnabledPropertyHandle->GetValue(Value); } return Value ? EVisibility::Visible : EVisibility::Hidden; };
595 Операция — HeaderRow .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ IsEnabledPropertyHandle.IsValid() && IsEnabledPropertyHandle->IsValidHandle() ? IsEnabledPropertyHandle->CreatePropertyValueWidget() : SNullWidget::NullWidget ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ StructPropertyHandle->CreatePropertyNameWidget() ] ] .ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ StructPropertyHandle->CreatePropertyValueWidget() ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SConfigurationValidity) .Visibility_Lambda(GetValidityWidgetVisibility) .ConfigurationError_Lambda(GetConfigurationError) ] ]
```

<a id="sym-1055397"></a>

## FGatherTextFromTextFilesConfigurationStructCustomization::CustomizeStructHeader::__anone26171550902

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 565 · function

```
FText FGatherTextFromTextFilesConfigurationStructCustomization::CustomizeStructHeader::__anone26171550902()
```

Лямбда AST · строки 565–583

```
564 Захват лямбды — [StructPropertyHandle]
566 Объявляет — TArray<const void*> RawData;
567 Вызывает StructPropertyHandle->AccessRawData(RawData)
568 Объявляет — const FGatherTextFromTextFilesConfiguration& Struct = *(reinterpret_cast<const FGatherTextFromTextFilesConfiguration*>(RawData.Top()));
570 Объявляет — TArray<UObject*> OuterObjects;
571 Вызывает StructPropertyHandle->GetOuterObjects(OuterObjects)
572 Объявляет — ULocalizationTarget* const LocalizationTarget = Cast<ULocalizationTarget>(OuterObjects.Top());
573 Если (LocalizationTarget)
575   Объявляет — FText Error;
576   Если (!Struct.Validate(LocalizationTarget->IsMemberOfEngineTargetSet(), Error))
578     Возвращает Error
582 Возвращает FText::GetEmpty()
```

<a id="sym-1055398"></a>

## FGatherTextFromTextFilesConfigurationStructCustomization::CustomizeStructHeader::__anone26171550a02

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 586 · function

```
EVisibility FGatherTextFromTextFilesConfigurationStructCustomization::CustomizeStructHeader::__anone26171550a02()
```

Лямбда AST · строки 586–593

```
585 Захват лямбды — [IsEnabledPropertyHandle]
587 Объявляет — bool Value = false;
588 Если (IsEnabledPropertyHandle.IsValid() && IsEnabledPropertyHandle->IsValidHandle())
590   Вызывает IsEnabledPropertyHandle->GetValue(Value)
592 Возвращает Value ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1055399"></a>

## FGatherTextFromTextFilesConfigurationStructCustomization::CustomizeStructChildren

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 631 · function

```
void FGatherTextFromTextFilesConfigurationStructCustomization::CustomizeStructChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IStructCustomizationUtils & StructCustomizationUtils)
```

AST · строки 631–644

```
633 Объявляет — uint32 ChildCount;
634 Вызывает StructPropertyHandle->GetNumChildren(ChildCount)
636 Цикл — for (uint32 i = 0; i < ChildCount; ++i)
638   Объявляет — const TSharedPtr<IPropertyHandle> ChildPropertyHandle = StructPropertyHandle->GetChildHandle(i);
639   Если (!ChildPropertyHandle->IsCustomized())
641     Вызывает ChildBuilder.AddProperty(ChildPropertyHandle.ToSharedRef())
```

<a id="sym-1055400"></a>

## FGatherTextFromPackagesConfigurationStructCustomization::CustomizeStructHeader

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 646 · function

```
void FGatherTextFromPackagesConfigurationStructCustomization::CustomizeStructHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IStructCustomizationUtils & StructCustomizationUtils)
```

AST · строки 646–719

```
648 Объявляет — const TSharedPtr<IPropertyHandle> IsEnabledPropertyHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGatherTextFromPackagesConfiguration, IsEnabled));
649 Если (IsEnabledPropertyHandle.IsValid() && IsEnabledPropertyHandle->IsValidHandle())
651   Вызывает IsEnabledPropertyHandle->MarkHiddenByCustomization()
654 Объявляет — const auto& GetConfigurationError = [StructPropertyHandle]() -> FText { TArray<const void*> RawData; StructPropertyHandle->AccessRawData(RawData); const FGatherTextFromPackagesConfiguration& Struct = *(reinterpret_cast<const FGatherTextFromPackagesConfiguration*>(RawData.Top())); TArray<UObject*> OuterObjects; StructPropertyHandle->GetOuterObjects(OuterObjects); ULocalizationTarget* const LocalizationTarget = Cast<ULocalizationTarget>(OuterObjects.Top()); if (LocalizationTarget) { FText Error; if (!Struct.Validate(LocalizationTarget->IsMemberOfEngineTargetSet(), Error)) { return Error; } } return FText::GetEmpty(); };
675 Объявляет — const auto& GetValidityWidgetVisibility = [IsEnabledPropertyHandle]() -> EVisibility { bool Value = false; if (IsEnabledPropertyHandle.IsValid() && IsEnabledPropertyHandle->IsValidHandle()) { IsEnabledPropertyHandle->GetValue(Value); } return Value ? EVisibility::Visible : EVisibility::Hidden; };
685 Операция — HeaderRow .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ IsEnabledPropertyHandle.IsValid() && IsEnabledPropertyHandle->IsValidHandle() ? IsEnabledPropertyHandle->CreatePropertyValueWidget() : SNullWidget::NullWidget ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ StructPropertyHandle->CreatePropertyNameWidget() ] ] .ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ StructPropertyHandle->CreatePropertyValueWidget() ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SConfigurationValidity) .Visibility_Lambda(GetValidityWidgetVisibility) .ConfigurationError_Lambda(GetConfigurationError) ] ]
```

<a id="sym-1055401"></a>

## FGatherTextFromPackagesConfigurationStructCustomization::CustomizeStructHeader::__anone26171550b02

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 655 · function

```
FText FGatherTextFromPackagesConfigurationStructCustomization::CustomizeStructHeader::__anone26171550b02()
```

Лямбда AST · строки 655–673

```
654 Захват лямбды — [StructPropertyHandle]
656 Объявляет — TArray<const void*> RawData;
657 Вызывает StructPropertyHandle->AccessRawData(RawData)
658 Объявляет — const FGatherTextFromPackagesConfiguration& Struct = *(reinterpret_cast<const FGatherTextFromPackagesConfiguration*>(RawData.Top()));
660 Объявляет — TArray<UObject*> OuterObjects;
661 Вызывает StructPropertyHandle->GetOuterObjects(OuterObjects)
662 Объявляет — ULocalizationTarget* const LocalizationTarget = Cast<ULocalizationTarget>(OuterObjects.Top());
663 Если (LocalizationTarget)
665   Объявляет — FText Error;
666   Если (!Struct.Validate(LocalizationTarget->IsMemberOfEngineTargetSet(), Error))
668     Возвращает Error
672 Возвращает FText::GetEmpty()
```

<a id="sym-1055402"></a>

## FGatherTextFromPackagesConfigurationStructCustomization::CustomizeStructHeader::__anone26171550c02

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 676 · function

```
EVisibility FGatherTextFromPackagesConfigurationStructCustomization::CustomizeStructHeader::__anone26171550c02()
```

Лямбда AST · строки 676–683

```
675 Захват лямбды — [IsEnabledPropertyHandle]
677 Объявляет — bool Value = false;
678 Если (IsEnabledPropertyHandle.IsValid() && IsEnabledPropertyHandle->IsValidHandle())
680   Вызывает IsEnabledPropertyHandle->GetValue(Value)
682 Возвращает Value ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1055403"></a>

## FGatherTextFromPackagesConfigurationStructCustomization::CustomizeStructChildren

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 721 · function

```
void FGatherTextFromPackagesConfigurationStructCustomization::CustomizeStructChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IStructCustomizationUtils & StructCustomizationUtils)
```

AST · строки 721–734

```
723 Объявляет — uint32 ChildCount;
724 Вызывает StructPropertyHandle->GetNumChildren(ChildCount)
726 Цикл — for (uint32 i = 0; i < ChildCount; ++i)
728   Объявляет — const TSharedPtr<IPropertyHandle> ChildPropertyHandle = StructPropertyHandle->GetChildHandle(i);
729   Если (!ChildPropertyHandle->IsCustomized())
731     Вызывает ChildBuilder.AddProperty(ChildPropertyHandle.ToSharedRef())
```

<a id="sym-1055404"></a>

## __anone26171550d11::SMetaDataTextKeyPatternWidget::SLATE_BEGIN_ARGS

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 740 · function

```
__anone26171550d11::SMetaDataTextKeyPatternWidget::SLATE_BEGIN_ARGS(SMetaDataTextKeyPatternWidget)
```

AST · строки 740–740

```
740 Пустое тело функции.
```

<a id="sym-1055405"></a>

## __anone26171550d11::SMetaDataTextKeyPatternWidget::Construct

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 744 · prototype

```
void __anone26171550d11::SMetaDataTextKeyPatternWidget::Construct(const FArguments & Args,const TSharedRef<IPropertyHandle> & PatternPropertyHandle)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055409)

<a id="sym-1055406"></a>

## __anone26171550d11::SMetaDataTextKeyPatternWidget::GetText

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 747 · prototype

```
FText __anone26171550d11::SMetaDataTextKeyPatternWidget::GetText() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055412)

<a id="sym-1055407"></a>

## __anone26171550d11::SMetaDataTextKeyPatternWidget::OnTextCommitted

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 748 · prototype

```
void __anone26171550d11::SMetaDataTextKeyPatternWidget::OnTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055413)

<a id="sym-1055408"></a>

## __anone26171550d11::SMetaDataTextKeyPatternWidget::OnPlaceHolderSelected

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 749 · prototype

```
void __anone26171550d11::SMetaDataTextKeyPatternWidget::OnPlaceHolderSelected(TSharedPtr<FString> PlaceHolderString,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055414)

<a id="sym-1055409"></a>

## __anone26171550d11::SMetaDataTextKeyPatternWidget::Construct

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 758 · function

```
void __anone26171550d11::SMetaDataTextKeyPatternWidget::Construct(const FArguments & Args,const TSharedRef<IPropertyHandle> & InPatternPropertyHandle)
```

AST · строки 758–817

```
760 Записывает в PatternPropertyHandle значение InPatternPropertyHandle
762 Перебор — for(const FString& PossiblePlaceHolder : FMetaDataTextKeyPattern::GetPossiblePlaceHolders())
764   Вызывает PossiblePlaceHoldersListItemsSource.Add( MakeShareable(new FString(PossiblePlaceHolder)) )
767 Объявляет — const auto& OnGenerateRow = [](TSharedPtr<FString> PlaceHolderString, const TSharedRef<STableViewBase>& Table) -> TSharedRef<ITableRow> { return SNew(STableRow< TSharedPtr<FString> >, Table) .Content() [ SNew(SBox) .Padding(2.0f) [ SNew(STextBlock) .Text(FText::FromString(*PlaceHolderString.Get())) ] ]; };
781 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .MinDesiredWidth(125.0f) [ SAssignNew(EditableTextBox, SEditableTextBox) .Text(this, &SMetaDataTextKeyPatternWidget::GetText) .OnTextCommitted(this, &SMetaDataTextKeyPatternWidget::OnTextCommitted) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SAssignNew(PlaceHolderComboButton, SComboButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ButtonContent() [ SNew(SImage) .Image(FAppStyle::GetBrush("LocalizationTargetEditor.GatherSettings.AddMetaDataTextKeyPatternArgument")) ] .OnGetMenuContent_Lambda([&]() -> TSharedRef<SWidget> { return SNew(SListView< TSharedPtr<FString> >) .ListItemsSource(&PossiblePlaceHoldersListItemsSource) .OnGenerateRow_Lambda(OnGenerateRow) .OnSelectionChanged(this, &SMetaDataTextKeyPatternWidget::OnPlaceHolderSelected); }) ] ]
```

<a id="sym-1055410"></a>

## __anone26171550d11::SMetaDataTextKeyPatternWidget::Construct::__anone26171550e02

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 768 · function

```
TSharedRef<ITableRow> __anone26171550d11::SMetaDataTextKeyPatternWidget::Construct::__anone26171550e02(TSharedPtr<FString> PlaceHolderString, const TSharedRef<STableViewBase>& Table)
```

Лямбда AST · строки 768–779

```
767 Захват лямбды — []
769 Возвращает SNew(STableRow< TSharedPtr<FString> >, Table) .Content() [ SNew(SBox) .Padding(2.0f) [ SNew(STextBlock) .Text(FText::FromString(*PlaceHolderString.Get())) ] ]
```

<a id="sym-1055411"></a>

## __anone26171550d11::SMetaDataTextKeyPatternWidget::Construct::__anone26171550f02

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 809 · function

```
TSharedRef<SWidget> __anone26171550d11::SMetaDataTextKeyPatternWidget::Construct::__anone26171550f02()
```

Лямбда AST · строки 809–814

```
808 Захват лямбды — [&]
810 Возвращает SNew(SListView< TSharedPtr<FString> >) .ListItemsSource(&PossiblePlaceHoldersListItemsSource) .OnGenerateRow_Lambda(OnGenerateRow) .OnSelectionChanged(this, &SMetaDataTextKeyPatternWidget::OnPlaceHolderSelected)
```

<a id="sym-1055412"></a>

## __anone26171550d11::SMetaDataTextKeyPatternWidget::GetText

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 819 · function

```
FText __anone26171550d11::SMetaDataTextKeyPatternWidget::GetText() const
```

AST · строки 819–830

```
821 Если (!PatternPropertyHandle.IsValid() || !PatternPropertyHandle->IsValidHandle())
823   Возвращает FText::GetEmpty()
826 Объявляет — FString PatternString;
827 Вызывает PatternPropertyHandle->GetValue(PatternString)
829 Возвращает FText::FromString(PatternString)
```

<a id="sym-1055413"></a>

## __anone26171550d11::SMetaDataTextKeyPatternWidget::OnTextCommitted

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 832 · function

```
void __anone26171550d11::SMetaDataTextKeyPatternWidget::OnTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 832–841

```
834 Если (!PatternPropertyHandle.IsValid() || !PatternPropertyHandle->IsValidHandle())
836   Завершает вызов без значения
839 Объявляет — const FString PatternString = NewText.ToString();
840 Вызывает PatternPropertyHandle->SetValue(PatternString)
```

<a id="sym-1055414"></a>

## __anone26171550d11::SMetaDataTextKeyPatternWidget::OnPlaceHolderSelected

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 843 · function

```
void __anone26171550d11::SMetaDataTextKeyPatternWidget::OnPlaceHolderSelected(TSharedPtr<FString> PlaceHolderString,ESelectInfo::Type SelectInfo)
```

AST · строки 843–854

```
845 Если (PlaceHolderString.IsValid() && EditableTextBox.IsValid())
847   Вызывает EditableTextBox->SetText(FText::FromString(EditableTextBox->GetText().ToString() + *PlaceHolderString))
848   Вызывает FSlateApplication::Get().SetKeyboardFocus(EditableTextBox)
849   Если (PlaceHolderComboButton.IsValid())
851     Вызывает PlaceHolderComboButton->SetIsOpen(false)
```

<a id="sym-1055415"></a>

## FMetaDataTextKeyPatternStructCustomization::CustomizeStructHeader

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 857 · function

```
void FMetaDataTextKeyPatternStructCustomization::CustomizeStructHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IStructCustomizationUtils & StructCustomizationUtils)
```

AST · строки 857–906

```
859 Объявляет — const TSharedPtr<IPropertyHandle> PatternPropertyHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMetaDataTextKeyPattern, Pattern));
861 Объявляет — const auto& GetErrorText = [StructPropertyHandle]() -> FText { if (StructPropertyHandle->IsValidHandle()) { TArray<const void*> RawData; StructPropertyHandle->AccessRawData(RawData); const FMetaDataTextKeyPattern& Struct = *(reinterpret_cast<const FMetaDataTextKeyPattern*>(RawData.Top())); TArray<UObject*> OuterObjects; StructPropertyHandle->GetOuterObjects(OuterObjects); ULocalizationTarget* const LocalizationTarget = Cast<ULocalizationTarget>(OuterObjects.Top()); if (LocalizationTarget) { FText Error; if (!Struct.Validate(LocalizationTarget->IsMemberOfEngineTargetSet(), Error)) { return Error; } } } return FText::GetEmpty(); };
885 Операция — HeaderRow .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ StructPropertyHandle->CreatePropertyNameWidget() ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SGatherTextConfigurationErrorHint) .ErrorText_Lambda(GetErrorText) ] ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SMetaDataTextKeyPatternWidget, PatternPropertyHandle.ToSharedRef()) ]
```

<a id="sym-1055416"></a>

## FMetaDataTextKeyPatternStructCustomization::CustomizeStructHeader::__anone26171551002

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 862 · function

```
FText FMetaDataTextKeyPatternStructCustomization::CustomizeStructHeader::__anone26171551002()
```

Лямбда AST · строки 862–883

```
861 Захват лямбды — [StructPropertyHandle]
863 Если (StructPropertyHandle->IsValidHandle())
865   Объявляет — TArray<const void*> RawData;
866   Вызывает StructPropertyHandle->AccessRawData(RawData)
867   Объявляет — const FMetaDataTextKeyPattern& Struct = *(reinterpret_cast<const FMetaDataTextKeyPattern*>(RawData.Top()));
869   Объявляет — TArray<UObject*> OuterObjects;
870   Вызывает StructPropertyHandle->GetOuterObjects(OuterObjects)
871   Объявляет — ULocalizationTarget* const LocalizationTarget = Cast<ULocalizationTarget>(OuterObjects.Top());
872   Если (LocalizationTarget)
874     Объявляет — FText Error;
875     Если (!Struct.Validate(LocalizationTarget->IsMemberOfEngineTargetSet(), Error))
877       Возвращает Error
882 Возвращает FText::GetEmpty()
```

<a id="sym-1055417"></a>

## FMetaDataKeyNameStructCustomization::CustomizeStructHeader

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 908 · function

```
void FMetaDataKeyNameStructCustomization::CustomizeStructHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IStructCustomizationUtils & StructCustomizationUtils)
```

AST · строки 908–956

```
910 Объявляет — const TSharedPtr<IPropertyHandle> NamePropertyHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMetaDataKeyName, Name));
912 Объявляет — const auto& GetErrorText = [StructPropertyHandle]() -> FText { if (StructPropertyHandle->IsValidHandle()) { TArray<const void*> RawData; StructPropertyHandle->AccessRawData(RawData); const FMetaDataKeyName& Struct = *(reinterpret_cast<const FMetaDataKeyName*>(RawData.Top())); TArray<UObject*> OuterObjects; StructPropertyHandle->GetOuterObjects(OuterObjects); ULocalizationTarget* const LocalizationTarget = Cast<ULocalizationTarget>(OuterObjects.Top()); if (LocalizationTarget) { FText Error; if (!Struct.Validate(LocalizationTarget->IsMemberOfEngineTargetSet(), Error)) { return Error; } } } return FText::GetEmpty(); };
936 Операция — HeaderRow .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ StructPropertyHandle->CreatePropertyNameWidget() ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SGatherTextConfigurationErrorHint) .ErrorText_Lambda(GetErrorText) ] ] .ValueContent() [ NamePropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-1055418"></a>

## FMetaDataKeyNameStructCustomization::CustomizeStructHeader::__anone26171551102

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 913 · function

```
FText FMetaDataKeyNameStructCustomization::CustomizeStructHeader::__anone26171551102()
```

Лямбда AST · строки 913–934

```
912 Захват лямбды — [StructPropertyHandle]
914 Если (StructPropertyHandle->IsValidHandle())
916   Объявляет — TArray<const void*> RawData;
917   Вызывает StructPropertyHandle->AccessRawData(RawData)
918   Объявляет — const FMetaDataKeyName& Struct = *(reinterpret_cast<const FMetaDataKeyName*>(RawData.Top()));
920   Объявляет — TArray<UObject*> OuterObjects;
921   Вызывает StructPropertyHandle->GetOuterObjects(OuterObjects)
922   Объявляет — ULocalizationTarget* const LocalizationTarget = Cast<ULocalizationTarget>(OuterObjects.Top());
923   Если (LocalizationTarget)
925     Объявляет — FText Error;
926     Если (!Struct.Validate(LocalizationTarget->IsMemberOfEngineTargetSet(), Error))
928       Возвращает Error
933 Возвращает FText::GetEmpty()
```

<a id="sym-1055419"></a>

## FMetaDataKeyGatherSpecificationStructCustomization::CustomizeStructHeader

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 958 · function

```
void FMetaDataKeyGatherSpecificationStructCustomization::CustomizeStructHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IStructCustomizationUtils & StructCustomizationUtils)
```

AST · строки 958–1004

```
960 Объявляет — const auto& GetErrorText = [StructPropertyHandle]() -> FText { if (StructPropertyHandle->IsValidHandle()) { TArray<const void*> RawData; StructPropertyHandle->AccessRawData(RawData); const FMetaDataKeyGatherSpecification& Struct = *(reinterpret_cast<const FMetaDataKeyGatherSpecification*>(RawData.Top())); TArray<UObject*> OuterObjects; StructPropertyHandle->GetOuterObjects(OuterObjects); ULocalizationTarget* const LocalizationTarget = Cast<ULocalizationTarget>(OuterObjects.Top()); if (LocalizationTarget) { FText Error; if (!Struct.Validate(LocalizationTarget->IsMemberOfEngineTargetSet(), Error)) { return Error; } } } return FText::GetEmpty(); };
984 Операция — HeaderRow .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ StructPropertyHandle->CreatePropertyNameWidget() ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SGatherTextConfigurationErrorHint) .ErrorText_Lambda(GetErrorText) ] ] .ValueContent() [ StructPropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-1055420"></a>

## FMetaDataKeyGatherSpecificationStructCustomization::CustomizeStructHeader::__anone26171551202

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 961 · function

```
FText FMetaDataKeyGatherSpecificationStructCustomization::CustomizeStructHeader::__anone26171551202()
```

Лямбда AST · строки 961–982

```
960 Захват лямбды — [StructPropertyHandle]
962 Если (StructPropertyHandle->IsValidHandle())
964   Объявляет — TArray<const void*> RawData;
965   Вызывает StructPropertyHandle->AccessRawData(RawData)
966   Объявляет — const FMetaDataKeyGatherSpecification& Struct = *(reinterpret_cast<const FMetaDataKeyGatherSpecification*>(RawData.Top()));
968   Объявляет — TArray<UObject*> OuterObjects;
969   Вызывает StructPropertyHandle->GetOuterObjects(OuterObjects)
970   Объявляет — ULocalizationTarget* const LocalizationTarget = Cast<ULocalizationTarget>(OuterObjects.Top());
971   Если (LocalizationTarget)
973     Объявляет — FText Error;
974     Если (!Struct.Validate(LocalizationTarget->IsMemberOfEngineTargetSet(), Error))
976       Возвращает Error
981 Возвращает FText::GetEmpty()
```

<a id="sym-1055421"></a>

## FMetaDataKeyGatherSpecificationStructCustomization::CustomizeStructChildren

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 1006 · function

```
void FMetaDataKeyGatherSpecificationStructCustomization::CustomizeStructChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IStructCustomizationUtils & StructCustomizationUtils)
```

AST · строки 1006–1019

```
1008 Объявляет — uint32 ChildCount;
1009 Вызывает StructPropertyHandle->GetNumChildren(ChildCount)
1011 Цикл — for (uint32 i = 0; i < ChildCount; ++i)
1013   Объявляет — const TSharedPtr<IPropertyHandle> ChildPropertyHandle = StructPropertyHandle->GetChildHandle(i);
1014   Если (!ChildPropertyHandle->IsCustomized())
1016     Вызывает ChildBuilder.AddProperty(ChildPropertyHandle.ToSharedRef())
```

<a id="sym-1055422"></a>

## FGatherTextFromMetaDataConfigurationStructCustomization::CustomizeStructHeader

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 1021 · function

```
void FGatherTextFromMetaDataConfigurationStructCustomization::CustomizeStructHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IStructCustomizationUtils & StructCustomizationUtils)
```

AST · строки 1021–1094

```
1023 Объявляет — const TSharedPtr<IPropertyHandle> IsEnabledPropertyHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FGatherTextFromMetaDataConfiguration, IsEnabled));
1024 Если (IsEnabledPropertyHandle.IsValid() && IsEnabledPropertyHandle->IsValidHandle())
1026   Вызывает IsEnabledPropertyHandle->MarkHiddenByCustomization()
1029 Объявляет — const auto& GetConfigurationError = [StructPropertyHandle]() -> FText { TArray<const void*> RawData; StructPropertyHandle->AccessRawData(RawData); const FGatherTextFromMetaDataConfiguration& Struct = *(reinterpret_cast<const FGatherTextFromMetaDataConfiguration*>(RawData.Top())); TArray<UObject*> OuterObjects; StructPropertyHandle->GetOuterObjects(OuterObjects); ULocalizationTarget* const LocalizationTarget = Cast<ULocalizationTarget>(OuterObjects.Top()); if (LocalizationTarget) { FText Error; if (!Struct.Validate(LocalizationTarget->IsMemberOfEngineTargetSet(), Error)) { return Error; } } return FText::GetEmpty(); };
1050 Объявляет — const auto& GetValidityWidgetVisibility = [IsEnabledPropertyHandle]() -> EVisibility { bool Value = false; if (IsEnabledPropertyHandle.IsValid() && IsEnabledPropertyHandle->IsValidHandle()) { IsEnabledPropertyHandle->GetValue(Value); } return Value ? EVisibility::Visible : EVisibility::Hidden; };
1060 Операция — HeaderRow .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ IsEnabledPropertyHandle.IsValid() && IsEnabledPropertyHandle->IsValidHandle() ? IsEnabledPropertyHandle->CreatePropertyValueWidget() : SNullWidget::NullWidget ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ StructPropertyHandle->CreatePropertyNameWidget() ] ] .ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ StructPropertyHandle->CreatePropertyValueWidget() ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SConfigurationValidity) .Visibility_Lambda(GetValidityWidgetVisibility) .ConfigurationError_Lambda(GetConfigurationError) ] ]
```

<a id="sym-1055423"></a>

## FGatherTextFromMetaDataConfigurationStructCustomization::CustomizeStructHeader::__anone26171551302

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 1030 · function

```
FText FGatherTextFromMetaDataConfigurationStructCustomization::CustomizeStructHeader::__anone26171551302()
```

Лямбда AST · строки 1030–1048

```
1029 Захват лямбды — [StructPropertyHandle]
1031 Объявляет — TArray<const void*> RawData;
1032 Вызывает StructPropertyHandle->AccessRawData(RawData)
1033 Объявляет — const FGatherTextFromMetaDataConfiguration& Struct = *(reinterpret_cast<const FGatherTextFromMetaDataConfiguration*>(RawData.Top()));
1035 Объявляет — TArray<UObject*> OuterObjects;
1036 Вызывает StructPropertyHandle->GetOuterObjects(OuterObjects)
1037 Объявляет — ULocalizationTarget* const LocalizationTarget = Cast<ULocalizationTarget>(OuterObjects.Top());
1038 Если (LocalizationTarget)
1040   Объявляет — FText Error;
1041   Если (!Struct.Validate(LocalizationTarget->IsMemberOfEngineTargetSet(), Error))
1043     Возвращает Error
1047 Возвращает FText::GetEmpty()
```

<a id="sym-1055424"></a>

## FGatherTextFromMetaDataConfigurationStructCustomization::CustomizeStructHeader::__anone26171551402

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 1051 · function

```
EVisibility FGatherTextFromMetaDataConfigurationStructCustomization::CustomizeStructHeader::__anone26171551402()
```

Лямбда AST · строки 1051–1058

```
1050 Захват лямбды — [IsEnabledPropertyHandle]
1052 Объявляет — bool Value = false;
1053 Если (IsEnabledPropertyHandle.IsValid() && IsEnabledPropertyHandle->IsValidHandle())
1055   Вызывает IsEnabledPropertyHandle->GetValue(Value)
1057 Возвращает Value ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1055425"></a>

## FGatherTextFromMetaDataConfigurationStructCustomization::CustomizeStructChildren

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.cpp, строка 1096 · function

```
void FGatherTextFromMetaDataConfigurationStructCustomization::CustomizeStructChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IStructCustomizationUtils & StructCustomizationUtils)
```

AST · строки 1096–1109

```
1098 Объявляет — uint32 ChildCount;
1099 Вызывает StructPropertyHandle->GetNumChildren(ChildCount)
1101 Цикл — for (uint32 i = 0; i < ChildCount; ++i)
1103   Объявляет — const TSharedPtr<IPropertyHandle> ChildPropertyHandle = StructPropertyHandle->GetChildHandle(i);
1104   Если (!ChildPropertyHandle->IsCustomized())
1106     Вызывает ChildBuilder.AddProperty(ChildPropertyHandle.ToSharedRef())
```

<a id="sym-1055426"></a>

## FGatherTextSearchDirectoryStructCustomization::CustomizeStructHeader

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.h, строка 13 · prototype

```
void FGatherTextSearchDirectoryStructCustomization::CustomizeStructHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IStructCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055382)

<a id="sym-1055427"></a>

## FGatherTextSearchDirectoryStructCustomization::CustomizeStructChildren

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.h, строка 14 · function

```
void FGatherTextSearchDirectoryStructCustomization::CustomizeStructChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IStructCustomizationUtils & StructCustomizationUtils)
```

Границы Ctags · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1055428"></a>

## FGatherTextIncludePathStructCustomization::CustomizeStructHeader

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.h, строка 20 · prototype

```
void FGatherTextIncludePathStructCustomization::CustomizeStructHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IStructCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055384)

<a id="sym-1055429"></a>

## FGatherTextIncludePathStructCustomization::CustomizeStructChildren

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.h, строка 21 · function

```
void FGatherTextIncludePathStructCustomization::CustomizeStructChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IStructCustomizationUtils & StructCustomizationUtils)
```

Границы Ctags · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1055430"></a>

## FGatherTextExcludePathStructCustomization::CustomizeStructHeader

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.h, строка 27 · prototype

```
void FGatherTextExcludePathStructCustomization::CustomizeStructHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IStructCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055386)

<a id="sym-1055431"></a>

## FGatherTextExcludePathStructCustomization::CustomizeStructChildren

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.h, строка 28 · function

```
void FGatherTextExcludePathStructCustomization::CustomizeStructChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IStructCustomizationUtils & StructCustomizationUtils)
```

Границы Ctags · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1055432"></a>

## FGatherTextFileExtensionStructCustomization::CustomizeStructHeader

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.h, строка 34 · prototype

```
void FGatherTextFileExtensionStructCustomization::CustomizeStructHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IStructCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055388)

<a id="sym-1055433"></a>

## FGatherTextFileExtensionStructCustomization::CustomizeStructChildren

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.h, строка 35 · function

```
void FGatherTextFileExtensionStructCustomization::CustomizeStructChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IStructCustomizationUtils & StructCustomizationUtils)
```

Границы Ctags · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1055434"></a>

## FGatherTextFromTextFilesConfigurationStructCustomization::CustomizeStructHeader

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.h, строка 41 · prototype

```
void FGatherTextFromTextFilesConfigurationStructCustomization::CustomizeStructHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IStructCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055396)

<a id="sym-1055435"></a>

## FGatherTextFromTextFilesConfigurationStructCustomization::CustomizeStructChildren

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.h, строка 42 · prototype

```
void FGatherTextFromTextFilesConfigurationStructCustomization::CustomizeStructChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IStructCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055399)

<a id="sym-1055436"></a>

## FGatherTextFromPackagesConfigurationStructCustomization::CustomizeStructHeader

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.h, строка 48 · prototype

```
void FGatherTextFromPackagesConfigurationStructCustomization::CustomizeStructHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IStructCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055400)

<a id="sym-1055437"></a>

## FGatherTextFromPackagesConfigurationStructCustomization::CustomizeStructChildren

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.h, строка 49 · prototype

```
void FGatherTextFromPackagesConfigurationStructCustomization::CustomizeStructChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IStructCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055403)

<a id="sym-1055438"></a>

## FMetaDataTextKeyPatternStructCustomization::CustomizeStructHeader

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.h, строка 55 · prototype

```
void FMetaDataTextKeyPatternStructCustomization::CustomizeStructHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IStructCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055415)

<a id="sym-1055439"></a>

## FMetaDataTextKeyPatternStructCustomization::CustomizeStructChildren

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.h, строка 56 · function

```
void FMetaDataTextKeyPatternStructCustomization::CustomizeStructChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IStructCustomizationUtils & StructCustomizationUtils)
```

Границы Ctags · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1055440"></a>

## FMetaDataKeyNameStructCustomization::CustomizeStructHeader

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.h, строка 62 · prototype

```
void FMetaDataKeyNameStructCustomization::CustomizeStructHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IStructCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055417)

<a id="sym-1055441"></a>

## FMetaDataKeyNameStructCustomization::CustomizeStructChildren

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.h, строка 63 · function

```
void FMetaDataKeyNameStructCustomization::CustomizeStructChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IStructCustomizationUtils & StructCustomizationUtils)
```

Границы Ctags · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1055442"></a>

## FMetaDataKeyGatherSpecificationStructCustomization::CustomizeStructHeader

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.h, строка 69 · prototype

```
void FMetaDataKeyGatherSpecificationStructCustomization::CustomizeStructHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IStructCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055419)

<a id="sym-1055443"></a>

## FMetaDataKeyGatherSpecificationStructCustomization::CustomizeStructChildren

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.h, строка 70 · prototype

```
void FMetaDataKeyGatherSpecificationStructCustomization::CustomizeStructChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IStructCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055421)

<a id="sym-1055444"></a>

## FGatherTextFromMetaDataConfigurationStructCustomization::CustomizeStructHeader

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.h, строка 76 · prototype

```
void FGatherTextFromMetaDataConfigurationStructCustomization::CustomizeStructHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IStructCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055422)

<a id="sym-1055445"></a>

## FGatherTextFromMetaDataConfigurationStructCustomization::CustomizeStructChildren

Source/Editor/LocalizationDashboard/Private/GatherTextDetailCustomizations.h, строка 77 · prototype

```
void FGatherTextFromMetaDataConfigurationStructCustomization::CustomizeStructChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IStructCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055425)

<a id="sym-1055446"></a>

## SLocalizationDashboard::SLATE_BEGIN_ARGS

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.cpp, строка 35 · function

```
SLocalizationDashboard::SLATE_BEGIN_ARGS(SLocalizationDashboard)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1055447"></a>

## SLocalizationDashboard::SLATE_END_ARGS

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.cpp, строка 36 · prototype

```
SLocalizationDashboard::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1055448"></a>

## SLocalizationDashboard::ShowTargetEditor

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.cpp, строка 40 · prototype

```
TWeakPtr<SDockTab> SLocalizationDashboard::ShowTargetEditor(ULocalizationTarget * const LocalizationTarget)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055453)

<a id="sym-1055449"></a>

## SLocalizationDashboard::CanMakeEdits

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.cpp, строка 43 · prototype

```
bool SLocalizationDashboard::CanMakeEdits() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055455)

<a id="sym-1055450"></a>

## SLocalizationDashboard::Construct

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.cpp, строка 57 · function

```
void SLocalizationDashboard::Construct(const FArguments & InArgs,const TSharedPtr<SWindow> & OwningWindow,const TSharedRef<SDockTab> & OwningTab)
```

AST · строки 57–203

```
59 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(OwningTab)
61 Объявляет — const auto& PersistLayout = [](const TSharedRef<FTabManager::FLayout>& LayoutToSave) { FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, LayoutToSave); };
65 Вызывает TabManager->SetOnPersistLayout(FTabManager::FOnPersistLayout::CreateLambda(PersistLayout))
67 Объявляет — const auto& CreateTargetsTab = [this](const FSpawnTabArgs& SpawnTabArgs) -> TSharedRef<SDockTab> { check(SpawnTabArgs.GetTabId() == TargetsDetailsTabName); const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("TargetsTabLabel", "Targets")); TSharedRef<SVerticalBox> VBox = SNew(SVerticalBox); TSharedRef<SScrollBox> ScrollBox = SNew(SScrollBox) + SScrollBox::Slot() [ VBox ]; DockTab->SetContent(ScrollBox); FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor"); // Settings Details View { FDetailsViewArgs DetailsViewArgs; DetailsViewArgs.bAllowSearch = false; DetailsViewArgs.NameAreaSettings = FDetailsViewArgs::HideNameArea; TSharedRef<IDetailsView> DetailsView = PropertyModule.CreateDetailView(DetailsViewArgs); DetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateSP(this, &SLocalizationDashboard::CanMakeEdits)); DetailsView->SetObject(GetMutableDefault<ULocalizationDashboardSettings>(), true); VBox->AddSlot() .AutoHeight() [ DetailsView ]; } // Game Targets Details View { FDetailsViewArgs DetailsViewArgs; DetailsViewArgs.bAllowSearch = false; DetailsViewArgs.NameAreaSettings = FDetailsViewArgs::HideNameArea; TSharedRef<IDetailsView> DetailsView = PropertyModule.CreateDetailView(DetailsViewArgs); DetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateSP(this, &SLocalizationDashboard::CanMakeEdits)); DetailsView->SetObject(ULocalizationSettings::GetGameTargetSet(), true); VBox->AddSlot() .AutoHeight() [ DetailsView ]; } // Engine Targets Details View { FDetailsViewArgs DetailsViewArgs; DetailsViewArgs.bAllowSearch = false; DetailsViewArgs.NameAreaSettings = FDetailsViewArgs::HideNameArea; TSharedRef<IDetailsView> DetailsView = PropertyModule.CreateDetailView(DetailsViewArgs); DetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateSP(this, &SLocalizationDashboard::CanMakeEdits)); DetailsView->SetObject(ULocalizationSettings::GetEngineTargetSet(), true); VBox->AddSlot() .AutoHeight() [ DetailsView ]; } return DockTab; };
135 Объявляет — const TSharedRef<FWorkspaceItem> TargetSetsWorkspaceMenuCategory = TabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("LocalizationDashboardWorkspaceMenuCategory", "Localization Dashboard"));
137 Объявляет — FTabSpawnerEntry& TargetsTabSpawnerEntry = TabManager->RegisterTabSpawner(TargetsDetailsTabName, FOnSpawnTab::CreateLambda(CreateTargetsTab)) .SetDisplayName(LOCTEXT("TargetsDetailTabSpawner", "Targets"));
140 Вызывает TargetSetsWorkspaceMenuCategory->AddItem(TargetsTabSpawnerEntry.AsShared())
142 Объявляет — TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("LocalizationDashboard_v5") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(1.0f) ->SetHideTabWell(true) ->AddTab(TargetsDetailsTabName, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(2.0f) ->SetHideTabWell(false) ->AddTab(DocumentsTabName, ETabState::ClosedTab) ) );
163 Записывает в Layout значение FLayoutSaveRestore::LoadFromConfig(GEditorLayoutIni, Layout)
165 Объявляет — FToolMenuContext ToolMenuContext;
166 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
168 Вызывает TabManager->SetAllowWindowMenuBar(true)
170 Вызывает UToolMenus::Get()->RegisterMenu("LocalizationDashboard.MainMenu", "MainFrame.NomadMainMenu")
172 Объявляет — FString ConfigFilePath;
173 Записывает в ConfigFilePath значение GetDefault<ULocalizationSettings>()->GetDefaultConfigFilename()
174 Записывает в ConfigFilePath значение FPaths::ConvertRelativePathToFull(ConfigFilePath)
176 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f) [ SAssignNew(SettingsEditorCheckoutNotice, SSettingsEditorCheckoutNotice) .ConfigFilePath(ConfigFilePath) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ TabManager->RestoreFrom(Layout, OwningWindow).ToSharedRef() ] ]
193 Вызывает MainFrameModule.MakeMainMenu(TabManager, "LocalizationDashboard.MainMenu", ToolMenuContext)
196 Если (ULocalizationTargetSet* GameTargetSet = ULocalizationSettings::GetGameTargetSet())
198   Если (GameTargetSet->TargetObjects.Num() > 0)
200     Вызывает ShowTargetEditor(GameTargetSet->TargetObjects[0])
```

<a id="sym-1055451"></a>

## SLocalizationDashboard::Construct::__anone94b9de70102

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.cpp, строка 62 · function

```
SLocalizationDashboard::Construct::__anone94b9de70102(const TSharedRef<FTabManager::FLayout>& LayoutToSave)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — []
63 Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, LayoutToSave)
```

<a id="sym-1055452"></a>

## SLocalizationDashboard::Construct::__anone94b9de70202

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.cpp, строка 68 · function

```
TSharedRef<SDockTab> SLocalizationDashboard::Construct::__anone94b9de70202(const FSpawnTabArgs& SpawnTabArgs)
```

Лямбда AST · строки 68–134

```
67 Захват лямбды — [this]
69 Вызывает check(SpawnTabArgs.GetTabId() == TargetsDetailsTabName)
71 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("TargetsTabLabel", "Targets"));
74 Объявляет — TSharedRef<SVerticalBox> VBox = SNew(SVerticalBox);
75 Объявляет — TSharedRef<SScrollBox> ScrollBox = SNew(SScrollBox) + SScrollBox::Slot() [ VBox ];
81 Вызывает DockTab->SetContent(ScrollBox)
83 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
87 Объявляет — FDetailsViewArgs DetailsViewArgs;
88 Записывает в DetailsViewArgs.bAllowSearch значение false
89 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
90 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyModule.CreateDetailView(DetailsViewArgs);
91 Вызывает DetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateSP(this, &SLocalizationDashboard::CanMakeEdits))
92 Вызывает DetailsView->SetObject(GetMutableDefault<ULocalizationDashboardSettings>(), true)
94 Операция — VBox->AddSlot() .AutoHeight() [ DetailsView ]
103 Объявляет — FDetailsViewArgs DetailsViewArgs;
104 Записывает в DetailsViewArgs.bAllowSearch значение false
105 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
106 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyModule.CreateDetailView(DetailsViewArgs);
107 Вызывает DetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateSP(this, &SLocalizationDashboard::CanMakeEdits))
108 Вызывает DetailsView->SetObject(ULocalizationSettings::GetGameTargetSet(), true)
110 Операция — VBox->AddSlot() .AutoHeight() [ DetailsView ]
119 Объявляет — FDetailsViewArgs DetailsViewArgs;
120 Записывает в DetailsViewArgs.bAllowSearch значение false
121 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
122 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyModule.CreateDetailView(DetailsViewArgs);
123 Вызывает DetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateSP(this, &SLocalizationDashboard::CanMakeEdits))
124 Вызывает DetailsView->SetObject(ULocalizationSettings::GetEngineTargetSet(), true)
126 Операция — VBox->AddSlot() .AutoHeight() [ DetailsView ]
133 Возвращает DockTab
```

<a id="sym-1055453"></a>

## SLocalizationDashboard::ShowTargetEditor

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.cpp, строка 205 · function

```
TWeakPtr<SDockTab> SLocalizationDashboard::ShowTargetEditor(ULocalizationTarget * const LocalizationTarget)
```

AST · строки 205–235

```
208 Объявляет — TWeakPtr<SDockTab>& TargetEditorDockTab = TargetToTabMap.FindOrAdd(MakeWeakObjectPtr(LocalizationTarget));
210 Если (!TargetEditorDockTab.IsValid())
212   Объявляет — ULocalizationTargetSet* const TargetSet = LocalizationTarget->GetTypedOuter<ULocalizationTargetSet>();
214   Объявляет — const TSharedRef<SLocalizationTargetEditor> OurTargetEditor = SNew(SLocalizationTargetEditor, TargetSet, LocalizationTarget, FIsPropertyEditingEnabled::CreateSP(this, &SLocalizationDashboard::CanMakeEdits));
215   Объявляет — const TSharedRef<SDockTab> NewTargetEditorTab = SNew(SDockTab) .TabRole(ETabRole::DocumentTab) .Label_Lambda( [LocalizationTarget] { return LocalizationTarget ? FText::FromString(LocalizationTarget->Settings.Name) : FText::GetEmpty(); }) [ OurTargetEditor ];
225   Вызывает TabManager->InsertNewDocumentTab(DocumentsTabName, FTabManager::ESearchPreference::RequireClosedTab, NewTargetEditorTab)
226   Записывает в TargetEditorDockTab значение NewTargetEditorTab
228 Иначе
230   Объявляет — const TSharedPtr<SDockTab> OldTargetEditorTab = TargetEditorDockTab.Pin();
231   Вызывает TabManager->DrawAttention(OldTargetEditorTab.ToSharedRef())
234 Возвращает TargetEditorDockTab
```

<a id="sym-1055454"></a>

## SLocalizationDashboard::ShowTargetEditor::__anone94b9de70302

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.cpp, строка 218 · function

```
SLocalizationDashboard::ShowTargetEditor::__anone94b9de70302
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [LocalizationTarget]
219 Возвращает LocalizationTarget ? FText::FromString(LocalizationTarget->Settings.Name) : FText::GetEmpty()
```

<a id="sym-1055455"></a>

## SLocalizationDashboard::CanMakeEdits

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.cpp, строка 237 · function

```
bool SLocalizationDashboard::CanMakeEdits() const
```

AST · строки 237–240

```
239 Возвращает SettingsEditorCheckoutNotice.IsValid() && SettingsEditorCheckoutNotice->IsUnlocked()
```

<a id="sym-1055456"></a>

## FLocalizationDashboard::Get

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.cpp, строка 244 · function

```
FLocalizationDashboard * FLocalizationDashboard::Get()
```

AST · строки 244–247

```
246 Возвращает Instance
```

<a id="sym-1055457"></a>

## FLocalizationDashboard::Initialize

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.cpp, строка 249 · function

```
void FLocalizationDashboard::Initialize()
```

AST · строки 249–255

```
251 Если (!Instance)
253   Записывает в Instance значение new FLocalizationDashboard()
```

<a id="sym-1055458"></a>

## FLocalizationDashboard::Terminate

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.cpp, строка 257 · function

```
void FLocalizationDashboard::Terminate()
```

AST · строки 257–263

```
259 Если (Instance)
261   Операция — delete Instance
```

<a id="sym-1055459"></a>

## FLocalizationDashboard::Show

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.cpp, строка 265 · function

```
void FLocalizationDashboard::Show()
```

AST · строки 265–268

```
267 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(TabName)
```

<a id="sym-1055460"></a>

## FLocalizationDashboard::ShowTargetEditorTab

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.cpp, строка 270 · function

```
TWeakPtr<SDockTab> FLocalizationDashboard::ShowTargetEditorTab(ULocalizationTarget * const LocalizationTarget)
```

AST · строки 270–277

```
272 Если (LocalizationDashboardWidget.IsValid())
274   Возвращает LocalizationDashboardWidget->ShowTargetEditor(LocalizationTarget)
276 Возвращает nullptr
```

<a id="sym-1055461"></a>

## FLocalizationDashboard::FLocalizationDashboard

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.cpp, строка 279 · function

```
FLocalizationDashboard::FLocalizationDashboard()
```

Передаёт управление RegisterTabSpawner без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 279–282

```
281 Вызывает RegisterTabSpawner()
```

<a id="sym-1055462"></a>

## FLocalizationDashboard::~FLocalizationDashboard

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.cpp, строка 284 · function

```
FLocalizationDashboard::~FLocalizationDashboard()
```

Передаёт управление UnregisterTabSpawner без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 284–287

```
286 Вызывает UnregisterTabSpawner()
```

<a id="sym-1055463"></a>

## FLocalizationDashboard::RegisterTabSpawner

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.cpp, строка 289 · function

```
void FLocalizationDashboard::RegisterTabSpawner()
```

AST · строки 289–307

```
291 Объявляет — auto SpawnMainTab = [this](const FSpawnTabArgs& Args) -> TSharedRef<SDockTab> { const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("MainTabTitle", "Localization Dashboard")) .TabRole(ETabRole::MajorTab); DockTab->SetContent( SAssignNew(LocalizationDashboardWidget, SLocalizationDashboard, Args.GetOwnerWindow(), DockTab) ); return DockTab; };
302 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(TabName, FOnSpawnTab::CreateLambda(MoveTemp(SpawnMainTab))) .SetDisplayName(LOCTEXT("MainTabTitle", "Localization Dashboard")) .SetTooltipText(LOCTEXT("LocalizationDashboardToolTip", "Open the Localization Dashboard for this Project.")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LocalizationDashboard.MenuIcon")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetToolsCategory())
```

<a id="sym-1055464"></a>

## FLocalizationDashboard::RegisterTabSpawner::__anone94b9de70402

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.cpp, строка 292 · function

```
TSharedRef<SDockTab> FLocalizationDashboard::RegisterTabSpawner::__anone94b9de70402(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 292–300

```
291 Захват лямбды — [this]
293 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("MainTabTitle", "Localization Dashboard")) .TabRole(ETabRole::MajorTab);
297 Вызывает DockTab->SetContent( SAssignNew(LocalizationDashboardWidget, SLocalizationDashboard, Args.GetOwnerWindow(), DockTab) )
299 Возвращает DockTab
```

<a id="sym-1055465"></a>

## FLocalizationDashboard::UnregisterTabSpawner

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.cpp, строка 309 · function

```
void FLocalizationDashboard::UnregisterTabSpawner()
```

AST · строки 309–312

```
311 Вызывает FGlobalTabmanager::Get()->UnregisterTabSpawner(TabName)
```

<a id="sym-1055466"></a>

## FLocalizationDashboard::Get

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.h, строка 14 · prototype

```
FLocalizationDashboard * FLocalizationDashboard::Get()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055456)

<a id="sym-1055467"></a>

## FLocalizationDashboard::Initialize

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.h, строка 15 · prototype

```
void FLocalizationDashboard::Initialize()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055457)

<a id="sym-1055468"></a>

## FLocalizationDashboard::Terminate

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.h, строка 16 · prototype

```
void FLocalizationDashboard::Terminate()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055458)

<a id="sym-1055469"></a>

## FLocalizationDashboard::Show

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.h, строка 17 · prototype

```
void FLocalizationDashboard::Show()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055459)

<a id="sym-1055470"></a>

## FLocalizationDashboard::ShowTargetEditorTab

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.h, строка 18 · prototype

```
TWeakPtr<SDockTab> FLocalizationDashboard::ShowTargetEditorTab(ULocalizationTarget * const LocalizationTarget)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055460)

<a id="sym-1055471"></a>

## FLocalizationDashboard::FLocalizationDashboard

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.h, строка 21 · prototype

```
FLocalizationDashboard::FLocalizationDashboard()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055461)

<a id="sym-1055472"></a>

## FLocalizationDashboard::~FLocalizationDashboard

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.h, строка 22 · prototype

```
FLocalizationDashboard::~FLocalizationDashboard()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055462)

<a id="sym-1055473"></a>

## FLocalizationDashboard::RegisterTabSpawner

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.h, строка 23 · prototype

```
void FLocalizationDashboard::RegisterTabSpawner()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055463)

<a id="sym-1055474"></a>

## FLocalizationDashboard::UnregisterTabSpawner

Source/Editor/LocalizationDashboard/Private/LocalizationDashboard.h, строка 24 · prototype

```
void FLocalizationDashboard::UnregisterTabSpawner()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055465)

<a id="sym-1055475"></a>

## FLocalizationDashboardModule::StartupModule

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardModule.cpp, строка 32 · function

```
void FLocalizationDashboardModule::StartupModule()
```

AST · строки 32–119

```
35 Вызывает FModuleManager::LoadModuleChecked<ILocalizationServiceModule>("LocalizationService")
36 Записывает в ServiceProviders значение IModularFeatures::Get().GetModularFeatureImplementations<ILocalizationServiceProvider>("LocalizationService")
38 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
39 Вызывает PropertyModule.RegisterCustomClassLayout("LocalizationDashboardSettings", FOnGetDetailCustomizationInstance::CreateLambda( []() -> TSharedRef<IDetailCustomization> { return MakeShareable( new FLocalizationDashboardSettingsDetailCustomization()); }) )
45 Вызывает PropertyModule.RegisterCustomClassLayout("LocalizationTargetSet", FOnGetDetailCustomizationInstance::CreateLambda( []() -> TSharedRef<IDetailCustomization> { return MakeShareable( new FLocalizationTargetSetDetailCustomization()); }) )
51 Вызывает PropertyModule.RegisterCustomClassLayout("LocalizationTarget", FOnGetDetailCustomizationInstance::CreateLambda( []() -> TSharedRef<IDetailCustomization> { return MakeShareable( new FLocalizationTargetDetailCustomization()); }) )
57 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("GatherTextSearchDirectory", FOnGetPropertyTypeCustomizationInstance::CreateLambda( []() -> TSharedRef<IStructCustomization> { return MakeShareable( new FGatherTextSearchDirectoryStructCustomization()); }) )
63 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("GatherTextIncludePath", FOnGetPropertyTypeCustomizationInstance::CreateLambda( []() -> TSharedRef<IStructCustomization> { return MakeShareable( new FGatherTextIncludePathStructCustomization()); }) )
69 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("GatherTextExcludePath", FOnGetPropertyTypeCustomizationInstance::CreateLambda( []() -> TSharedRef<IStructCustomization> { return MakeShareable( new FGatherTextExcludePathStructCustomization()); }) )
75 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("GatherTextFileExtension", FOnGetPropertyTypeCustomizationInstance::CreateLambda( []() -> TSharedRef<IStructCustomization> { return MakeShareable( new FGatherTextFileExtensionStructCustomization()); }) )
81 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("GatherTextFromTextFilesConfiguration", FOnGetPropertyTypeCustomizationInstance::CreateLambda( []() -> TSharedRef<IStructCustomization> { return MakeShareable( new FGatherTextFromTextFilesConfigurationStructCustomization()); }) )
87 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("GatherTextFromPackagesConfiguration", FOnGetPropertyTypeCustomizationInstance::CreateLambda( []() -> TSharedRef<IStructCustomization> { return MakeShareable( new FGatherTextFromPackagesConfigurationStructCustomization()); }) )
93 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("MetaDataTextKeyPattern", FOnGetPropertyTypeCustomizationInstance::CreateLambda( []() -> TSharedRef<IStructCustomization> { return MakeShareable( new FMetaDataTextKeyPatternStructCustomization()); }) )
99 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("MetaDataKeyName", FOnGetPropertyTypeCustomizationInstance::CreateLambda( []() -> TSharedRef<IStructCustomization> { return MakeShareable( new FMetaDataKeyNameStructCustomization()); }) )
105 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("MetaDataKeyGatherSpecification", FOnGetPropertyTypeCustomizationInstance::CreateLambda( []() -> TSharedRef<IStructCustomization> { return MakeShareable( new FMetaDataKeyGatherSpecificationStructCustomization()); }) )
111 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("GatherTextFromMetaDataConfiguration", FOnGetPropertyTypeCustomizationInstance::CreateLambda( []() -> TSharedRef<IStructCustomization> { return MakeShareable( new FGatherTextFromMetaDataConfigurationStructCustomization()); }) )
118 Вызывает FLocalizationDashboard::Initialize()
```

<a id="sym-1055476"></a>

## FLocalizationDashboardModule::StartupModule::__anonc6afffad0102

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardModule.cpp, строка 41 · function

```
TSharedRef<IDetailCustomization> FLocalizationDashboardModule::StartupModule::__anonc6afffad0102()
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — []
42 Возвращает MakeShareable( new FLocalizationDashboardSettingsDetailCustomization())
```

<a id="sym-1055477"></a>

## FLocalizationDashboardModule::StartupModule::__anonc6afffad0202

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardModule.cpp, строка 47 · function

```
TSharedRef<IDetailCustomization> FLocalizationDashboardModule::StartupModule::__anonc6afffad0202()
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — []
48 Возвращает MakeShareable( new FLocalizationTargetSetDetailCustomization())
```

<a id="sym-1055478"></a>

## FLocalizationDashboardModule::StartupModule::__anonc6afffad0302

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardModule.cpp, строка 53 · function

```
TSharedRef<IDetailCustomization> FLocalizationDashboardModule::StartupModule::__anonc6afffad0302()
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — []
54 Возвращает MakeShareable( new FLocalizationTargetDetailCustomization())
```

<a id="sym-1055479"></a>

## FLocalizationDashboardModule::StartupModule::__anonc6afffad0402

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardModule.cpp, строка 59 · function

```
TSharedRef<IStructCustomization> FLocalizationDashboardModule::StartupModule::__anonc6afffad0402()
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — []
60 Возвращает MakeShareable( new FGatherTextSearchDirectoryStructCustomization())
```

<a id="sym-1055480"></a>

## FLocalizationDashboardModule::StartupModule::__anonc6afffad0502

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardModule.cpp, строка 65 · function

```
TSharedRef<IStructCustomization> FLocalizationDashboardModule::StartupModule::__anonc6afffad0502()
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — []
66 Возвращает MakeShareable( new FGatherTextIncludePathStructCustomization())
```

<a id="sym-1055481"></a>

## FLocalizationDashboardModule::StartupModule::__anonc6afffad0602

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardModule.cpp, строка 71 · function

```
TSharedRef<IStructCustomization> FLocalizationDashboardModule::StartupModule::__anonc6afffad0602()
```

Лямбда AST · строки 71–73

```
70 Захват лямбды — []
72 Возвращает MakeShareable( new FGatherTextExcludePathStructCustomization())
```

<a id="sym-1055482"></a>

## FLocalizationDashboardModule::StartupModule::__anonc6afffad0702

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardModule.cpp, строка 77 · function

```
TSharedRef<IStructCustomization> FLocalizationDashboardModule::StartupModule::__anonc6afffad0702()
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — []
78 Возвращает MakeShareable( new FGatherTextFileExtensionStructCustomization())
```

<a id="sym-1055483"></a>

## FLocalizationDashboardModule::StartupModule::__anonc6afffad0802

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardModule.cpp, строка 83 · function

```
TSharedRef<IStructCustomization> FLocalizationDashboardModule::StartupModule::__anonc6afffad0802()
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — []
84 Возвращает MakeShareable( new FGatherTextFromTextFilesConfigurationStructCustomization())
```

<a id="sym-1055484"></a>

## FLocalizationDashboardModule::StartupModule::__anonc6afffad0902

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardModule.cpp, строка 89 · function

```
TSharedRef<IStructCustomization> FLocalizationDashboardModule::StartupModule::__anonc6afffad0902()
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — []
90 Возвращает MakeShareable( new FGatherTextFromPackagesConfigurationStructCustomization())
```

<a id="sym-1055485"></a>

## FLocalizationDashboardModule::StartupModule::__anonc6afffad0a02

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardModule.cpp, строка 95 · function

```
TSharedRef<IStructCustomization> FLocalizationDashboardModule::StartupModule::__anonc6afffad0a02()
```

Лямбда AST · строки 95–97

```
94 Захват лямбды — []
96 Возвращает MakeShareable( new FMetaDataTextKeyPatternStructCustomization())
```

<a id="sym-1055486"></a>

## FLocalizationDashboardModule::StartupModule::__anonc6afffad0b02

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardModule.cpp, строка 101 · function

```
TSharedRef<IStructCustomization> FLocalizationDashboardModule::StartupModule::__anonc6afffad0b02()
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — []
102 Возвращает MakeShareable( new FMetaDataKeyNameStructCustomization())
```

<a id="sym-1055487"></a>

## FLocalizationDashboardModule::StartupModule::__anonc6afffad0c02

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardModule.cpp, строка 107 · function

```
TSharedRef<IStructCustomization> FLocalizationDashboardModule::StartupModule::__anonc6afffad0c02()
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — []
108 Возвращает MakeShareable( new FMetaDataKeyGatherSpecificationStructCustomization())
```

<a id="sym-1055488"></a>

## FLocalizationDashboardModule::StartupModule::__anonc6afffad0d02

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardModule.cpp, строка 113 · function

```
TSharedRef<IStructCustomization> FLocalizationDashboardModule::StartupModule::__anonc6afffad0d02()
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — []
114 Возвращает MakeShareable( new FGatherTextFromMetaDataConfigurationStructCustomization())
```

<a id="sym-1055489"></a>

## FLocalizationDashboardModule::ShutdownModule

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardModule.cpp, строка 121 · function

```
void FLocalizationDashboardModule::ShutdownModule()
```

AST · строки 121–139

```
123 Вызывает FLocalizationDashboard::Terminate()
125 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
126 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("GatherTextFromMetaDataConfiguration")
127 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("MetaDataKeyGatherSpecification")
128 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("MetaDataKeyName")
129 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("MetaDataTextKeyPattern")
130 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("GatherTextFromPackagesConfiguration")
131 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("GatherTextFromTextFilesConfiguration")
132 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("GatherTextFileExtension")
133 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("GatherTextExcludePath")
134 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("GatherTextIncludePath")
135 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("GatherTextSearchDirectory")
136 Вызывает PropertyModule.UnregisterCustomClassLayout("LocalizationTarget")
137 Вызывает PropertyModule.UnregisterCustomClassLayout("LocalizationTargetSet")
138 Вызывает PropertyModule.UnregisterCustomClassLayout("LocalizationDashboardSettings")
```

<a id="sym-1055490"></a>

## FLocalizationDashboardModule::Show

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardModule.cpp, строка 142 · function

```
void FLocalizationDashboardModule::Show()
```

AST · строки 142–149

```
144 Объявляет — FLocalizationDashboard* const LocalizationDashboard = FLocalizationDashboard::Get();
145 Если (LocalizationDashboard)
147   Вызывает LocalizationDashboard->Show()
```

<a id="sym-1055491"></a>

## FLocalizationDashboardModule::GetLocalizationServiceProviders

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardModule.cpp, строка 151 · function

```
const TArray<ILocalizationServiceProvider * > & FLocalizationDashboardModule::GetLocalizationServiceProviders() const
```

Границы Ctags · строки 151–154

```
153 Возвращает ServiceProviders
```

<a id="sym-1055492"></a>

## FLocalizationDashboardModule::GetCurrentLocalizationServiceProvider

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardModule.cpp, строка 156 · function

```
ILocalizationServiceProvider * FLocalizationDashboardModule::GetCurrentLocalizationServiceProvider() const
```

AST · строки 156–169

```
158 Если (CurrentServiceProviderName == NAME_None)
160   Возвращает nullptr
163 Объявляет — auto ServiceProviderNameComparator = [this](ILocalizationServiceProvider* const LSP) -> bool { return LSP ? LSP->GetName() == CurrentServiceProviderName : false; };
167 Объявляет — ILocalizationServiceProvider* const * LSP = ServiceProviders.FindByPredicate(ServiceProviderNameComparator);
168 Возвращает LSP ? *LSP : nullptr
```

<a id="sym-1055493"></a>

## FLocalizationDashboardModule::GetCurrentLocalizationServiceProvider::__anonc6afffad0e02

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardModule.cpp, строка 164 · function

```
bool FLocalizationDashboardModule::GetCurrentLocalizationServiceProvider::__anonc6afffad0e02(ILocalizationServiceProvider* const LSP)
```

Лямбда AST · строки 164–166

```
163 Захват лямбды — [this]
165 Возвращает LSP ? LSP->GetName() == CurrentServiceProviderName : false
```

<a id="sym-1055494"></a>

## IMPLEMENT_MODULE

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardModule.cpp, строка 176 · prototype

```
IMPLEMENT_MODULE(FLocalizationDashboardModule,LocalizationDashboard)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1055495"></a>

## FLocalizationDashboardSettingsDetailCustomization::FLocalizationDashboardSettingsDetailCustomization

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardSettingsDetailCustomization.cpp, строка 35 · function

```
FLocalizationDashboardSettingsDetailCustomization::FLocalizationDashboardSettingsDetailCustomization()
```

AST · строки 35–45

```
36 Инициализирует — : DetailLayoutBuilder(nullptr) , ServiceProviderCategoryBuilder(nullptr)
39 Объявляет — TArray<ILocalizationServiceProvider*> ActualProviders = ILocalizationDashboardModule::Get().GetLocalizationServiceProviders();
40 Перебор — for (ILocalizationServiceProvider* ActualProvider : ActualProviders)
42   Объявляет — TSharedPtr<FLocalizationServiceProviderWrapper> Provider = MakeShareable(new FLocalizationServiceProviderWrapper(ActualProvider));
43   Вызывает Providers.Add(Provider)
```

<a id="sym-1055496"></a>

## FLocalizationDashboardSettingsDetailCustomization::CustomizeDetails

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardSettingsDetailCustomization.cpp, строка 47 · function

```
void FLocalizationDashboardSettingsDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 47–169

```
49 Записывает в DetailLayoutBuilder значение &DetailBuilder
53 Записывает в ServiceProviderCategoryBuilder значение &DetailLayoutBuilder->EditCategory("ServiceProvider", LOCTEXT("LocalizationServiceProvider", "Localization Service Provider"), ECategoryPriority::Important)
54 Объявляет — FDetailWidgetRow& DetailWidgetRow = ServiceProviderCategoryBuilder->AddCustomRow(LOCTEXT("SelectedLocalizationServiceProvider", "Selected Localization Service Provider"));
56 Объявляет — int32 CurrentlySelectedProviderIndex = 0;
58 Цикл — for (int ProviderIndex = 0; ProviderIndex < Providers.Num(); ++ProviderIndex)
60   Объявляет — FName CurrentlySelectedProviderName = ILocalizationServiceModule::Get().GetProvider().GetName();
61   Если (Providers[ProviderIndex].IsValid() && Providers[ProviderIndex]->Provider && Providers[ProviderIndex]->Provider->GetName() == CurrentlySelectedProviderName)
63     Записывает в CurrentlySelectedProviderIndex значение ProviderIndex
64     Выходит из ближайшего цикла или switch — break;
68 Операция — DetailWidgetRow.NameContent() [ SNew(STextBlock) .Font(DetailLayoutBuilder->GetDetailFont()) .Text(LOCTEXT("LocalizationServiceProvider", "Localization Service Provider")) ]
74 Операция — DetailWidgetRow.ValueContent() .MinDesiredWidth(TOptional<float>()) .MaxDesiredWidth(TOptional<float>()) [ SNew(SComboBox< TSharedPtr<FLocalizationServiceProviderWrapper>>) .OptionsSource(&(Providers)) .OnSelectionChanged(this, &FLocalizationDashboardSettingsDetailCustomization::ServiceProviderComboBox_OnSelectionChanged) .OnGenerateWidget(this, &FLocalizationDashboardSettingsDetailCustomization::ServiceProviderComboBox_OnGenerateWidget) .InitiallySelectedItem(Providers[CurrentlySelectedProviderIndex]) .Content() [ SNew(STextBlock) .Font(DetailLayoutBuilder->GetDetailFont()) .Text_Lambda([]() { return ILocalizationServiceModule::Get().GetProvider().GetDisplayName(); }) ] ]
94 Ветка препроцессора — #if LOCALIZATION_SERVICES_WITH_SLATE
95   Объявляет — const ILocalizationServiceProvider& LSP = ILocalizationServiceModule::Get().GetProvider();
96   Если (ServiceProviderCategoryBuilder != nullptr)
98     Вызывает LSP.CustomizeSettingsDetails(*ServiceProviderCategoryBuilder)
105 Объявляет — IDetailCategoryBuilder& SourceControlCategoryBuilder = DetailLayoutBuilder->EditCategory("SourceControl", LOCTEXT("SourceControl", "Revision Control"), ECategoryPriority::Important);
109 Операция — SourceControlCategoryBuilder.AddCustomRow(LOCTEXT("EnableSourceControl", "Enable Revision Control")) .NameContent() [ SNew(STextBlock) .Font(DetailLayoutBuilder->GetDetailFont()) .Text(LOCTEXT("EnableSourceControl", "Enable Revision Control")) .ToolTipText(LOCTEXT("EnableSourceControlToolTip", "Should we use revision control when running the localization commandlets. This will optionally pass \"-EnableSCC\" to the commandlet.")) ] .ValueContent() .MinDesiredWidth(TOptional<float>()) .MaxDesiredWidth(TOptional<float>()) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("EnableSourceControlToolTip", "Should we use revision control when running the localization commandlets. This will optionally pass \"-EnableSCC\" to the commandlet.")) .IsEnabled_Lambda([]() -> bool { return FLocalizationSourceControlSettings::IsSourceControlAvailable(); }) .IsChecked_Lambda([]() -> ECheckBoxState { return FLocalizationSourceControlSettings::IsSourceControlEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([](ECheckBoxState InCheckState) { FLocalizationSourceControlSettings::SetSourceControlEnabled(InCheckState == ECheckBoxState::Checked); }) ]
140 Операция — SourceControlCategoryBuilder.AddCustomRow(LOCTEXT("EnableSourceControlAutoSubmit", "Enable Auto Submit")) .NameContent() [ SNew(STextBlock) .Font(DetailLayoutBuilder->GetDetailFont()) .Text(LOCTEXT("EnableSourceControlAutoSubmit", "Enable Auto Submit")) .ToolTipText(LOCTEXT("EnableSourceControlAutoSubmitToolTip", "Should we automatically submit changed files after running the commandlet. This will optionally pass \"-DisableSCCSubmit\" to the commandlet.")) ] .ValueContent() .MinDesiredWidth(TOptional<float>()) .MaxDesiredWidth(TOptional<float>()) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("EnableSourceControlAutoSubmitToolTip", "Should we automatically submit changed files after running the commandlet. This will optionally pass \"-DisableSCCSubmit\" to the commandlet.")) .IsEnabled_Lambda([]() -> bool { return FLocalizationSourceControlSettings::IsSourceControlAvailable(); }) .IsChecked_Lambda([]() -> ECheckBoxState { return FLocalizationSourceControlSettings::IsSourceControlAutoSubmitEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([](ECheckBoxState InCheckState) { FLocalizationSourceControlSettings::SetSourceControlAutoSubmitEnabled(InCheckState == ECheckBoxState::Checked); }) ]
```

<a id="sym-1055497"></a>

## FLocalizationDashboardSettingsDetailCustomization::CustomizeDetails::__anon9f3b36a40102

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardSettingsDetailCustomization.cpp, строка 88 · function

```
FLocalizationDashboardSettingsDetailCustomization::CustomizeDetails::__anon9f3b36a40102()
```

Лямбда AST · строки 88–90

```
87 Захват лямбды — []
89 Возвращает ILocalizationServiceModule::Get().GetProvider().GetDisplayName()
```

<a id="sym-1055498"></a>

## FLocalizationDashboardSettingsDetailCustomization::CustomizeDetails::__anon9f3b36a40202

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardSettingsDetailCustomization.cpp, строка 124 · function

```
bool FLocalizationDashboardSettingsDetailCustomization::CustomizeDetails::__anon9f3b36a40202()
```

Лямбда AST · строки 124–126

```
123 Захват лямбды — []
125 Возвращает FLocalizationSourceControlSettings::IsSourceControlAvailable()
```

<a id="sym-1055499"></a>

## FLocalizationDashboardSettingsDetailCustomization::CustomizeDetails::__anon9f3b36a40302

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardSettingsDetailCustomization.cpp, строка 128 · function

```
ECheckBoxState FLocalizationDashboardSettingsDetailCustomization::CustomizeDetails::__anon9f3b36a40302()
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — []
129 Возвращает FLocalizationSourceControlSettings::IsSourceControlEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1055500"></a>

## FLocalizationDashboardSettingsDetailCustomization::CustomizeDetails::__anon9f3b36a40402

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardSettingsDetailCustomization.cpp, строка 132 · function

```
FLocalizationDashboardSettingsDetailCustomization::CustomizeDetails::__anon9f3b36a40402(ECheckBoxState InCheckState)
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — []
133 Вызывает FLocalizationSourceControlSettings::SetSourceControlEnabled(InCheckState == ECheckBoxState::Checked)
```

<a id="sym-1055501"></a>

## FLocalizationDashboardSettingsDetailCustomization::CustomizeDetails::__anon9f3b36a40502

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardSettingsDetailCustomization.cpp, строка 155 · function

```
bool FLocalizationDashboardSettingsDetailCustomization::CustomizeDetails::__anon9f3b36a40502()
```

Лямбда AST · строки 155–157

```
154 Захват лямбды — []
156 Возвращает FLocalizationSourceControlSettings::IsSourceControlAvailable()
```

<a id="sym-1055502"></a>

## FLocalizationDashboardSettingsDetailCustomization::CustomizeDetails::__anon9f3b36a40602

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardSettingsDetailCustomization.cpp, строка 159 · function

```
ECheckBoxState FLocalizationDashboardSettingsDetailCustomization::CustomizeDetails::__anon9f3b36a40602()
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — []
160 Возвращает FLocalizationSourceControlSettings::IsSourceControlAutoSubmitEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1055503"></a>

## FLocalizationDashboardSettingsDetailCustomization::CustomizeDetails::__anon9f3b36a40702

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardSettingsDetailCustomization.cpp, строка 163 · function

```
FLocalizationDashboardSettingsDetailCustomization::CustomizeDetails::__anon9f3b36a40702(ECheckBoxState InCheckState)
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — []
164 Вызывает FLocalizationSourceControlSettings::SetSourceControlAutoSubmitEnabled(InCheckState == ECheckBoxState::Checked)
```

<a id="sym-1055504"></a>

## FLocalizationDashboardSettingsDetailCustomization::GetCurrentServiceProviderDisplayName

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardSettingsDetailCustomization.cpp, строка 171 · function

```
FText FLocalizationDashboardSettingsDetailCustomization::GetCurrentServiceProviderDisplayName() const
```

AST · строки 171–175

```
173 Объявляет — const ILocalizationServiceProvider& LSP = ILocalizationServiceModule::Get().GetProvider();
174 Возвращает LSP.GetDisplayName()
```

<a id="sym-1055505"></a>

## FLocalizationDashboardSettingsDetailCustomization::ServiceProviderComboBox_OnGenerateWidget

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardSettingsDetailCustomization.cpp, строка 177 · function

```
TSharedRef<SWidget> FLocalizationDashboardSettingsDetailCustomization::ServiceProviderComboBox_OnGenerateWidget(TSharedPtr<FLocalizationServiceProviderWrapper> LSPWrapper) const
```

AST · строки 177–183

```
179 Объявляет — ILocalizationServiceProvider* LSP = LSPWrapper.IsValid() ? LSPWrapper->Provider : nullptr;
181 Возвращает SNew(STextBlock) .Text(LSP ? LSP->GetDisplayName() : LOCTEXT("NoServiceProviderName", "None"))
```

<a id="sym-1055506"></a>

## FLocalizationDashboardSettingsDetailCustomization::ServiceProviderComboBox_OnSelectionChanged

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardSettingsDetailCustomization.cpp, строка 185 · function

```
void FLocalizationDashboardSettingsDetailCustomization::ServiceProviderComboBox_OnSelectionChanged(TSharedPtr<FLocalizationServiceProviderWrapper> LSPWrapper,ESelectInfo::Type SelectInfo)
```

AST · строки 185–199

```
187 Объявляет — ILocalizationServiceProvider* LSP = LSPWrapper.IsValid() ? LSPWrapper->Provider : nullptr;
189 Объявляет — FName ServiceProviderName = LSP ? LSP->GetName() : FName(TEXT("None"));
190 Вызывает ILocalizationServiceModule::Get().SetProvider(ServiceProviderName)
192 Ветка препроцессора — #if LOCALIZATION_SERVICES_WITH_SLATE
193   Если (LSP && ServiceProviderCategoryBuilder)
195     Вызывает LSP->CustomizeSettingsDetails(*ServiceProviderCategoryBuilder)
198 Вызывает DetailLayoutBuilder->ForceRefreshDetails()
```

<a id="sym-1055507"></a>

## FLocalizationServiceProviderWrapper::FLocalizationServiceProviderWrapper

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardSettingsDetailCustomization.h, строка 19 · function

```
FLocalizationServiceProviderWrapper::FLocalizationServiceProviderWrapper()
```

AST · строки 19–19

```
19 Инициализирует — : Provider(nullptr)
19 Пустое тело функции.
```

<a id="sym-1055508"></a>

## FLocalizationServiceProviderWrapper::FLocalizationServiceProviderWrapper

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardSettingsDetailCustomization.h, строка 20 · function

```
FLocalizationServiceProviderWrapper::FLocalizationServiceProviderWrapper(ILocalizationServiceProvider * const InProvider)
```

AST · строки 20–20

```
20 Инициализирует — : Provider(InProvider)
20 Пустое тело функции.
```

<a id="sym-1055509"></a>

## FLocalizationDashboardSettingsDetailCustomization::FLocalizationDashboardSettingsDetailCustomization

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardSettingsDetailCustomization.h, строка 28 · prototype

```
FLocalizationDashboardSettingsDetailCustomization::FLocalizationDashboardSettingsDetailCustomization()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055495)

<a id="sym-1055510"></a>

## FLocalizationDashboardSettingsDetailCustomization::CustomizeDetails

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardSettingsDetailCustomization.h, строка 29 · prototype

```
void FLocalizationDashboardSettingsDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055496)

<a id="sym-1055511"></a>

## FLocalizationDashboardSettingsDetailCustomization::GetCurrentServiceProviderDisplayName

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardSettingsDetailCustomization.h, строка 32 · prototype

```
FText FLocalizationDashboardSettingsDetailCustomization::GetCurrentServiceProviderDisplayName() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055504)

<a id="sym-1055512"></a>

## FLocalizationDashboardSettingsDetailCustomization::ServiceProviderComboBox_OnGenerateWidget

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardSettingsDetailCustomization.h, строка 33 · prototype

```
TSharedRef<SWidget> FLocalizationDashboardSettingsDetailCustomization::ServiceProviderComboBox_OnGenerateWidget(TSharedPtr<FLocalizationServiceProviderWrapper> LSPWrapper) const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055505)

<a id="sym-1055513"></a>

## FLocalizationDashboardSettingsDetailCustomization::ServiceProviderComboBox_OnSelectionChanged

Source/Editor/LocalizationDashboard/Private/LocalizationDashboardSettingsDetailCustomization.h, строка 34 · prototype

```
void FLocalizationDashboardSettingsDetailCustomization::ServiceProviderComboBox_OnSelectionChanged(TSharedPtr<FLocalizationServiceProviderWrapper> LSPWrapper,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055506)

<a id="sym-1055514"></a>

## __anonbe8a69720111::FLocalizationTargetLoadingPolicyConfig::FLocalizationTargetLoadingPolicyConfig

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 96 · function

```
__anonbe8a69720111::FLocalizationTargetLoadingPolicyConfig::FLocalizationTargetLoadingPolicyConfig(ELocalizationTargetLoadingPolicy InLoadingPolicy,FString InSectionName,FString InKeyName,FString InConfigName,FString InConfigPath)
```

AST · строки 96–105

```
97 Инициализирует — : LoadingPolicy(InLoadingPolicy) , SectionName(MoveTemp(InSectionName)) , KeyName(MoveTemp(InKeyName)) , BaseConfigName(MoveTemp(InConfigName)) , ConfigPath(MoveTemp(InConfigPath))
103 Записывает в DefaultConfigName значение FString::Printf(TEXT("Default%s"), *BaseConfigName)
104 Записывает в DefaultConfigFilePath значение FString::Printf(TEXT("%s%s.ini"), *FPaths::SourceConfigDir(), *DefaultConfigName)
```

<a id="sym-1055515"></a>

## __anonbe8a69720111::__anonbe8a69720202

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 117 · function

```
__anonbe8a69720111::__anonbe8a69720202()
```

Лямбда AST · строки 117–125

```
116 Захват лямбды — []
118 Объявляет — TArray<FLocalizationTargetLoadingPolicyConfig> Array;
119 Вызывает Array.Emplace(ELocalizationTargetLoadingPolicy::Always, TEXT("Internationalization"), TEXT("LocalizationPaths"), TEXT("Engine"), GEngineIni)
120 Вызывает Array.Emplace(ELocalizationTargetLoadingPolicy::Editor, TEXT("Internationalization"), TEXT("LocalizationPaths"), TEXT("Editor"), GEditorIni)
121 Вызывает Array.Emplace(ELocalizationTargetLoadingPolicy::Game, TEXT("Internationalization"), TEXT("LocalizationPaths"), TEXT("Game"), GGameIni)
122 Вызывает Array.Emplace(ELocalizationTargetLoadingPolicy::PropertyNames, TEXT("Internationalization"), TEXT("PropertyNameLocalizationPaths"), TEXT("Editor"), GEditorIni)
123 Вызывает Array.Emplace(ELocalizationTargetLoadingPolicy::ToolTips, TEXT("Internationalization"), TEXT("ToolTipLocalizationPaths"), TEXT("Editor"), GEditorIni)
124 Возвращает Array
```

<a id="sym-1055516"></a>

## FLocalizationTargetDetailCustomization::FLocalizationTargetDetailCustomization

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 128 · function

```
FLocalizationTargetDetailCustomization::FLocalizationTargetDetailCustomization()
```

AST · строки 128–132

```
129 Инициализирует — : DetailLayoutBuilder(nullptr) , NewEntryIndexToBeInitialized(INDEX_NONE)
131 Пустое тело функции.
```

<a id="sym-1055517"></a>

## FLocalizationTargetEditorCommands::FLocalizationTargetEditorCommands

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 137 · function

```
FLocalizationTargetEditorCommands::FLocalizationTargetEditorCommands()
```

AST · строки 137–140

```
138 Инициализирует — : TCommands<FLocalizationTargetEditorCommands>("LocalizationTargetEditor", NSLOCTEXT("Contexts", "LocalizationTargetEditor", "Localization Target Editor"), NAME_None, FAppStyle::GetAppStyleSetName())
139 Пустое тело функции.
```

<a id="sym-1055518"></a>

## FLocalizationTargetEditorCommands::RegisterCommands

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 152 · prototype

```
void FLocalizationTargetEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055519)

Комментарий исходника

```
Initialize commands
```

<a id="sym-1055519"></a>

## FLocalizationTargetEditorCommands::RegisterCommands

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 155 · function

```
void FLocalizationTargetEditorCommands::RegisterCommands()
```

AST · строки 155–165

```
157 Вызывает UI_COMMAND(GatherText, "Gather Text", "Gather text for all languages of this target.", EUserInterfaceActionType::Button, FInputChord())
158 Вызывает UI_COMMAND(ImportTextAllCultures, "Import Text", "Import translations for all languages of this target.", EUserInterfaceActionType::Button, FInputChord())
159 Вызывает UI_COMMAND(ExportTextAllCultures, "Export Text", "Export translations for all languages of this target.", EUserInterfaceActionType::Button, FInputChord())
160 Вызывает UI_COMMAND(ImportDialogueScriptAllCultures, "Import Script", "Import dialogue scripts for all languages of this target.", EUserInterfaceActionType::Button, FInputChord())
161 Вызывает UI_COMMAND(ExportDialogueScriptAllCultures, "Export Script", "Export dialogue scripts for all languages of this target.", EUserInterfaceActionType::Button, FInputChord())
162 Вызывает UI_COMMAND(ImportDialogueAllCultures, "Import Dialogue", "Import dialogue WAV files for all languages of this target.", EUserInterfaceActionType::Button, FInputChord())
163 Вызывает UI_COMMAND(CountWords, "Count Words", "Count translations for all languages of this target.", EUserInterfaceActionType::Button, FInputChord())
164 Вызывает UI_COMMAND(CompileTextAllCultures, "Compile Text", "Compile translations for all languages of this target.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-1055520"></a>

## FLocalizationTargetDetailCustomization::CustomizeDetails

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 167 · function

```
void FLocalizationTargetDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 167–492

```
169 Записывает в DetailLayoutBuilder значение &DetailBuilder
171 Объявляет — TArray< TWeakObjectPtr<UObject> > ObjectsBeingCustomized;
172 Вызывает DetailLayoutBuilder->GetObjectsBeingCustomized(ObjectsBeingCustomized)
173 Записывает в LocalizationTarget значение CastChecked<ULocalizationTarget>(ObjectsBeingCustomized.Top().Get())
174 Записывает в TargetSet значение CastChecked<ULocalizationTargetSet>(LocalizationTarget->GetOuter())
177 Объявляет — const ILocalizationServiceProvider& LSP = ILocalizationServiceModule::Get().GetProvider();
179 Записывает в TargetSettingsPropertyHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULocalizationTarget, Settings))
181 Операция — typedef TFunction<void(const TSharedRef<IPropertyHandle>&, IDetailCategoryBuilder&)> FPropertyCustomizationFunction;
182 Объявляет — TMap<FName, FPropertyCustomizationFunction> PropertyCustomizationMap;
184 Вызывает PropertyCustomizationMap.Add(GET_MEMBER_NAME_CHECKED(FLocalizationTargetSettings, Name), [&](const TSharedRef<IPropertyHandle>& MemberPropertyHandle, IDetailCategoryBuilder& DetailCategoryBuilder) { FDetailWidgetRow& DetailWidgetRow = DetailCategoryBuilder.AddCustomRow( MemberPropertyHandle->GetPropertyDisplayName() ); DetailWidgetRow.NameContent() [ MemberPropertyHandle->CreatePropertyNameWidget() ]; DetailWidgetRow.ValueContent() [ SAssignNew(TargetNameEditableTextBox, SEditableTextBox) .Font(DetailLayoutBuilder->GetDetailFont()) .Text(this, &FLocalizationTargetDetailCustomization::GetTargetName) .RevertTextOnEscape(true) .OnTextChanged(this, &FLocalizationTargetDetailCustomization::OnTargetNameChanged) .OnTextCommitted(this, &FLocalizationTargetDetailCustomization::OnTargetNameCommitted) ]; })
202 Вызывает PropertyCustomizationMap.Add(GET_MEMBER_NAME_CHECKED(FLocalizationTargetSettings, ConflictStatus), [&](const TSharedRef<IPropertyHandle>& MemberPropertyHandle, IDetailCategoryBuilder& DetailCategoryBuilder) { FDetailWidgetRow& StatusRow = DetailCategoryBuilder.AddCustomRow( MemberPropertyHandle->GetPropertyDisplayName() ); StatusRow.NameContent() [ MemberPropertyHandle->CreatePropertyNameWidget() ]; StatusRow.ValueContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SLocalizationTargetStatusButton, *LocalizationTarget) ]; })
217 Вызывает PropertyCustomizationMap.Add(GET_MEMBER_NAME_CHECKED(FLocalizationTargetSettings, TargetDependencies), [&](const TSharedRef<IPropertyHandle>& MemberPropertyHandle, IDetailCategoryBuilder& DetailCategoryBuilder) { const auto& MenuContentLambda = [this]() -> TSharedRef<SWidget> { RebuildTargetsList(); if (TargetDependenciesOptionsList.Num() > 0) { return SNew(SBox) .MaxDesiredHeight(400.0f) .MaxDesiredWidth(300.0f) [ SNew(SListView<ULocalizationTarget*>) .SelectionMode(ESelectionMode::None) .ListItemsSource(&TargetDependenciesOptionsList) .OnGenerateRow(this, &FLocalizationTargetDetailCustomization::OnGenerateTargetRow) ]; } else { return SNullWidget::NullWidget; } }; FDetailWidgetRow& TargetDependenciesRow = DetailCategoryBuilder.AddCustomRow( MemberPropertyHandle->GetPropertyDisplayName() ); TargetDependenciesRow.NameContent() [ MemberPropertyHandle->CreatePropertyNameWidget() ]; TargetDependenciesRow.ValueContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SComboButton) .ContentPadding(FMargin(4.0, 2.0)) .ButtonContent() [ SAssignNew(TargetDependenciesHorizontalBox, SHorizontalBox) ] .HasDownArrow(true) .OnGetMenuContent_Lambda(MenuContentLambda) ]; RebuildTargetDependenciesBox(); })
263 Вызывает PropertyCustomizationMap.Add(GET_MEMBER_NAME_CHECKED(FLocalizationTargetSettings, NativeCultureIndex), [&](const TSharedRef<IPropertyHandle>& MemberPropertyHandle, IDetailCategoryBuilder& DetailCategoryBuilder) { NativeCultureIndexPropertyHandle = MemberPropertyHandle; })
268 Вызывает PropertyCustomizationMap.Add(GET_MEMBER_NAME_CHECKED(FLocalizationTargetSettings, SupportedCulturesStatistics), [&](const TSharedRef<IPropertyHandle>& MemberPropertyHandle, IDetailCategoryBuilder& DetailCategoryBuilder) { SupportedCulturesStatisticsPropertyHandle = MemberPropertyHandle; SupportedCulturesStatisticsPropertyHandle_OnNumElementsChanged = FSimpleDelegate::CreateSP(this, &FLocalizationTargetDetailCustomization::RebuildListedCulturesList); SupportedCulturesStatisticsPropertyHandle->AsArray()->SetOnNumElementsChanged(SupportedCulturesStatisticsPropertyHandle_OnNumElementsChanged); FLocalizationTargetEditorCommands::Register(); auto Commands = FLocalizationTargetEditorCommands::Get(); const TSharedRef< FUICommandList > CommandList = MakeShareable(new FUICommandList); // Let the localization service extend this toolbar TSharedRef<FExtender> LocalizationServiceExtender = MakeShareable(new FExtender); #if LOCALIZATION_SERVICES_WITH_SLATE if (LocalizationTarget.IsValid() && ILocalizationServiceModule::Get().IsEnabled()) { LSP.CustomizeTargetToolbar(LocalizationServiceExtender, LocalizationTarget); } #endif FToolBarBuilder ToolBarBuilder(CommandList, FMultiBoxCustomization::AllowCustomization("LocalizationTargetEditor"), LocalizationServiceExtender); TAttribute<FText> GatherToolTipTextAttribute = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda([this]() -> FText { return CanGatherText() ? FLocalizationTargetEditorCommands::Get().GatherText->GetDescription() : LOCTEXT("GatherDisabledToolTip", "Must have a native language specified in order to gather."); })); CommandList->MapAction(FLocalizationTargetEditorCommands::Get().GatherText, FExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::GatherText), FCanExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::CanGatherText)); ToolBarBuilder.AddToolBarButton(FLocalizationTargetEditorCommands::Get().GatherText, NAME_None, TAttribute<FText>(), GatherToolTipTextAttribute, FSlateIcon(FAppStyle::GetAppStyleSetName(), "LocalizationTargetEditor.GatherText")); CommandList->MapAction(FLocalizationTargetEditorCommands::Get().ImportTextAllCultures, FExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::ImportTextAllCultures), FCanExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::CanImportTextAllCultures)); ToolBarBuilder.AddToolBarButton(FLocalizationTargetEditorCommands::Get().ImportTextAllCultures, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LocalizationTargetEditor.ImportTextAllCultures")); CommandList->MapAction(FLocalizationTargetEditorCommands::Get().ExportTextAllCultures, FExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::ExportTextAllCultures), FCanExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::CanExportTextAllCultures)); ToolBarBuilder.AddToolBarButton(FLocalizationTargetEditorCommands::Get().ExportTextAllCultures, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LocalizationTargetEditor.ExportTextAllCultures")); CommandList->MapAction(FLocalizationTargetEditorCommands::Get().ImportDialogueScriptAllCultures, FExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::ImportDialogueScriptAllCultures), FCanExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::CanImportDialogueScriptAllCultures)); ToolBarBuilder.AddToolBarButton(FLocalizationTargetEditorCommands::Get().ImportDialogueScriptAllCultures, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LocalizationTargetEditor.ImportDialogueScriptAllCultures")); CommandList->MapAction(FLocalizationTargetEditorCommands::Get().ExportDialogueScriptAllCultures, FExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::ExportDialogueScriptAllCultures), FCanExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::CanExportDialogueScriptAllCultures)); ToolBarBuilder.AddToolBarButton(FLocalizationTargetEditorCommands::Get().ExportDialogueScriptAllCultures, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LocalizationTargetEditor.ExportDialogueScriptAllCultures")); CommandList->MapAction(FLocalizationTargetEditorCommands::Get().ImportDialogueAllCultures, FExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::ImportDialogueAllCultures), FCanExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::CanImportDialogueAllCultures)); ToolBarBuilder.AddToolBarButton(FLocalizationTargetEditorCommands::Get().ImportDialogueAllCultures, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LocalizationTargetEditor.ImportDialogueAllCultures")); CommandList->MapAction(FLocalizationTargetEditorCommands::Get().CountWords, FExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::CountWords), FCanExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::CanCountWords)); ToolBarBuilder.AddToolBarButton(FLocalizationTargetEditorCommands::Get().CountWords, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LocalizationTargetEditor.CountWords")); CommandList->MapAction(FLocalizationTargetEditorCommands::Get().CompileTextAllCultures, FExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::CompileTextAllCultures), FCanExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::CanCompileTextAllCultures)); ToolBarBuilder.AddToolBarButton(FLocalizationTargetEditorCommands::Get().CompileTextAllCultures, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LocalizationTargetEditor.CompileTextAllCultures")); if (ILocalizationServiceModule::Get().IsEnabled()) { ToolBarBuilder.BeginSection("LocalizationService"); ToolBarBuilder.EndSection(); } BuildListedCulturesList(); DetailCategoryBuilder.AddCustomRow( SupportedCulturesStatisticsPropertyHandle->GetPropertyDisplayName() ) .WholeRowContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ ToolBarBuilder.MakeWidget() ] +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(SupportedCultureListView, SListView< TSharedPtr<IPropertyHandle> >) .OnGenerateRow(this, &FLocalizationTargetDetailCustomization::OnGenerateCultureRow) .ListItemsSource(&ListedCultureStatisticProperties) .SelectionMode(ESelectionMode::None) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column("IsNative") .DefaultLabel( NSLOCTEXT("LocalizationCulture", "IsNativeColumnLabel", "Native")) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .FillWidth(0.1f) +SHeaderRow::Column("Culture") .DefaultLabel( NSLOCTEXT("LocalizationCulture", "CultureColumnLabel", "Language")) .HAlignHeader(HAlign_Fill) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Center) .FillWidth(0.2f) +SHeaderRow::Column("WordCount") .DefaultLabel( NSLOCTEXT("LocalizationCulture", "WordCountColumnLabel", "Word Count")) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Center) .FillWidth(0.4f) +SHeaderRow::Column("Actions") .DefaultLabel( NSLOCTEXT("LocalizationCulture", "ActionsColumnLabel", "Actions")) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .FillWidth(0.3f) ) ] +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) [ SAssignNew(NoSupportedCulturesErrorText, SErrorText) ] +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) [ SAssignNew(AddNewSupportedCultureComboButton, SComboButton) .ButtonContent() [ SNew(STextBlock) .Text(NSLOCTEXT("LocalizationCulture", "AddNewCultureButtonLabel", "Add New Language")) ] .MenuContent() [ SNew(SBox) .MaxDesiredHeight(400.0f) .MaxDesiredWidth(300.0f) [ SAssignNew(SupportedCulturePicker, SCulturePicker) .OnSelectionChanged(this, &FLocalizationTargetDetailCustomization::OnNewSupportedCultureSelected) .IsCulturePickable(this, &FLocalizationTargetDetailCustomization::IsCultureSelectableAsSupported) ] ] ] ]; })
403 Объявляет — IDetailCategoryBuilder& DetailCategoryBuilder = DetailBuilder.EditCategory("Target", LOCTEXT("TargetCategoryLabel","Target"), ECategoryPriority::Variable);
407 Объявляет — FStructProperty* const SettingsStructProperty = CastFieldChecked<FStructProperty>(TargetSettingsPropertyHandle->GetProperty());
408 Цикл — for (TFieldIterator<FProperty> Iterator(SettingsStructProperty->Struct); Iterator; ++Iterator)
410   Объявляет — FProperty* const MemberProperty = *Iterator;
412   Если (!MemberProperty->HasAnyPropertyFlags(CPF_Edit))
414     Переходит к следующей итерации — continue;
417   Объявляет — const FName PropertyName = MemberProperty->GetFName();
418   Объявляет — const TSharedPtr<IPropertyHandle> MemberPropertyHandle = TargetSettingsPropertyHandle->GetChildHandle(PropertyName);
419   Если (MemberPropertyHandle.IsValid() && MemberPropertyHandle->IsValidHandle())
421     Объявляет — static const FName ShowOnlyInners("ShowOnlyInnerProperties");
423     Объявляет — const FName CategoryName = FObjectEditorUtils::GetCategoryFName(MemberProperty);
424     Объявляет — IDetailCategoryBuilder& DetailCategoryBuilder = DetailBuilder.EditCategory(CategoryName);
426     Объявляет — const auto* const Function = PropertyCustomizationMap.Find(PropertyName);
427     Если (Function)
429       Вызывает MemberPropertyHandle->MarkHiddenByCustomization()
430       Вызывает (*Function)(MemberPropertyHandle.ToSharedRef(), DetailCategoryBuilder)
432     Иначе
432       Если (MemberPropertyHandle->HasMetaData(ShowOnlyInners))
435         Вызывает MemberPropertyHandle->MarkHiddenByCustomization()
437         Объявляет — uint32 NumChildProperties = 0;
438         Вызывает MemberPropertyHandle->GetNumChildren(NumChildProperties)
440         Цикл — for (uint32 ChildPropertyIndex = 0; ChildPropertyIndex < NumChildProperties; ++ChildPropertyIndex)
442           Объявляет — const TSharedPtr<IPropertyHandle> ChildPropertyHandle = MemberPropertyHandle->GetChildHandle(ChildPropertyIndex);
443           Если (ChildPropertyHandle.IsValid() && ChildPropertyHandle->IsValidHandle())
445             Вызывает DetailCategoryBuilder.AddProperty(ChildPropertyHandle)
453 Объявляет — IDetailCategoryBuilder& DetailCategoryBuilder = DetailBuilder.EditCategory("Target");
454 Объявляет — FDetailWidgetRow& DetailWidgetRow = DetailCategoryBuilder.AddCustomRow(LOCTEXT("LocalizationTargetLoadingPolicyRowFilterString", "Loading Policy"));
456 Объявляет — static const TArray< TSharedPtr<ELocalizationTargetLoadingPolicy> > LoadingPolicies = []() { UEnum* const LoadingPolicyEnum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/Localization.ELocalizationTargetLoadingPolicy")); TArray< TSharedPtr<ELocalizationTargetLoadingPolicy> > Array; for (int32 i = 0; i < LoadingPolicyEnum->NumEnums() - 1; ++i) { Array.Add( MakeShareable( new ELocalizationTargetLoadingPolicy(static_cast<ELocalizationTargetLoadingPolicy>(i)) ) ); } return Array; }();
467 Операция — DetailWidgetRow.NameContent() [ SNew(STextBlock) .Font(DetailLayoutBuilder->GetDetailFont()) .Text(LOCTEXT("LocalizationTargetLoadingPolicyRowName", "Loading Policy")) ]
473 Операция — DetailWidgetRow.ValueContent() [ SNew(SComboBox< TSharedPtr<ELocalizationTargetLoadingPolicy> >) .OptionsSource(&LoadingPolicies) .OnSelectionChanged(this, &FLocalizationTargetDetailCustomization::OnLoadingPolicySelectionChanged) .OnGenerateWidget(this, &FLocalizationTargetDetailCustomization::GenerateWidgetForLoadingPolicy) .InitiallySelectedItem(LoadingPolicies[static_cast<int32>(GetLoadingPolicy())]) .Content() [ SNew(STextBlock) .Font(DetailLayoutBuilder->GetDetailFont()) .Text_Lambda([this]() { UEnum* const LoadingPolicyEnum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/Localization.ELocalizationTargetLoadingPolicy")); return LoadingPolicyEnum->GetDisplayNameTextByValue(static_cast<int64>(GetLoadingPolicy())); }) ] ]
```

<a id="sym-1055521"></a>

## FLocalizationTargetDetailCustomization::CustomizeDetails::__anonbe8a69720302

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 185 · function

```
FLocalizationTargetDetailCustomization::CustomizeDetails::__anonbe8a69720302(const TSharedRef<IPropertyHandle>& MemberPropertyHandle, IDetailCategoryBuilder& DetailCategoryBuilder)
```

Лямбда AST · строки 185–200

```
184 Захват лямбды — [&]
186 Объявляет — FDetailWidgetRow& DetailWidgetRow = DetailCategoryBuilder.AddCustomRow( MemberPropertyHandle->GetPropertyDisplayName() );
187 Операция — DetailWidgetRow.NameContent() [ MemberPropertyHandle->CreatePropertyNameWidget() ]
191 Операция — DetailWidgetRow.ValueContent() [ SAssignNew(TargetNameEditableTextBox, SEditableTextBox) .Font(DetailLayoutBuilder->GetDetailFont()) .Text(this, &FLocalizationTargetDetailCustomization::GetTargetName) .RevertTextOnEscape(true) .OnTextChanged(this, &FLocalizationTargetDetailCustomization::OnTargetNameChanged) .OnTextCommitted(this, &FLocalizationTargetDetailCustomization::OnTargetNameCommitted) ]
```

<a id="sym-1055522"></a>

## FLocalizationTargetDetailCustomization::CustomizeDetails::__anonbe8a69720402

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 203 · function

```
FLocalizationTargetDetailCustomization::CustomizeDetails::__anonbe8a69720402(const TSharedRef<IPropertyHandle>& MemberPropertyHandle, IDetailCategoryBuilder& DetailCategoryBuilder)
```

Лямбда AST · строки 203–215

```
202 Захват лямбды — [&]
204 Объявляет — FDetailWidgetRow& StatusRow = DetailCategoryBuilder.AddCustomRow( MemberPropertyHandle->GetPropertyDisplayName() );
205 Операция — StatusRow.NameContent() [ MemberPropertyHandle->CreatePropertyNameWidget() ]
209 Операция — StatusRow.ValueContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SLocalizationTargetStatusButton, *LocalizationTarget) ]
```

<a id="sym-1055523"></a>

## FLocalizationTargetDetailCustomization::CustomizeDetails::__anonbe8a69720502

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 218 · function

```
FLocalizationTargetDetailCustomization::CustomizeDetails::__anonbe8a69720502(const TSharedRef<IPropertyHandle>& MemberPropertyHandle, IDetailCategoryBuilder& DetailCategoryBuilder)
```

Лямбда AST · строки 218–261

```
217 Захват лямбды — [&]
219 Объявляет — const auto& MenuContentLambda = [this]() -> TSharedRef<SWidget> { RebuildTargetsList(); if (TargetDependenciesOptionsList.Num() > 0) { return SNew(SBox) .MaxDesiredHeight(400.0f) .MaxDesiredWidth(300.0f) [ SNew(SListView<ULocalizationTarget*>) .SelectionMode(ESelectionMode::None) .ListItemsSource(&TargetDependenciesOptionsList) .OnGenerateRow(this, &FLocalizationTargetDetailCustomization::OnGenerateTargetRow) ]; } else { return SNullWidget::NullWidget; } };
241 Объявляет — FDetailWidgetRow& TargetDependenciesRow = DetailCategoryBuilder.AddCustomRow( MemberPropertyHandle->GetPropertyDisplayName() );
242 Операция — TargetDependenciesRow.NameContent() [ MemberPropertyHandle->CreatePropertyNameWidget() ]
246 Операция — TargetDependenciesRow.ValueContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SComboButton) .ContentPadding(FMargin(4.0, 2.0)) .ButtonContent() [ SAssignNew(TargetDependenciesHorizontalBox, SHorizontalBox) ] .HasDownArrow(true) .OnGetMenuContent_Lambda(MenuContentLambda) ]
260 Вызывает RebuildTargetDependenciesBox()
```

<a id="sym-1055524"></a>

## FLocalizationTargetDetailCustomization::CustomizeDetails::__anonbe8a69720502::__anonbe8a69720602

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 220 · function

```
TSharedRef<SWidget> FLocalizationTargetDetailCustomization::CustomizeDetails::__anonbe8a69720502::__anonbe8a69720602()
```

Лямбда AST · строки 220–239

```
219 Захват лямбды — [this]
221 Вызывает RebuildTargetsList()
223 Если (TargetDependenciesOptionsList.Num() > 0)
225   Возвращает SNew(SBox) .MaxDesiredHeight(400.0f) .MaxDesiredWidth(300.0f) [ SNew(SListView<ULocalizationTarget*>) .SelectionMode(ESelectionMode::None) .ListItemsSource(&TargetDependenciesOptionsList) .OnGenerateRow(this, &FLocalizationTargetDetailCustomization::OnGenerateTargetRow) ]
235 Иначе
237   Возвращает SNullWidget::NullWidget
```

<a id="sym-1055525"></a>

## FLocalizationTargetDetailCustomization::CustomizeDetails::__anonbe8a69720702

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 264 · function

```
FLocalizationTargetDetailCustomization::CustomizeDetails::__anonbe8a69720702(const TSharedRef<IPropertyHandle>& MemberPropertyHandle, IDetailCategoryBuilder& DetailCategoryBuilder)
```

Лямбда AST · строки 264–266

```
263 Захват лямбды — [&]
265 Записывает в NativeCultureIndexPropertyHandle значение MemberPropertyHandle
```

<a id="sym-1055526"></a>

## FLocalizationTargetDetailCustomization::CustomizeDetails::__anonbe8a69720802

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 269 · function

```
FLocalizationTargetDetailCustomization::CustomizeDetails::__anonbe8a69720802(const TSharedRef<IPropertyHandle>& MemberPropertyHandle, IDetailCategoryBuilder& DetailCategoryBuilder)
```

Лямбда AST · строки 269–399

```
268 Захват лямбды — [&]
271 Записывает в SupportedCulturesStatisticsPropertyHandle значение MemberPropertyHandle
273 Записывает в SupportedCulturesStatisticsPropertyHandle_OnNumElementsChanged значение FSimpleDelegate::CreateSP(this, &FLocalizationTargetDetailCustomization::RebuildListedCulturesList)
274 Вызывает SupportedCulturesStatisticsPropertyHandle->AsArray()->SetOnNumElementsChanged(SupportedCulturesStatisticsPropertyHandle_OnNumElementsChanged)
276 Вызывает FLocalizationTargetEditorCommands::Register()
277 Объявляет — auto Commands = FLocalizationTargetEditorCommands::Get();
278 Объявляет — const TSharedRef< FUICommandList > CommandList = MakeShareable(new FUICommandList);
280 Объявляет — TSharedRef<FExtender> LocalizationServiceExtender = MakeShareable(new FExtender);
281 Ветка препроцессора — #if LOCALIZATION_SERVICES_WITH_SLATE
282   Если (LocalizationTarget.IsValid() && ILocalizationServiceModule::Get().IsEnabled())
284     Вызывает LSP.CustomizeTargetToolbar(LocalizationServiceExtender, LocalizationTarget)
287 Объявляет — FToolBarBuilder ToolBarBuilder(CommandList, FMultiBoxCustomization::AllowCustomization("LocalizationTargetEditor"), LocalizationServiceExtender);
289 Объявляет — TAttribute<FText> GatherToolTipTextAttribute = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda([this]() -> FText { return CanGatherText() ? FLocalizationTargetEditorCommands::Get().GatherText->GetDescription() : LOCTEXT("GatherDisabledToolTip", "Must have a native language specified in order to gather."); }));
293 Вызывает CommandList->MapAction(FLocalizationTargetEditorCommands::Get().GatherText, FExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::GatherText), FCanExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::CanGatherText))
294 Вызывает ToolBarBuilder.AddToolBarButton(FLocalizationTargetEditorCommands::Get().GatherText, NAME_None, TAttribute<FText>(), GatherToolTipTextAttribute, FSlateIcon(FAppStyle::GetAppStyleSetName(), "LocalizationTargetEditor.GatherText"))
296 Вызывает CommandList->MapAction(FLocalizationTargetEditorCommands::Get().ImportTextAllCultures, FExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::ImportTextAllCultures), FCanExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::CanImportTextAllCultures))
297 Вызывает ToolBarBuilder.AddToolBarButton(FLocalizationTargetEditorCommands::Get().ImportTextAllCultures, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LocalizationTargetEditor.ImportTextAllCultures"))
299 Вызывает CommandList->MapAction(FLocalizationTargetEditorCommands::Get().ExportTextAllCultures, FExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::ExportTextAllCultures), FCanExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::CanExportTextAllCultures))
300 Вызывает ToolBarBuilder.AddToolBarButton(FLocalizationTargetEditorCommands::Get().ExportTextAllCultures, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LocalizationTargetEditor.ExportTextAllCultures"))
302 Вызывает CommandList->MapAction(FLocalizationTargetEditorCommands::Get().ImportDialogueScriptAllCultures, FExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::ImportDialogueScriptAllCultures), FCanExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::CanImportDialogueScriptAllCultures))
303 Вызывает ToolBarBuilder.AddToolBarButton(FLocalizationTargetEditorCommands::Get().ImportDialogueScriptAllCultures, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LocalizationTargetEditor.ImportDialogueScriptAllCultures"))
305 Вызывает CommandList->MapAction(FLocalizationTargetEditorCommands::Get().ExportDialogueScriptAllCultures, FExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::ExportDialogueScriptAllCultures), FCanExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::CanExportDialogueScriptAllCultures))
306 Вызывает ToolBarBuilder.AddToolBarButton(FLocalizationTargetEditorCommands::Get().ExportDialogueScriptAllCultures, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LocalizationTargetEditor.ExportDialogueScriptAllCultures"))
308 Вызывает CommandList->MapAction(FLocalizationTargetEditorCommands::Get().ImportDialogueAllCultures, FExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::ImportDialogueAllCultures), FCanExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::CanImportDialogueAllCultures))
309 Вызывает ToolBarBuilder.AddToolBarButton(FLocalizationTargetEditorCommands::Get().ImportDialogueAllCultures, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LocalizationTargetEditor.ImportDialogueAllCultures"))
311 Вызывает CommandList->MapAction(FLocalizationTargetEditorCommands::Get().CountWords, FExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::CountWords), FCanExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::CanCountWords))
312 Вызывает ToolBarBuilder.AddToolBarButton(FLocalizationTargetEditorCommands::Get().CountWords, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LocalizationTargetEditor.CountWords"))
314 Вызывает CommandList->MapAction(FLocalizationTargetEditorCommands::Get().CompileTextAllCultures, FExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::CompileTextAllCultures), FCanExecuteAction::CreateSP(this, &FLocalizationTargetDetailCustomization::CanCompileTextAllCultures))
315 Вызывает ToolBarBuilder.AddToolBarButton(FLocalizationTargetEditorCommands::Get().CompileTextAllCultures, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LocalizationTargetEditor.CompileTextAllCultures"))
317 Если (ILocalizationServiceModule::Get().IsEnabled())
319   Вызывает ToolBarBuilder.BeginSection("LocalizationService")
320   Вызывает ToolBarBuilder.EndSection()
323 Вызывает BuildListedCulturesList()
325 Операция — DetailCategoryBuilder.AddCustomRow( SupportedCulturesStatisticsPropertyHandle->GetPropertyDisplayName() ) .WholeRowContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ ToolBarBuilder.MakeWidget() ] +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(SupportedCultureListView, SListView< TSharedPtr<IPropertyHandle> >) .OnGenerateRow(this, &FLocalizationTargetDetailCustomization::OnGenerateCultureRow) .ListItemsSource(&ListedCultureStatisticProperties) .SelectionMode(ESelectionMode::None) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column("IsNative") .DefaultLabel( NSLOCTEXT("LocalizationCulture", "IsNativeColumnLabel", "Native")) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .FillWidth(0.1f) +SHeaderRow::Column("Culture") .DefaultLabel( NSLOCTEXT("LocalizationCulture", "CultureColumnLabel", "Language")) .HAlignHeader(HAlign_Fill) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Center) .FillWidth(0.2f) +SHeaderRow::Column("WordCount") .DefaultLabel( NSLOCTEXT("LocalizationCulture", "WordCountColumnLabel", "Word Count")) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Center) .FillWidth(0.4f) +SHeaderRow::Column("Actions") .DefaultLabel( NSLOCTEXT("LocalizationCulture", "ActionsColumnLabel", "Actions")) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .FillWidth(0.3f) ) ] +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) [ SAssignNew(NoSupportedCulturesErrorText, SErrorText) ] +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) [ SAssignNew(AddNewSupportedCultureComboButton, SComboButton) .ButtonContent() [ SNew(STextBlock) .Text(NSLOCTEXT("LocalizationCulture", "AddNewCultureButtonLabel", "Add New Language")) ] .MenuContent() [ SNew(SBox) .MaxDesiredHeight(400.0f) .MaxDesiredWidth(300.0f) [ SAssignNew(SupportedCulturePicker, SCulturePicker) .OnSelectionChanged(this, &FLocalizationTargetDetailCustomization::OnNewSupportedCultureSelected) .IsCulturePickable(this, &FLocalizationTargetDetailCustomization::IsCultureSelectableAsSupported) ] ] ] ]
```

<a id="sym-1055527"></a>

## FLocalizationTargetDetailCustomization::CustomizeDetails::__anonbe8a69720802::__anonbe8a69720902

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 290 · function

```
FText FLocalizationTargetDetailCustomization::CustomizeDetails::__anonbe8a69720802::__anonbe8a69720902()
```

Лямбда AST · строки 290–292

```
289 Захват лямбды — [this]
291 Возвращает CanGatherText() ? FLocalizationTargetEditorCommands::Get().GatherText->GetDescription() : LOCTEXT("GatherDisabledToolTip", "Must have a native language specified in order to gather.")
```

<a id="sym-1055528"></a>

## FLocalizationTargetDetailCustomization::CustomizeDetails::__anonbe8a69720a02

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 457 · function

```
FLocalizationTargetDetailCustomization::CustomizeDetails::__anonbe8a69720a02()
```

Лямбда AST · строки 457–465

```
456 Захват лямбды — []
458 Объявляет — UEnum* const LoadingPolicyEnum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/Localization.ELocalizationTargetLoadingPolicy"));
459 Объявляет — TArray< TSharedPtr<ELocalizationTargetLoadingPolicy> > Array;
460 Цикл — for (int32 i = 0; i < LoadingPolicyEnum->NumEnums() - 1; ++i)
462   Вызывает Array.Add( MakeShareable( new ELocalizationTargetLoadingPolicy(static_cast<ELocalizationTargetLoadingPolicy>(i)) ) )
464 Возвращает Array
```

<a id="sym-1055529"></a>

## FLocalizationTargetDetailCustomization::CustomizeDetails::__anonbe8a69720b02

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 485 · function

```
FLocalizationTargetDetailCustomization::CustomizeDetails::__anonbe8a69720b02()
```

Лямбда AST · строки 485–488

```
484 Захват лямбды — [this]
486 Объявляет — UEnum* const LoadingPolicyEnum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/Localization.ELocalizationTargetLoadingPolicy"));
487 Возвращает LoadingPolicyEnum->GetDisplayNameTextByValue(static_cast<int64>(GetLoadingPolicy()))
```

<a id="sym-1055530"></a>

## FLocalizationTargetDetailCustomization::GetTargetSettings

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 494 · function

```
FLocalizationTargetSettings * FLocalizationTargetDetailCustomization::GetTargetSettings() const
```

AST · строки 494–497

```
496 Возвращает LocalizationTarget.IsValid() ? &(LocalizationTarget->Settings) : nullptr
```

<a id="sym-1055531"></a>

## FLocalizationTargetDetailCustomization::GetTargetSettingsPropertyHandle

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 499 · function

```
TSharedPtr<IPropertyHandle> FLocalizationTargetDetailCustomization::GetTargetSettingsPropertyHandle() const
```

AST · строки 499–502

```
501 Возвращает TargetSettingsPropertyHandle
```

<a id="sym-1055532"></a>

## FLocalizationTargetDetailCustomization::GetTargetName

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 504 · function

```
FText FLocalizationTargetDetailCustomization::GetTargetName() const
```

AST · строки 504–511

```
506 Если (LocalizationTarget.IsValid())
508   Возвращает FText::FromString(LocalizationTarget->Settings.Name)
510 Возвращает FText::GetEmpty()
```

<a id="sym-1055533"></a>

## FLocalizationTargetDetailCustomization::IsTargetNameUnique

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 513 · function

```
bool FLocalizationTargetDetailCustomization::IsTargetNameUnique(const FString & Name) const
```

AST · строки 513–534

```
515 Объявляет — TArray<ULocalizationTarget*> AllLocalizationTargets;
516 Объявляет — ULocalizationTargetSet* EngineTargetSet = ULocalizationSettings::GetEngineTargetSet();
517 Если (EngineTargetSet != TargetSet)
519   Вызывает AllLocalizationTargets.Append(EngineTargetSet->TargetObjects)
521 Вызывает AllLocalizationTargets.Append(TargetSet->TargetObjects)
523 Перебор — for (ULocalizationTarget* const TargetObject : AllLocalizationTargets)
525   Если (TargetObject != LocalizationTarget)
527     Если (TargetObject->Settings.Name == LocalizationTarget->Settings.Name)
529       Возвращает false
533 Возвращает true
```

<a id="sym-1055534"></a>

## FLocalizationTargetDetailCustomization::OnTargetNameChanged

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 536 · function

```
void FLocalizationTargetDetailCustomization::OnTargetNameChanged(const FText & NewText)
```

AST · строки 536–558

```
538 Объявляет — const FString& NewName = NewText.ToString();
542 Объявляет — FText Error;
543 Если (!FPaths::ValidatePath(NewName, &Error))
545   Вызывает TargetNameEditableTextBox->SetError(Error)
546   Завершает вызов без значения
550 Если (!IsTargetNameUnique(NewName))
552   Вызывает TargetNameEditableTextBox->SetError(LOCTEXT("DuplicateTargetNameError", "Target name must be unique."))
553   Завершает вызов без значения
557 Вызывает TargetNameEditableTextBox->SetError(FText::GetEmpty())
```

<a id="sym-1055535"></a>

## FLocalizationTargetDetailCustomization::OnTargetNameCommitted

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 560 · function

```
void FLocalizationTargetDetailCustomization::OnTargetNameCommitted(const FText & NewText,ETextCommit::Type Type)
```

AST · строки 560–594

```
563 Если (!IsTargetNameUnique(NewText.ToString()))
565   Завершает вызов без значения
568 Если (TargetSettingsPropertyHandle.IsValid() && TargetSettingsPropertyHandle->IsValidHandle())
570   Объявляет — FLocalizationTargetSettings* const TargetSettings = GetTargetSettings();
571   Если (TargetSettings)
574     Если (TargetSettings->Name == NewText.ToString())
576       Завершает вызов без значения
579     Объявляет — const TSharedPtr<IPropertyHandle> TargetNamePropertyHandle = TargetSettingsPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLocalizationTargetSettings, Name));
581     Если (TargetNamePropertyHandle.IsValid() && TargetNamePropertyHandle->IsValidHandle())
583       Вызывает TargetNamePropertyHandle->NotifyPreChange()
586     Вызывает LocalizationTarget->RenameTargetAndFiles(NewText.ToString())
588     Если (TargetNamePropertyHandle.IsValid() && TargetNamePropertyHandle->IsValidHandle())
590       Вызывает TargetNamePropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-1055536"></a>

## FLocalizationTargetDetailCustomization::GetLoadingPolicy

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 596 · function

```
ELocalizationTargetLoadingPolicy FLocalizationTargetDetailCustomization::GetLoadingPolicy() const
```

AST · строки 596–612

```
598 Объявляет — const FString DataDirectory = LocalizationConfigurationScript::GetDataDirectory(LocalizationTarget.Get());
600 Перебор — for (const FLocalizationTargetLoadingPolicyConfig& LoadingPolicyConfig : LoadingPolicyConfigs)
602   Объявляет — TArray<FString> LocalizationPaths;
603   Вызывает GConfig->GetArray(*LoadingPolicyConfig.SectionName, *LoadingPolicyConfig.KeyName, LocalizationPaths, LoadingPolicyConfig.ConfigPath)
605   Если (LocalizationPaths.Contains(DataDirectory))
607     Возвращает LoadingPolicyConfig.LoadingPolicy
611 Возвращает ELocalizationTargetLoadingPolicy::Never
```

<a id="sym-1055537"></a>

## FLocalizationTargetDetailCustomization::SetLoadingPolicy

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 614 · function

```
void FLocalizationTargetDetailCustomization::SetLoadingPolicy(const ELocalizationTargetLoadingPolicy LoadingPolicy)
```

AST · строки 614–733

```
616 Объявляет — const FString DataDirectory = LocalizationConfigurationScript::GetDataDirectory(LocalizationTarget.Get());
617 Объявляет — const FString CollapsedDataDirectory = FConfigValue::CollapseValue(DataDirectory);
619 Операция — enum class EDefaultConfigOperation : uint8 { AddExclusion, RemoveExclusion, AddAddition, RemoveAddition, }
627 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
629 Объявляет — auto ProcessDefaultConfigOperation = [&](const FLocalizationTargetLoadingPolicyConfig& LoadingPolicyConfig, const EDefaultConfigOperation OperationToPerform) { // We test the coalesced config data first, as we may be inheriting this target path from a base config. TArray<FString> LocalizationPaths; GConfig->GetArray(*LoadingPolicyConfig.SectionName, *LoadingPolicyConfig.KeyName, LocalizationPaths, LoadingPolicyConfig.ConfigPath); const bool bHasTargetPath = LocalizationPaths.Contains(DataDirectory); // Work out whether we need to do work with the default config... switch (OperationToPerform) { case EDefaultConfigOperation::AddExclusion: case EDefaultConfigOperation::RemoveAddition: if (!bHasTargetPath) { return; // No point removing a target that doesn't exist } break; case EDefaultConfigOperation::AddAddition: case EDefaultConfigOperation::RemoveExclusion: if (bHasTargetPath) { return; // No point adding a target that already exists } break; default: break; } FConfigFile IniFile; FConfigCacheIni::LoadLocalIniFile(IniFile, *LoadingPolicyConfig.DefaultConfigName, /*bIsBaseIniName*/false); switch (OperationToPerform) { case EDefaultConfigOperation::AddExclusion: IniFile.AddToSection(*LoadingPolicyConfig.SectionName, *FString::Printf(TEXT("-%s"), *LoadingPolicyConfig.KeyName), *CollapsedDataDirectory); break; case EDefaultConfigOperation::RemoveExclusion: IniFile.RemoveFromSection(*LoadingPolicyConfig.SectionName, *FString::Printf(TEXT("-%s"), *LoadingPolicyConfig.KeyName), *CollapsedDataDirectory); break; case EDefaultConfigOperation::AddAddition: IniFile.AddToSection(*LoadingPolicyConfig.SectionName, *FString::Printf(TEXT("+%s"), *LoadingPolicyConfig.KeyName), *CollapsedDataDirectory); break; case EDefaultConfigOperation::RemoveAddition: IniFile.RemoveFromSection(*LoadingPolicyConfig.SectionName, *FString::Printf(TEXT("+%s"), *LoadingPolicyConfig.KeyName), *CollapsedDataDirectory); break; default: break; } // Make sure the file is checked out (if needed). if (SourceControlProvider.IsEnabled()) { FSourceControlStatePtr ConfigFileState = SourceControlProvider.GetState(LoadingPolicyConfig.DefaultConfigFilePath, EStateCacheUsage::Use); if (!ConfigFileState.IsValid() || ConfigFileState->IsUnknown()) { ConfigFileState = SourceControlProvider.GetState(LoadingPolicyConfig.DefaultConfigFilePath, EStateCacheUsage::ForceUpdate); } if (ConfigFileState.IsValid() && ConfigFileState->IsSourceControlled() && !(ConfigFileState->IsCheckedOut() || ConfigFileState->IsAdded()) && ConfigFileState->CanCheckout()) { SourceControlProvider.Execute(ISourceControlOperation::Create<FCheckOut>(), LoadingPolicyConfig.DefaultConfigFilePath); } } else { IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile(); if (PlatformFile.FileExists(*LoadingPolicyConfig.DefaultConfigFilePath) && PlatformFile.IsReadOnly(*LoadingPolicyConfig.DefaultConfigFilePath)) { PlatformFile.SetReadOnly(*LoadingPolicyConfig.DefaultConfigFilePath, false); } } // Write out the new config. IniFile.Dirty = true; IniFile.UpdateSections(*LoadingPolicyConfig.DefaultConfigFilePath); // Make sure to add the file now (if needed). if (SourceControlProvider.IsEnabled()) { FSourceControlStatePtr ConfigFileState = SourceControlProvider.GetState(LoadingPolicyConfig.DefaultConfigFilePath, EStateCacheUsage::Use); if (ConfigFileState.IsValid() && !ConfigFileState->IsSourceControlled() && ConfigFileState->CanAdd()) { SourceControlProvider.Execute(ISourceControlOperation::Create<FMarkForAdd>(), LoadingPolicyConfig.DefaultConfigFilePath); } } // Reload the updated file into the config system. FConfigContext::ForceReloadIntoGConfig().Load(*LoadingPolicyConfig.BaseConfigName); };
718 Перебор — for (const FLocalizationTargetLoadingPolicyConfig& LoadingPolicyConfig : LoadingPolicyConfigs)
720   Если (LoadingPolicyConfig.LoadingPolicy == LoadingPolicy)
723     Вызывает ProcessDefaultConfigOperation(LoadingPolicyConfig, EDefaultConfigOperation::RemoveExclusion)
724     Вызывает ProcessDefaultConfigOperation(LoadingPolicyConfig, EDefaultConfigOperation::AddAddition)
726   Иначе
729     Вызывает ProcessDefaultConfigOperation(LoadingPolicyConfig, EDefaultConfigOperation::RemoveAddition)
730     Вызывает ProcessDefaultConfigOperation(LoadingPolicyConfig, EDefaultConfigOperation::AddExclusion)
```

<a id="sym-1055538"></a>

## FLocalizationTargetDetailCustomization::SetLoadingPolicy::__anonbe8a69720c02

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 630 · function

```
FLocalizationTargetDetailCustomization::SetLoadingPolicy::__anonbe8a69720c02(const FLocalizationTargetLoadingPolicyConfig& LoadingPolicyConfig, const EDefaultConfigOperation OperationToPerform)
```

Лямбда AST · строки 630–716

```
629 Захват лямбды — [&]
632 Объявляет — TArray<FString> LocalizationPaths;
633 Вызывает GConfig->GetArray(*LoadingPolicyConfig.SectionName, *LoadingPolicyConfig.KeyName, LocalizationPaths, LoadingPolicyConfig.ConfigPath)
634 Объявляет — const bool bHasTargetPath = LocalizationPaths.Contains(DataDirectory);
637 Выбор ветви — switch (OperationToPerform)
639   Ветка EDefaultConfigOperation::AddExclusion
640   Ветка EDefaultConfigOperation::RemoveAddition
641     Если (!bHasTargetPath)
643       Завершает вызов без значения
645     Выходит из ближайшего цикла или switch — break;
646   Ветка EDefaultConfigOperation::AddAddition
647   Ветка EDefaultConfigOperation::RemoveExclusion
648     Если (bHasTargetPath)
650       Завершает вызов без значения
652     Выходит из ближайшего цикла или switch — break;
653   Ветка default
654     Выходит из ближайшего цикла или switch — break;
657 Объявляет — FConfigFile IniFile;
658 Вызывает FConfigCacheIni::LoadLocalIniFile(IniFile, *LoadingPolicyConfig.DefaultConfigName, /*bIsBaseIniName*/false)
660 Выбор ветви — switch (OperationToPerform)
662   Ветка EDefaultConfigOperation::AddExclusion
663     Вызывает IniFile.AddToSection(*LoadingPolicyConfig.SectionName, *FString::Printf(TEXT("-%s"), *LoadingPolicyConfig.KeyName), *CollapsedDataDirectory)
664     Выходит из ближайшего цикла или switch — break;
665   Ветка EDefaultConfigOperation::RemoveExclusion
666     Вызывает IniFile.RemoveFromSection(*LoadingPolicyConfig.SectionName, *FString::Printf(TEXT("-%s"), *LoadingPolicyConfig.KeyName), *CollapsedDataDirectory)
667     Выходит из ближайшего цикла или switch — break;
668   Ветка EDefaultConfigOperation::AddAddition
669     Вызывает IniFile.AddToSection(*LoadingPolicyConfig.SectionName, *FString::Printf(TEXT("+%s"), *LoadingPolicyConfig.KeyName), *CollapsedDataDirectory)
670     Выходит из ближайшего цикла или switch — break;
671   Ветка EDefaultConfigOperation::RemoveAddition
672     Вызывает IniFile.RemoveFromSection(*LoadingPolicyConfig.SectionName, *FString::Printf(TEXT("+%s"), *LoadingPolicyConfig.KeyName), *CollapsedDataDirectory)
673     Выходит из ближайшего цикла или switch — break;
674   Ветка default
675     Выходит из ближайшего цикла или switch — break;
679 Если (SourceControlProvider.IsEnabled())
681   Объявляет — FSourceControlStatePtr ConfigFileState = SourceControlProvider.GetState(LoadingPolicyConfig.DefaultConfigFilePath, EStateCacheUsage::Use);
682   Если (!ConfigFileState.IsValid() || ConfigFileState->IsUnknown())
684     Записывает в ConfigFileState значение SourceControlProvider.GetState(LoadingPolicyConfig.DefaultConfigFilePath, EStateCacheUsage::ForceUpdate)
686   Если (ConfigFileState.IsValid() && ConfigFileState->IsSourceControlled() && !(ConfigFileState->IsCheckedOut() || ConfigFileState->IsAdded()) && ConfigFileState->CanCheckout())
688     Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FCheckOut>(), LoadingPolicyConfig.DefaultConfigFilePath)
691 Иначе
693   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
694   Если (PlatformFile.FileExists(*LoadingPolicyConfig.DefaultConfigFilePath) && PlatformFile.IsReadOnly(*LoadingPolicyConfig.DefaultConfigFilePath))
696     Вызывает PlatformFile.SetReadOnly(*LoadingPolicyConfig.DefaultConfigFilePath, false)
701 Записывает в IniFile.Dirty значение true
702 Вызывает IniFile.UpdateSections(*LoadingPolicyConfig.DefaultConfigFilePath)
705 Если (SourceControlProvider.IsEnabled())
707   Объявляет — FSourceControlStatePtr ConfigFileState = SourceControlProvider.GetState(LoadingPolicyConfig.DefaultConfigFilePath, EStateCacheUsage::Use);
708   Если (ConfigFileState.IsValid() && !ConfigFileState->IsSourceControlled() && ConfigFileState->CanAdd())
710     Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FMarkForAdd>(), LoadingPolicyConfig.DefaultConfigFilePath)
715 Вызывает FConfigContext::ForceReloadIntoGConfig().Load(*LoadingPolicyConfig.BaseConfigName)
```

<a id="sym-1055539"></a>

## FLocalizationTargetDetailCustomization::OnLoadingPolicySelectionChanged

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 735 · function

```
void FLocalizationTargetDetailCustomization::OnLoadingPolicySelectionChanged(TSharedPtr<ELocalizationTargetLoadingPolicy> LoadingPolicy,ESelectInfo::Type SelectInfo)
```

AST · строки 735–738

```
737 Вызывает SetLoadingPolicy(*LoadingPolicy.Get())
```

<a id="sym-1055540"></a>

## FLocalizationTargetDetailCustomization::GenerateWidgetForLoadingPolicy

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 740 · function

```
TSharedRef<SWidget> FLocalizationTargetDetailCustomization::GenerateWidgetForLoadingPolicy(TSharedPtr<ELocalizationTargetLoadingPolicy> LoadingPolicy)
```

AST · строки 740–746

```
742 Объявляет — UEnum* const LoadingPolicyEnum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/Localization.ELocalizationTargetLoadingPolicy"));
743 Возвращает SNew(STextBlock) .Font(DetailLayoutBuilder->GetDetailFont()) .Text(LoadingPolicyEnum->GetDisplayNameTextByValue(static_cast<int64>(*LoadingPolicy.Get())))
```

<a id="sym-1055541"></a>

## FLocalizationTargetDetailCustomization::RebuildTargetDependenciesBox

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 748 · function

```
void FLocalizationTargetDetailCustomization::RebuildTargetDependenciesBox()
```

AST · строки 748–788

```
750 Если (TargetDependenciesHorizontalBox.IsValid())
752   Перебор — for (const TSharedPtr<SWidget>& Widget : TargetDependenciesWidgets)
754     Вызывает TargetDependenciesHorizontalBox->RemoveSlot(Widget.ToSharedRef())
756   Вызывает TargetDependenciesWidgets.Empty()
758   Объявляет — TArray<ULocalizationTarget*> AllLocalizationTargets;
759   Объявляет — ULocalizationTargetSet* EngineTargetSet = ULocalizationSettings::GetEngineTargetSet();
760   Если (EngineTargetSet != TargetSet)
762     Вызывает AllLocalizationTargets.Append(EngineTargetSet->TargetObjects)
764   Вызывает AllLocalizationTargets.Append(TargetSet->TargetObjects)
766   Перебор — for (const FGuid& TargetDependencyGuid : LocalizationTarget->Settings.TargetDependencies)
768     Объявляет — ULocalizationTarget** const TargetDependency = AllLocalizationTargets.FindByPredicate([TargetDependencyGuid](ULocalizationTarget* SomeLocalizationTarget)->bool{return SomeLocalizationTarget->Settings.Guid == TargetDependencyGuid;});
769     Если (TargetDependency)
771       Объявляет — TWeakObjectPtr<ULocalizationTarget> TargetDependencyPtr = *TargetDependency;
772       Объявляет — const auto& GetTargetDependencyName = [TargetDependencyPtr] {return FText::FromString(TargetDependencyPtr->Settings.Name);};
773       Объявляет — const TSharedRef<SWidget> Widget = SNew(SBorder) [ SNew(STextBlock) .Font(DetailLayoutBuilder->GetDetailFont()) .Text_Lambda(GetTargetDependencyName) ];
780       Вызывает TargetDependenciesWidgets.Add(Widget)
781       Операция — TargetDependenciesHorizontalBox->AddSlot() [ Widget ]
```

<a id="sym-1055542"></a>

## FLocalizationTargetDetailCustomization::RebuildTargetDependenciesBox::__anonbe8a69720d02

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 768 · function

```
bool FLocalizationTargetDetailCustomization::RebuildTargetDependenciesBox::__anonbe8a69720d02(ULocalizationTarget* SomeLocalizationTarget)
```

Лямбда AST · строки 768–768

```
768 Захват лямбды — [TargetDependencyGuid]
768 Возвращает SomeLocalizationTarget->Settings.Guid == TargetDependencyGuid
```

<a id="sym-1055543"></a>

## FLocalizationTargetDetailCustomization::RebuildTargetDependenciesBox::__anonbe8a69720e02

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 772 · function

```
FLocalizationTargetDetailCustomization::RebuildTargetDependenciesBox::__anonbe8a69720e02
```

Лямбда AST · строки 772–772

```
772 Захват лямбды — [TargetDependencyPtr]
772 Возвращает FText::FromString(TargetDependencyPtr->Settings.Name)
```

<a id="sym-1055544"></a>

## FLocalizationTargetDetailCustomization::RebuildTargetsList

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 790 · function

```
void FLocalizationTargetDetailCustomization::RebuildTargetsList()
```

AST · строки 790–835

```
792 Вызывает TargetDependenciesOptionsList.Empty()
793 Объявляет — TFunction<bool (ULocalizationTarget* const)> DoesTargetDependOnUs;
794 Записывает в DoesTargetDependOnUs значение [&, this](ULocalizationTarget* const OtherTarget) -> bool { if (OtherTarget->Settings.TargetDependencies.Contains(LocalizationTarget->Settings.Guid)) { return true; } for (const FGuid& OtherTargetDependencyGuid : OtherTarget->Settings.TargetDependencies) { TObjectPtr<ULocalizationTarget>* const OtherTargetDependency = TargetSet->TargetObjects.FindByPredicate([OtherTargetDependencyGuid](ULocalizationTarget* SomeLocalizationTarget)->bool{return SomeLocalizationTarget->Settings.Guid == OtherTargetDependencyGuid;}); if (OtherTargetDependency && DoesTargetDependOnUs(*OtherTargetDependency)) { return true; } } return false; }
813 Объявляет — TArray<ULocalizationTarget*> AllLocalizationTargets;
814 Объявляет — ULocalizationTargetSet* EngineTargetSet = ULocalizationSettings::GetEngineTargetSet();
815 Если (EngineTargetSet != TargetSet)
817   Вызывает AllLocalizationTargets.Append(EngineTargetSet->TargetObjects)
819 Вызывает AllLocalizationTargets.Append(TargetSet->TargetObjects)
820 Перебор — for (ULocalizationTarget* const OtherTarget : AllLocalizationTargets)
822   Если (OtherTarget != LocalizationTarget)
824     Если (!DoesTargetDependOnUs(OtherTarget))
826       Вызывает TargetDependenciesOptionsList.Add(OtherTarget)
831 Если (TargetDependenciesListView.IsValid())
833   Вызывает TargetDependenciesListView->RequestListRefresh()
```

<a id="sym-1055545"></a>

## FLocalizationTargetDetailCustomization::RebuildTargetsList::__anonbe8a69720f02

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 795 · function

```
bool FLocalizationTargetDetailCustomization::RebuildTargetsList::__anonbe8a69720f02(ULocalizationTarget* const OtherTarget)
```

Лямбда AST · строки 795–811

```
794 Захват лямбды — [&, this]
796 Если (OtherTarget->Settings.TargetDependencies.Contains(LocalizationTarget->Settings.Guid))
798   Возвращает true
801 Перебор — for (const FGuid& OtherTargetDependencyGuid : OtherTarget->Settings.TargetDependencies)
803   Объявляет — TObjectPtr<ULocalizationTarget>* const OtherTargetDependency = TargetSet->TargetObjects.FindByPredicate([OtherTargetDependencyGuid](ULocalizationTarget* SomeLocalizationTarget)->bool{return SomeLocalizationTarget->Settings.Guid == OtherTargetDependencyGuid;});
804   Если (OtherTargetDependency && DoesTargetDependOnUs(*OtherTargetDependency))
806     Возвращает true
810 Возвращает false
```

<a id="sym-1055546"></a>

## FLocalizationTargetDetailCustomization::RebuildTargetsList::__anonbe8a69720f02::__anonbe8a69721002

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 803 · function

```
bool FLocalizationTargetDetailCustomization::RebuildTargetsList::__anonbe8a69720f02::__anonbe8a69721002(ULocalizationTarget* SomeLocalizationTarget)
```

Лямбда AST · строки 803–803

```
803 Захват лямбды — [OtherTargetDependencyGuid]
803 Возвращает SomeLocalizationTarget->Settings.Guid == OtherTargetDependencyGuid
```

<a id="sym-1055547"></a>

## FLocalizationTargetDetailCustomization::OnGenerateTargetRow

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 837 · function

```
TSharedRef<ITableRow> FLocalizationTargetDetailCustomization::OnGenerateTargetRow(ULocalizationTarget * OtherLocalizationTarget,const TSharedRef<STableViewBase> & Table)
```

AST · строки 837–858

```
839 Возвращает SNew(STableRow<ULocalizationTarget*>, Table) .ShowSelection(true) .Content() [ SNew(SCheckBox) .OnCheckStateChanged_Lambda([this, OtherLocalizationTarget](ECheckBoxState State) { OnTargetDependencyCheckStateChanged(OtherLocalizationTarget, State); }) .IsChecked_Lambda([this, OtherLocalizationTarget]()->ECheckBoxState { return IsTargetDependencyChecked(OtherLocalizationTarget); }) .Content() [ SNew(STextBlock) .Text(FText::FromString(OtherLocalizationTarget->Settings.Name)) ] ]
```

<a id="sym-1055548"></a>

## FLocalizationTargetDetailCustomization::OnGenerateTargetRow::__anonbe8a69721102

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 845 · function

```
FLocalizationTargetDetailCustomization::OnGenerateTargetRow::__anonbe8a69721102(ECheckBoxState State)
```

Лямбда AST · строки 845–847

```
844 Захват лямбды — [this, OtherLocalizationTarget]
846 Вызывает OnTargetDependencyCheckStateChanged(OtherLocalizationTarget, State)
```

<a id="sym-1055549"></a>

## FLocalizationTargetDetailCustomization::OnGenerateTargetRow::__anonbe8a69721202

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 849 · function

```
ECheckBoxState FLocalizationTargetDetailCustomization::OnGenerateTargetRow::__anonbe8a69721202()
```

Лямбда AST · строки 849–851

```
848 Захват лямбды — [this, OtherLocalizationTarget]
850 Возвращает IsTargetDependencyChecked(OtherLocalizationTarget)
```

<a id="sym-1055550"></a>

## FLocalizationTargetDetailCustomization::OnTargetDependencyCheckStateChanged

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 860 · function

```
void FLocalizationTargetDetailCustomization::OnTargetDependencyCheckStateChanged(ULocalizationTarget * const OtherLocalizationTarget,const ECheckBoxState State)
```

AST · строки 860–885

```
862 Объявляет — const TSharedPtr<IPropertyHandle> TargetDependenciesPropertyHandle = TargetSettingsPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLocalizationTargetSettings, TargetDependencies));
864 Если (TargetDependenciesPropertyHandle.IsValid() && TargetDependenciesPropertyHandle->IsValidHandle())
866   Вызывает TargetDependenciesPropertyHandle->NotifyPreChange()
869 Выбор ветви — switch (State)
871   Ветка ECheckBoxState::Checked
872     Вызывает LocalizationTarget->Settings.TargetDependencies.Add(OtherLocalizationTarget->Settings.Guid)
873     Выходит из ближайшего цикла или switch — break;
874   Ветка ECheckBoxState::Unchecked
875     Вызывает LocalizationTarget->Settings.TargetDependencies.Remove(OtherLocalizationTarget->Settings.Guid)
876     Выходит из ближайшего цикла или switch — break;
879 Если (TargetDependenciesPropertyHandle.IsValid() && TargetDependenciesPropertyHandle->IsValidHandle())
881   Вызывает TargetDependenciesPropertyHandle->NotifyPostChange(State == ECheckBoxState::Checked ? EPropertyChangeType::ArrayAdd : EPropertyChangeType::ArrayRemove)
884 Вызывает RebuildTargetDependenciesBox()
```

<a id="sym-1055551"></a>

## FLocalizationTargetDetailCustomization::IsTargetDependencyChecked

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 887 · function

```
ECheckBoxState FLocalizationTargetDetailCustomization::IsTargetDependencyChecked(ULocalizationTarget * const OtherLocalizationTarget) const
```

AST · строки 887–890

```
889 Возвращает LocalizationTarget->Settings.TargetDependencies.Contains(OtherLocalizationTarget->Settings.Guid) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1055552"></a>

## FLocalizationTargetDetailCustomization::CanGatherText

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 892 · function

```
bool FLocalizationTargetDetailCustomization::CanGatherText() const
```

AST · строки 892–895

```
894 Возвращает LocalizationTarget.IsValid() && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex)
```

<a id="sym-1055553"></a>

## FLocalizationTargetDetailCustomization::GatherText

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 897 · function

```
void FLocalizationTargetDetailCustomization::GatherText()
```

AST · строки 897–931

```
899 Если (LocalizationTarget.IsValid())
902   Объявляет — const bool bPromptUserToSave = true;
903   Объявляет — const bool bSaveMapPackages = true;
904   Объявляет — const bool bSaveContentPackages = true;
905   Объявляет — const bool bFastSave = false;
906   Объявляет — const bool bNotifyNoPackagesSaved = false;
907   Объявляет — const bool bCanBeDeclined = true;
908   Объявляет — bool DidPackagesNeedSaving;
909   Объявляет — const bool WerePackagesSaved = FEditorFileUtils::SaveDirtyPackages(bPromptUserToSave, bSaveMapPackages, bSaveContentPackages, bFastSave, bNotifyNoPackagesSaved, bCanBeDeclined, &DidPackagesNeedSaving);
911   Если (DidPackagesNeedSaving && !WerePackagesSaved)
914     Объявляет — const FText MessageText = NSLOCTEXT("LocalizationCultureActions", "UnsavedPackagesWarningDialogMessage", "There are unsaved changes. These changes may not be gathered from correctly.");
915     Объявляет — const FText TitleText = NSLOCTEXT("LocalizationCultureActions", "UnsavedPackagesWarningDialogTitle", "Unsaved Changes Before Gather");
916     Выбор ветви — switch(FMessageDialog::Open(EAppMsgType::OkCancel, MessageText, TitleText))
918       Ветка EAppReturnType::Cancel
920         Завершает вызов без значения
926   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(DetailLayoutBuilder->GetDetailsViewSharedPtr().ToSharedRef());
927   Вызывает LocalizationCommandletTasks::GatherTextForTarget(ParentWindow.ToSharedRef(), LocalizationTarget.Get())
929   Вызывает UpdateTargetFromReports()
```

<a id="sym-1055554"></a>

## FLocalizationTargetDetailCustomization::CanImportTextAllCultures

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 933 · function

```
bool FLocalizationTargetDetailCustomization::CanImportTextAllCultures() const
```

AST · строки 933–936

```
935 Возвращает LocalizationTarget.IsValid() && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex)
```

<a id="sym-1055555"></a>

## FLocalizationTargetDetailCustomization::ImportTextAllCultures

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 938 · function

```
void FLocalizationTargetDetailCustomization::ImportTextAllCultures()
```

AST · строки 938–968

```
940 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
941 Если (LocalizationTarget.IsValid() && DesktopPlatform)
943   Объявляет — void* ParentWindowWindowHandle = NULL;
944   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(DetailLayoutBuilder->GetDetailsViewSharedPtr().ToSharedRef());
945   Если (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid())
947     Записывает в ParentWindowWindowHandle значение ParentWindow->GetNativeWindow()->GetOSWindowHandle()
950   Объявляет — const FString DefaultPath = FPaths::ConvertRelativePathToFull(LocalizationConfigurationScript::GetDataDirectory(LocalizationTarget.Get()));
952   Объявляет — FText DialogTitle;
954   Объявляет — FFormatNamedArguments FormatArguments;
955   Вызывает FormatArguments.Add(TEXT("TargetName"), FText::FromString(LocalizationTarget->Settings.Name))
956   Записывает в DialogTitle значение FText::Format(LOCTEXT("ImportAllTranslationsForTargetDialogTitleFormat", "Import All Translations for {TargetName} from Directory"), FormatArguments)
960   Объявляет — FString OutputDirectory;
961   Если (DesktopPlatform->OpenDirectoryDialog(ParentWindowWindowHandle, DialogTitle.ToString(), DefaultPath, OutputDirectory))
963     Вызывает LocalizationCommandletTasks::ImportTextForTarget(ParentWindow.ToSharedRef(), LocalizationTarget.Get(), TOptional<FString>(OutputDirectory))
965     Вызывает UpdateTargetFromReports()
```

<a id="sym-1055556"></a>

## FLocalizationTargetDetailCustomization::CanExportTextAllCultures

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 970 · function

```
bool FLocalizationTargetDetailCustomization::CanExportTextAllCultures() const
```

AST · строки 970–973

```
972 Возвращает LocalizationTarget.IsValid() && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex)
```

<a id="sym-1055557"></a>

## FLocalizationTargetDetailCustomization::ExportTextAllCultures

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 975 · function

```
void FLocalizationTargetDetailCustomization::ExportTextAllCultures()
```

AST · строки 975–1003

```
977 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
978 Если (LocalizationTarget.IsValid() && DesktopPlatform)
980   Объявляет — void* ParentWindowWindowHandle = NULL;
981   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(DetailLayoutBuilder->GetDetailsViewSharedPtr().ToSharedRef());
982   Если (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid())
984     Записывает в ParentWindowWindowHandle значение ParentWindow->GetNativeWindow()->GetOSWindowHandle()
987   Объявляет — const FString DefaultPath = FPaths::ConvertRelativePathToFull(LocalizationConfigurationScript::GetDataDirectory(LocalizationTarget.Get()));
989   Объявляет — FText DialogTitle;
991   Объявляет — FFormatNamedArguments FormatArguments;
992   Вызывает FormatArguments.Add(TEXT("TargetName"), FText::FromString(LocalizationTarget->Settings.Name))
993   Записывает в DialogTitle значение FText::Format(LOCTEXT("ExportAllTranslationsForTargetDialogTitleFormat", "Export All Translations for {TargetName} to Directory"), FormatArguments)
997   Объявляет — FString OutputDirectory;
998   Если (DesktopPlatform->OpenDirectoryDialog(ParentWindowWindowHandle, DialogTitle.ToString(), DefaultPath, OutputDirectory))
1000     Вызывает LocalizationCommandletTasks::ExportTextForTarget(ParentWindow.ToSharedRef(), LocalizationTarget.Get(), TOptional<FString>(OutputDirectory))
```

<a id="sym-1055558"></a>

## FLocalizationTargetDetailCustomization::CanImportDialogueScriptAllCultures

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 1005 · function

```
bool FLocalizationTargetDetailCustomization::CanImportDialogueScriptAllCultures() const
```

AST · строки 1005–1008

```
1007 Возвращает LocalizationTarget.IsValid() && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex)
```

<a id="sym-1055559"></a>

## FLocalizationTargetDetailCustomization::ImportDialogueScriptAllCultures

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 1010 · function

```
void FLocalizationTargetDetailCustomization::ImportDialogueScriptAllCultures()
```

AST · строки 1010–1040

```
1012 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
1013 Если (LocalizationTarget.IsValid() && DesktopPlatform)
1015   Объявляет — void* ParentWindowWindowHandle = NULL;
1016   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(DetailLayoutBuilder->GetDetailsViewSharedPtr().ToSharedRef());
1017   Если (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid())
1019     Записывает в ParentWindowWindowHandle значение ParentWindow->GetNativeWindow()->GetOSWindowHandle()
1022   Объявляет — const FString DefaultPath = FPaths::ConvertRelativePathToFull(LocalizationConfigurationScript::GetDataDirectory(LocalizationTarget.Get()));
1024   Объявляет — FText DialogTitle;
1026   Объявляет — FFormatNamedArguments FormatArguments;
1027   Вызывает FormatArguments.Add(TEXT("TargetName"), FText::FromString(LocalizationTarget->Settings.Name))
1028   Записывает в DialogTitle значение FText::Format(LOCTEXT("ImportAllDialogueScriptsForTargetDialogTitleFormat", "Import All Dialogue Scripts for {TargetName} from Directory"), FormatArguments)
1032   Объявляет — FString OutputDirectory;
1033   Если (DesktopPlatform->OpenDirectoryDialog(ParentWindowWindowHandle, DialogTitle.ToString(), DefaultPath, OutputDirectory))
1035     Вызывает LocalizationCommandletTasks::ImportDialogueScriptForTarget(ParentWindow.ToSharedRef(), LocalizationTarget.Get(), TOptional<FString>(OutputDirectory))
1037     Вызывает UpdateTargetFromReports()
```

<a id="sym-1055560"></a>

## FLocalizationTargetDetailCustomization::CanExportDialogueScriptAllCultures

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 1042 · function

```
bool FLocalizationTargetDetailCustomization::CanExportDialogueScriptAllCultures() const
```

AST · строки 1042–1045

```
1044 Возвращает LocalizationTarget.IsValid() && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex)
```

<a id="sym-1055561"></a>

## FLocalizationTargetDetailCustomization::ExportDialogueScriptAllCultures

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 1047 · function

```
void FLocalizationTargetDetailCustomization::ExportDialogueScriptAllCultures()
```

AST · строки 1047–1075

```
1049 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
1050 Если (LocalizationTarget.IsValid() && DesktopPlatform)
1052   Объявляет — void* ParentWindowWindowHandle = NULL;
1053   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(DetailLayoutBuilder->GetDetailsViewSharedPtr().ToSharedRef());
1054   Если (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid())
1056     Записывает в ParentWindowWindowHandle значение ParentWindow->GetNativeWindow()->GetOSWindowHandle()
1059   Объявляет — const FString DefaultPath = FPaths::ConvertRelativePathToFull(LocalizationConfigurationScript::GetDataDirectory(LocalizationTarget.Get()));
1061   Объявляет — FText DialogTitle;
1063   Объявляет — FFormatNamedArguments FormatArguments;
1064   Вызывает FormatArguments.Add(TEXT("TargetName"), FText::FromString(LocalizationTarget->Settings.Name))
1065   Записывает в DialogTitle значение FText::Format(LOCTEXT("ExportAllDialogueScriptsForTargetDialogTitleFormat", "Export All Dialogue Scripts for {TargetName} to Directory"), FormatArguments)
1069   Объявляет — FString OutputDirectory;
1070   Если (DesktopPlatform->OpenDirectoryDialog(ParentWindowWindowHandle, DialogTitle.ToString(), DefaultPath, OutputDirectory))
1072     Вызывает LocalizationCommandletTasks::ExportDialogueScriptForTarget(ParentWindow.ToSharedRef(), LocalizationTarget.Get(), TOptional<FString>(OutputDirectory))
```

<a id="sym-1055562"></a>

## FLocalizationTargetDetailCustomization::CanImportDialogueAllCultures

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 1077 · function

```
bool FLocalizationTargetDetailCustomization::CanImportDialogueAllCultures() const
```

AST · строки 1077–1080

```
1079 Возвращает LocalizationTarget.IsValid() && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex)
```

<a id="sym-1055563"></a>

## FLocalizationTargetDetailCustomization::ImportDialogueAllCultures

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 1082 · function

```
void FLocalizationTargetDetailCustomization::ImportDialogueAllCultures()
```

AST · строки 1082–1101

```
1084 Если (LocalizationTarget.IsValid())
1088   Объявляет — TArray<ULocalizationTarget*> Targets;
1089   Вызывает Targets.Add(LocalizationTarget.Get())
1091   Если (!LocalizationCommandletTasks::ReportLoadedAudioAssets(Targets))
1093     Завершает вызов без значения
1098   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(DetailLayoutBuilder->GetDetailsViewSharedPtr().ToSharedRef());
1099   Вызывает LocalizationCommandletTasks::ImportDialogueForTarget(ParentWindow.ToSharedRef(), LocalizationTarget.Get())
```

<a id="sym-1055564"></a>

## FLocalizationTargetDetailCustomization::CanCountWords

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 1103 · function

```
bool FLocalizationTargetDetailCustomization::CanCountWords() const
```

AST · строки 1103–1106

```
1105 Возвращает LocalizationTarget.IsValid() && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex)
```

<a id="sym-1055565"></a>

## FLocalizationTargetDetailCustomization::CountWords

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 1108 · function

```
void FLocalizationTargetDetailCustomization::CountWords()
```

AST · строки 1108–1117

```
1110 Если (LocalizationTarget.IsValid())
1112   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(DetailLayoutBuilder->GetDetailsViewSharedPtr().ToSharedRef());
1113   Вызывает LocalizationCommandletTasks::GenerateWordCountReportForTarget(ParentWindow.ToSharedRef(), LocalizationTarget.Get())
1115   Вызывает UpdateTargetFromReports()
```

<a id="sym-1055566"></a>

## FLocalizationTargetDetailCustomization::CanCompileTextAllCultures

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 1119 · function

```
bool FLocalizationTargetDetailCustomization::CanCompileTextAllCultures() const
```

AST · строки 1119–1122

```
1121 Возвращает LocalizationTarget.IsValid() && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex)
```

<a id="sym-1055567"></a>

## FLocalizationTargetDetailCustomization::CompileTextAllCultures

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 1124 · function

```
void FLocalizationTargetDetailCustomization::CompileTextAllCultures()
```

AST · строки 1124–1132

```
1126 Если (LocalizationTarget.IsValid())
1129   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(DetailLayoutBuilder->GetDetailsViewSharedPtr().ToSharedRef());
1130   Вызывает LocalizationCommandletTasks::CompileTextForTarget(ParentWindow.ToSharedRef(), LocalizationTarget.Get())
```

<a id="sym-1055568"></a>

## FLocalizationTargetDetailCustomization::UpdateTargetFromReports

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 1134 · function

```
void FLocalizationTargetDetailCustomization::UpdateTargetFromReports()
```

AST · строки 1134–1173

```
1136 Если (LocalizationTarget.IsValid())
1138   Объявляет — TArray< TSharedPtr<IPropertyHandle> > WordCountPropertyHandles;
1140   Если (TargetSettingsPropertyHandle.IsValid() && TargetSettingsPropertyHandle->IsValidHandle())
1142     Объявляет — const TSharedPtr<IPropertyHandle> SupportedCulturesStatisticsPropHandle = TargetSettingsPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLocalizationTargetSettings, SupportedCulturesStatistics));
1143     Если (SupportedCulturesStatisticsPropHandle.IsValid() && SupportedCulturesStatisticsPropHandle->IsValidHandle())
1145       Объявляет — uint32 SupportedCultureCount = 0;
1146       Вызывает SupportedCulturesStatisticsPropHandle->GetNumChildren(SupportedCultureCount)
1147       Цикл — for (uint32 i = 0; i < SupportedCultureCount; ++i)
1149         Объявляет — const TSharedPtr<IPropertyHandle> ElementPropertyHandle = SupportedCulturesStatisticsPropHandle->GetChildHandle(i);
1150         Если (ElementPropertyHandle.IsValid() && ElementPropertyHandle->IsValidHandle())
1152           Объявляет — const TSharedPtr<IPropertyHandle> WordCountPropertyHandle = SupportedCulturesStatisticsPropHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCultureStatistics, WordCount));
1153           Если (WordCountPropertyHandle.IsValid() && WordCountPropertyHandle->IsValidHandle())
1155             Вызывает WordCountPropertyHandles.Add(WordCountPropertyHandle)
1162   Перебор — for (const TSharedPtr<IPropertyHandle>& WordCountPropertyHandle : WordCountPropertyHandles)
1164     Вызывает WordCountPropertyHandle->NotifyPreChange()
1166   Вызывает LocalizationTarget->UpdateWordCountsFromCSV()
1167   Вызывает LocalizationTarget->UpdateStatusFromConflictReport()
1168   Перебор — for (const TSharedPtr<IPropertyHandle>& WordCountPropertyHandle : WordCountPropertyHandles)
1170     Вызывает WordCountPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-1055569"></a>

## FLocalizationTargetDetailCustomization::BuildListedCulturesList

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 1175 · function

```
void FLocalizationTargetDetailCustomization::BuildListedCulturesList()
```

AST · строки 1175–1216

```
1177 Объявляет — const TSharedPtr<IPropertyHandleArray> SupportedCulturesStatisticsArrayPropertyHandle = SupportedCulturesStatisticsPropertyHandle->AsArray();
1178 Если (SupportedCulturesStatisticsArrayPropertyHandle.IsValid())
1180   Объявляет — uint32 ElementCount = 0;
1181   Вызывает SupportedCulturesStatisticsArrayPropertyHandle->GetNumElements(ElementCount)
1182   Цикл — for (uint32 i = 0; i < ElementCount; ++i)
1184     Объявляет — const TSharedPtr<IPropertyHandle> CultureStatisticsProperty = SupportedCulturesStatisticsArrayPropertyHandle->GetElement(i);
1185     Вызывает ListedCultureStatisticProperties.AddUnique(CultureStatisticsProperty)
1189 Объявляет — const auto& CultureSorter = [](const TSharedPtr<IPropertyHandle>& Left, const TSharedPtr<IPropertyHandle>& Right) -> bool { const TSharedPtr<IPropertyHandle> LeftNameHandle = Left->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCultureStatistics, CultureName)); const TSharedPtr<IPropertyHandle> RightNameHandle = Right->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCultureStatistics, CultureName)); FString LeftName; LeftNameHandle->GetValue(LeftName); const FCulturePtr LeftCulture = FInternationalization::Get().GetCulture(LeftName); FString RightName; RightNameHandle->GetValue(RightName); const FCulturePtr RightCulture = FInternationalization::Get().GetCulture(RightName); return LeftCulture.IsValid() && RightCulture.IsValid() ? LeftCulture->GetDisplayName() < RightCulture->GetDisplayName() : LeftName < RightName; };
1203 Вызывает ListedCultureStatisticProperties.Sort(CultureSorter)
1205 Если (NoSupportedCulturesErrorText.IsValid())
1207   Если (ListedCultureStatisticProperties.Num())
1209     Вызывает NoSupportedCulturesErrorText->SetError(FText::GetEmpty())
1211   Иначе
1213     Вызывает NoSupportedCulturesErrorText->SetError(LOCTEXT("NoSupportedCulturesError", "At least one supported language must be specified."))
```

<a id="sym-1055570"></a>

## FLocalizationTargetDetailCustomization::BuildListedCulturesList::__anonbe8a69721302

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 1190 · function

```
bool FLocalizationTargetDetailCustomization::BuildListedCulturesList::__anonbe8a69721302(const TSharedPtr<IPropertyHandle>& Left, const TSharedPtr<IPropertyHandle>& Right)
```

Лямбда AST · строки 1190–1202

```
1189 Захват лямбды — []
1191 Объявляет — const TSharedPtr<IPropertyHandle> LeftNameHandle = Left->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCultureStatistics, CultureName));
1192 Объявляет — const TSharedPtr<IPropertyHandle> RightNameHandle = Right->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCultureStatistics, CultureName));
1194 Объявляет — FString LeftName;
1195 Вызывает LeftNameHandle->GetValue(LeftName)
1196 Объявляет — const FCulturePtr LeftCulture = FInternationalization::Get().GetCulture(LeftName);
1197 Объявляет — FString RightName;
1198 Вызывает RightNameHandle->GetValue(RightName)
1199 Объявляет — const FCulturePtr RightCulture = FInternationalization::Get().GetCulture(RightName);
1201 Возвращает LeftCulture.IsValid() && RightCulture.IsValid() ? LeftCulture->GetDisplayName() < RightCulture->GetDisplayName() : LeftName < RightName
```

<a id="sym-1055571"></a>

## FLocalizationTargetDetailCustomization::RebuildListedCulturesList

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 1218 · function

```
void FLocalizationTargetDetailCustomization::RebuildListedCulturesList()
```

AST · строки 1218–1248

```
1220 Если (NewEntryIndexToBeInitialized != INDEX_NONE)
1222   Объявляет — const TSharedPtr<IPropertyHandle> SupportedCultureStatisticsPropertyHandle = SupportedCulturesStatisticsPropertyHandle->GetChildHandle(NewEntryIndexToBeInitialized);
1224   Объявляет — const TSharedPtr<IPropertyHandle> CultureNamePropertyHandle = SupportedCultureStatisticsPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCultureStatistics, CultureName));
1225   Если (CultureNamePropertyHandle.IsValid() && CultureNamePropertyHandle->IsValidHandle())
1227     Вызывает CultureNamePropertyHandle->SetValue(SelectedNewCulture->GetName())
1230   Объявляет — const TSharedPtr<IPropertyHandle> WordCountPropertyHandle = SupportedCultureStatisticsPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCultureStatistics, WordCount));
1231   Если (WordCountPropertyHandle.IsValid() && WordCountPropertyHandle->IsValidHandle())
1233     Вызывает WordCountPropertyHandle->SetValue(0)
1236   Вызывает AddNewSupportedCultureComboButton->SetIsOpen(false)
1238   Записывает в NewEntryIndexToBeInitialized значение INDEX_NONE
1241 Вызывает ListedCultureStatisticProperties.Empty()
1242 Вызывает BuildListedCulturesList()
1244 Если (SupportedCultureListView.IsValid())
1246   Вызывает SupportedCultureListView->RequestListRefresh()
```

<a id="sym-1055572"></a>

## FLocalizationTargetDetailCustomization::OnGenerateCultureRow

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 1250 · function

```
TSharedRef<ITableRow> FLocalizationTargetDetailCustomization::OnGenerateCultureRow(TSharedPtr<IPropertyHandle> CultureStatisticsPropertyHandle,const TSharedRef<STableViewBase> & Table)
```

AST · строки 1250–1253

```
1252 Возвращает SNew(SLocalizationTargetEditorCultureRow, Table, DetailLayoutBuilder->GetPropertyUtilities(), TargetSettingsPropertyHandle.ToSharedRef(), CultureStatisticsPropertyHandle->GetIndexInArray())
```

<a id="sym-1055573"></a>

## FLocalizationTargetDetailCustomization::IsCultureSelectableAsSupported

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 1255 · function

```
bool FLocalizationTargetDetailCustomization::IsCultureSelectableAsSupported(FCulturePtr Culture)
```

AST · строки 1255–1273

```
1257 Объявляет — auto Is = [&](const TSharedPtr<IPropertyHandle>& SupportedCultureStatisticProperty) { // Can't select existing supported cultures. const TSharedPtr<IPropertyHandle> SupportedCultureNamePropertyHandle = SupportedCultureStatisticProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCultureStatistics, CultureName)); if (SupportedCultureNamePropertyHandle.IsValid() && SupportedCultureNamePropertyHandle->IsValidHandle()) { FString SupportedCultureName; SupportedCultureNamePropertyHandle->GetValue(SupportedCultureName); const FCulturePtr SupportedCulture = FInternationalization::Get().GetCulture(SupportedCultureName); return SupportedCulture == Culture; } return false; };
1272 Возвращает !ListedCultureStatisticProperties.ContainsByPredicate(Is)
```

<a id="sym-1055574"></a>

## FLocalizationTargetDetailCustomization::IsCultureSelectableAsSupported::__anonbe8a69721402

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 1258 · function

```
FLocalizationTargetDetailCustomization::IsCultureSelectableAsSupported::__anonbe8a69721402(const TSharedPtr<IPropertyHandle>& SupportedCultureStatisticProperty)
```

Лямбда AST · строки 1258–1270

```
1257 Захват лямбды — [&]
1260 Объявляет — const TSharedPtr<IPropertyHandle> SupportedCultureNamePropertyHandle = SupportedCultureStatisticProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCultureStatistics, CultureName));
1261 Если (SupportedCultureNamePropertyHandle.IsValid() && SupportedCultureNamePropertyHandle->IsValidHandle())
1263   Объявляет — FString SupportedCultureName;
1264   Вызывает SupportedCultureNamePropertyHandle->GetValue(SupportedCultureName)
1265   Объявляет — const FCulturePtr SupportedCulture = FInternationalization::Get().GetCulture(SupportedCultureName);
1266   Возвращает SupportedCulture == Culture
1269 Возвращает false
```

<a id="sym-1055575"></a>

## FLocalizationTargetDetailCustomization::OnNewSupportedCultureSelected

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.cpp, строка 1275 · function

```
void FLocalizationTargetDetailCustomization::OnNewSupportedCultureSelected(FCulturePtr SelectedCulture,ESelectInfo::Type SelectInfo)
```

AST · строки 1275–1304

```
1277 Если (SupportedCulturesStatisticsPropertyHandle.IsValid() && SupportedCulturesStatisticsPropertyHandle->IsValidHandle())
1279   Объявляет — uint32 NewElementIndex;
1280   Вызывает SupportedCulturesStatisticsPropertyHandle->AsArray()->GetNumElements(NewElementIndex)
1283   Записывает в SelectedNewCulture значение SelectedCulture
1284   Записывает в NewEntryIndexToBeInitialized значение NewElementIndex
1285   Вызывает SupportedCulturesStatisticsPropertyHandle->AsArray()->AddItem()
1287   Если (NativeCultureIndexPropertyHandle.IsValid() && NativeCultureIndexPropertyHandle->IsValidHandle())
1289     Объявляет — int32 NativeCultureIndex;
1290     Вызывает NativeCultureIndexPropertyHandle->GetValue(NativeCultureIndex)
1291     Если (NativeCultureIndex == INDEX_NONE)
1293       Записывает в NativeCultureIndex значение NewElementIndex
1294       Вызывает NativeCultureIndexPropertyHandle->SetValue(NativeCultureIndex)
1299   Если (SupportedCulturePicker.IsValid())
1301     Вызывает SupportedCulturePicker->RequestTreeRefresh()
```

<a id="sym-1055576"></a>

## FLocalizationTargetDetailCustomization::FLocalizationTargetDetailCustomization

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 43 · prototype

```
FLocalizationTargetDetailCustomization::FLocalizationTargetDetailCustomization()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055516)

<a id="sym-1055577"></a>

## FLocalizationTargetDetailCustomization::CustomizeDetails

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 44 · prototype

```
void FLocalizationTargetDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055520)

<a id="sym-1055578"></a>

## FLocalizationTargetDetailCustomization::GetTargetSettings

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 46 · prototype

```
FLocalizationTargetSettings * FLocalizationTargetDetailCustomization::GetTargetSettings() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055530)

<a id="sym-1055579"></a>

## FLocalizationTargetDetailCustomization::GetTargetSettingsPropertyHandle

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 47 · prototype

```
TSharedPtr<IPropertyHandle> FLocalizationTargetDetailCustomization::GetTargetSettingsPropertyHandle() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055531)

<a id="sym-1055580"></a>

## FLocalizationTargetDetailCustomization::GetTargetName

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 50 · prototype

```
FText FLocalizationTargetDetailCustomization::GetTargetName() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055532)

<a id="sym-1055581"></a>

## FLocalizationTargetDetailCustomization::IsTargetNameUnique

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 51 · prototype

```
bool FLocalizationTargetDetailCustomization::IsTargetNameUnique(const FString & Name) const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055533)

<a id="sym-1055582"></a>

## FLocalizationTargetDetailCustomization::OnTargetNameChanged

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 52 · prototype

```
void FLocalizationTargetDetailCustomization::OnTargetNameChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055534)

<a id="sym-1055583"></a>

## FLocalizationTargetDetailCustomization::OnTargetNameCommitted

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 53 · prototype

```
void FLocalizationTargetDetailCustomization::OnTargetNameCommitted(const FText & NewText,ETextCommit::Type Type)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055535)

<a id="sym-1055584"></a>

## FLocalizationTargetDetailCustomization::GetLoadingPolicy

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 55 · prototype

```
ELocalizationTargetLoadingPolicy FLocalizationTargetDetailCustomization::GetLoadingPolicy() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055536)

<a id="sym-1055585"></a>

## FLocalizationTargetDetailCustomization::SetLoadingPolicy

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 56 · prototype

```
void FLocalizationTargetDetailCustomization::SetLoadingPolicy(const ELocalizationTargetLoadingPolicy LoadingPolicy)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055537)

<a id="sym-1055586"></a>

## FLocalizationTargetDetailCustomization::OnLoadingPolicySelectionChanged

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 57 · prototype

```
void FLocalizationTargetDetailCustomization::OnLoadingPolicySelectionChanged(TSharedPtr<ELocalizationTargetLoadingPolicy> LoadingPolicy,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055539)

<a id="sym-1055587"></a>

## FLocalizationTargetDetailCustomization::GenerateWidgetForLoadingPolicy

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 58 · prototype

```
TSharedRef<SWidget> FLocalizationTargetDetailCustomization::GenerateWidgetForLoadingPolicy(TSharedPtr<ELocalizationTargetLoadingPolicy> LoadingPolicy)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055540)

<a id="sym-1055588"></a>

## FLocalizationTargetDetailCustomization::RebuildTargetDependenciesBox

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 60 · prototype

```
void FLocalizationTargetDetailCustomization::RebuildTargetDependenciesBox()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055541)

<a id="sym-1055589"></a>

## FLocalizationTargetDetailCustomization::RebuildTargetsList

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 61 · prototype

```
void FLocalizationTargetDetailCustomization::RebuildTargetsList()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055544)

<a id="sym-1055590"></a>

## FLocalizationTargetDetailCustomization::OnGenerateTargetRow

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 62 · prototype

```
TSharedRef<ITableRow> FLocalizationTargetDetailCustomization::OnGenerateTargetRow(ULocalizationTarget * OtherLocalizationTarget,const TSharedRef<STableViewBase> & Table)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055547)

<a id="sym-1055591"></a>

## FLocalizationTargetDetailCustomization::OnTargetDependencyCheckStateChanged

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 63 · prototype

```
void FLocalizationTargetDetailCustomization::OnTargetDependencyCheckStateChanged(ULocalizationTarget * const OtherLocalizationTarget,const ECheckBoxState State)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055550)

<a id="sym-1055592"></a>

## FLocalizationTargetDetailCustomization::IsTargetDependencyChecked

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 64 · prototype

```
ECheckBoxState FLocalizationTargetDetailCustomization::IsTargetDependencyChecked(ULocalizationTarget * const OtherLocalizationTarget) const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055551)

<a id="sym-1055593"></a>

## FLocalizationTargetDetailCustomization::CanGatherText

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 66 · prototype

```
bool FLocalizationTargetDetailCustomization::CanGatherText() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055552)

<a id="sym-1055594"></a>

## FLocalizationTargetDetailCustomization::GatherText

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 67 · prototype

```
void FLocalizationTargetDetailCustomization::GatherText()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055553)

<a id="sym-1055595"></a>

## FLocalizationTargetDetailCustomization::CanImportTextAllCultures

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 69 · prototype

```
bool FLocalizationTargetDetailCustomization::CanImportTextAllCultures() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055554)

<a id="sym-1055596"></a>

## FLocalizationTargetDetailCustomization::ImportTextAllCultures

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 70 · prototype

```
void FLocalizationTargetDetailCustomization::ImportTextAllCultures()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055555)

<a id="sym-1055597"></a>

## FLocalizationTargetDetailCustomization::CanExportTextAllCultures

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 72 · prototype

```
bool FLocalizationTargetDetailCustomization::CanExportTextAllCultures() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055556)

<a id="sym-1055598"></a>

## FLocalizationTargetDetailCustomization::ExportTextAllCultures

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 73 · prototype

```
void FLocalizationTargetDetailCustomization::ExportTextAllCultures()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055557)

<a id="sym-1055599"></a>

## FLocalizationTargetDetailCustomization::CanImportDialogueScriptAllCultures

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 75 · prototype

```
bool FLocalizationTargetDetailCustomization::CanImportDialogueScriptAllCultures() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055558)

<a id="sym-1055600"></a>

## FLocalizationTargetDetailCustomization::ImportDialogueScriptAllCultures

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 76 · prototype

```
void FLocalizationTargetDetailCustomization::ImportDialogueScriptAllCultures()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055559)

<a id="sym-1055601"></a>

## FLocalizationTargetDetailCustomization::CanExportDialogueScriptAllCultures

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 78 · prototype

```
bool FLocalizationTargetDetailCustomization::CanExportDialogueScriptAllCultures() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055560)

<a id="sym-1055602"></a>

## FLocalizationTargetDetailCustomization::ExportDialogueScriptAllCultures

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 79 · prototype

```
void FLocalizationTargetDetailCustomization::ExportDialogueScriptAllCultures()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055561)

<a id="sym-1055603"></a>

## FLocalizationTargetDetailCustomization::CanImportDialogueAllCultures

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 81 · prototype

```
bool FLocalizationTargetDetailCustomization::CanImportDialogueAllCultures() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055562)

<a id="sym-1055604"></a>

## FLocalizationTargetDetailCustomization::ImportDialogueAllCultures

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 82 · prototype

```
void FLocalizationTargetDetailCustomization::ImportDialogueAllCultures()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055563)

<a id="sym-1055605"></a>

## FLocalizationTargetDetailCustomization::CanCountWords

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 84 · prototype

```
bool FLocalizationTargetDetailCustomization::CanCountWords() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055564)

<a id="sym-1055606"></a>

## FLocalizationTargetDetailCustomization::CountWords

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 85 · prototype

```
void FLocalizationTargetDetailCustomization::CountWords()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055565)

<a id="sym-1055607"></a>

## FLocalizationTargetDetailCustomization::CanCompileTextAllCultures

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 87 · prototype

```
bool FLocalizationTargetDetailCustomization::CanCompileTextAllCultures() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055566)

<a id="sym-1055608"></a>

## FLocalizationTargetDetailCustomization::CompileTextAllCultures

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 88 · prototype

```
void FLocalizationTargetDetailCustomization::CompileTextAllCultures()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055567)

<a id="sym-1055609"></a>

## FLocalizationTargetDetailCustomization::UpdateTargetFromReports

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 90 · prototype

```
void FLocalizationTargetDetailCustomization::UpdateTargetFromReports()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055568)

<a id="sym-1055610"></a>

## FLocalizationTargetDetailCustomization::BuildListedCulturesList

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 92 · prototype

```
void FLocalizationTargetDetailCustomization::BuildListedCulturesList()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055569)

<a id="sym-1055611"></a>

## FLocalizationTargetDetailCustomization::RebuildListedCulturesList

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 93 · prototype

```
void FLocalizationTargetDetailCustomization::RebuildListedCulturesList()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055571)

<a id="sym-1055612"></a>

## FLocalizationTargetDetailCustomization::OnGenerateCultureRow

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 94 · prototype

```
TSharedRef<ITableRow> FLocalizationTargetDetailCustomization::OnGenerateCultureRow(TSharedPtr<IPropertyHandle> CulturePropertyHandle,const TSharedRef<STableViewBase> & Table)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055572)

<a id="sym-1055613"></a>

## FLocalizationTargetDetailCustomization::IsCultureSelectableAsSupported

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 96 · prototype

```
bool FLocalizationTargetDetailCustomization::IsCultureSelectableAsSupported(FCulturePtr Culture)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055573)

<a id="sym-1055614"></a>

## FLocalizationTargetDetailCustomization::OnNewSupportedCultureSelected

Source/Editor/LocalizationDashboard/Private/LocalizationTargetDetailCustomization.h, строка 97 · prototype

```
void FLocalizationTargetDetailCustomization::OnNewSupportedCultureSelected(FCulturePtr SelectedCulture,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055575)

<a id="sym-1055615"></a>

## FLocalizationTargetSetDetailCustomization::FLocalizationTargetSetDetailCustomization

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 66 · function

```
FLocalizationTargetSetDetailCustomization::FLocalizationTargetSetDetailCustomization()
```

AST · строки 66–70

```
67 Инициализирует — : DetailLayoutBuilder(nullptr) , NewEntryIndexToBeInitialized(INDEX_NONE)
69 Пустое тело функции.
```

<a id="sym-1055616"></a>

## __anond3acb65e0111::FLocalizationDashboardCommands::FLocalizationDashboardCommands

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 77 · function

```
__anond3acb65e0111::FLocalizationDashboardCommands::FLocalizationDashboardCommands()
```

AST · строки 77–80

```
78 Инициализирует — : TCommands<FLocalizationDashboardCommands>("LocalizationDashboard", NSLOCTEXT("Contexts", "LocalizationDashboard", "Localization Dashboard"), NAME_None, FAppStyle::GetAppStyleSetName())
79 Пустое тело функции.
```

<a id="sym-1055617"></a>

## __anond3acb65e0111::FLocalizationDashboardCommands::RegisterCommands

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 92 · prototype

```
void __anond3acb65e0111::FLocalizationDashboardCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055618)

Комментарий исходника

```
Initialize commands
```

<a id="sym-1055618"></a>

## __anond3acb65e0111::FLocalizationDashboardCommands::RegisterCommands

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 95 · function

```
void __anond3acb65e0111::FLocalizationDashboardCommands::RegisterCommands()
```

AST · строки 95–105

```
97 Вызывает UI_COMMAND(GatherTextAllTargets, "Gather Text", "Gather text for all targets in the project.", EUserInterfaceActionType::Button, FInputChord())
98 Вызывает UI_COMMAND(ImportTextAllTargets, "Import Text", "Import translations for all cultures of all targets in the project.", EUserInterfaceActionType::Button, FInputChord())
99 Вызывает UI_COMMAND(ExportTextAllTargets, "Export Text", "Export translations for all cultures of all targets in the project.", EUserInterfaceActionType::Button, FInputChord())
100 Вызывает UI_COMMAND(ImportDialogueScriptAllTargets, "Import Script", "Import dialogue scripts for all cultures of all targets in the project.", EUserInterfaceActionType::Button, FInputChord())
101 Вызывает UI_COMMAND(ExportDialogueScriptAllTargets, "Export Script", "Export dialogue scripts for all cultures of all targets in the project.", EUserInterfaceActionType::Button, FInputChord())
102 Вызывает UI_COMMAND(ImportDialogueAllTargets, "Import Dialogue", "Import dialogue WAV files for all cultures of all targets in the project.", EUserInterfaceActionType::Button, FInputChord())
103 Вызывает UI_COMMAND(CountWordsForAllTargets, "Count Words", "Count translations for all targets in the project.", EUserInterfaceActionType::Button, FInputChord())
104 Вызывает UI_COMMAND(CompileTextAllTargets, "Compile Text", "Compile translations for all targets in the project.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-1055619"></a>

## FLocalizationTargetSetDetailCustomization::CustomizeDetails

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 108 · function

```
void FLocalizationTargetSetDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 108–245

```
110 Записывает в DetailLayoutBuilder значение &DetailBuilder
112 Объявляет — TArray< TWeakObjectPtr<UObject> > ObjectsBeingCustomized;
113 Вызывает DetailLayoutBuilder->GetObjectsBeingCustomized(ObjectsBeingCustomized)
114 Записывает в TargetSet значение CastChecked<ULocalizationTargetSet>(ObjectsBeingCustomized.Top().Get())
118 Объявляет — const ILocalizationServiceProvider& LSP = ILocalizationServiceModule::Get().GetProvider();
119 Записывает в TargetObjectsPropertyHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULocalizationTargetSet,TargetObjects))
120 Если (TargetObjectsPropertyHandle->IsValidHandle())
122   Объявляет — FText CategoryDisplayName;
123   Объявляет — bool bCollapseCategory = false;
124   Если (TargetSet == ULocalizationSettings::GetEngineTargetSet())
126     Записывает в CategoryDisplayName значение LOCTEXT("EngineTargetsCategoryDisplayName", "Engine Targets")
127     Записывает в bCollapseCategory значение true
129   Иначе
129     Если (TargetSet == ULocalizationSettings::GetGameTargetSet())
131       Записывает в CategoryDisplayName значение LOCTEXT("GameTargetsCategoryDisplayName", "Game Targets")
134   Объявляет — const FName CategoryName = FObjectEditorUtils::GetCategoryFName(TargetObjectsPropertyHandle->GetProperty());
135   Объявляет — IDetailCategoryBuilder& DetailCategoryBuilder = DetailBuilder.EditCategory(CategoryName, CategoryDisplayName);
136   Вызывает DetailCategoryBuilder.InitiallyCollapsed(bCollapseCategory)
137   Вызывает DetailCategoryBuilder.RestoreExpansionState(false)
139   Вызывает TargetObjectsPropertyHandle->MarkHiddenByCustomization()
140   Записывает в TargetsArrayPropertyHandle_OnNumElementsChanged значение FSimpleDelegate::CreateSP(this, &FLocalizationTargetSetDetailCustomization::RebuildTargetsList)
141   Вызывает TargetObjectsPropertyHandle->AsArray()->SetOnNumElementsChanged(TargetsArrayPropertyHandle_OnNumElementsChanged)
143   Вызывает FLocalizationDashboardCommands::Register()
144   Объявляет — const TSharedRef< FUICommandList > CommandList = MakeShareable(new FUICommandList);
147   Объявляет — TSharedRef<FExtender> LocalizationServiceExtender = MakeShareable(new FExtender);
148   Ветка препроцессора — #if LOCALIZATION_SERVICES_WITH_SLATE
149     Если (TargetSet.IsValid() && ILocalizationServiceModule::Get().IsEnabled())
151       Вызывает LSP.CustomizeTargetSetToolbar(LocalizationServiceExtender, TargetSet)
155   Объявляет — FToolBarBuilder ToolBarBuilder( CommandList, FMultiBoxCustomization::AllowCustomization("LocalizationDashboard"), LocalizationServiceExtender, /*bForceSmallIcons*/true );
157   Объявляет — TAttribute<FText> GatherAllTargetsToolTipTextAttribute = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda([this]() -> FText { return CanGatherTextAllTargets() ? FLocalizationDashboardCommands::Get().GatherTextAllTargets->GetDescription() : LOCTEXT("GatherAllTargetsDisabledToolTip", "At least one target must have a native culture specified in order to gather."); }));
161   Вызывает CommandList->MapAction(FLocalizationDashboardCommands::Get().GatherTextAllTargets, FExecuteAction::CreateSP(this, &FLocalizationTargetSetDetailCustomization::GatherTextAllTargets), FCanExecuteAction::CreateSP(this, &FLocalizationTargetSetDetailCustomization::CanGatherTextAllTargets))
162   Вызывает ToolBarBuilder.AddToolBarButton(FLocalizationDashboardCommands::Get().GatherTextAllTargets, NAME_None, TAttribute<FText>(), GatherAllTargetsToolTipTextAttribute, FSlateIcon(FAppStyle::GetAppStyleSetName(), "LocalizationDashboard.GatherTextAllTargets"))
164   Вызывает CommandList->MapAction(FLocalizationDashboardCommands::Get().ImportTextAllTargets, FExecuteAction::CreateSP(this, &FLocalizationTargetSetDetailCustomization::ImportTextAllTargets), FCanExecuteAction::CreateSP(this, &FLocalizationTargetSetDetailCustomization::CanImportTextAllTargets))
165   Вызывает ToolBarBuilder.AddToolBarButton(FLocalizationDashboardCommands::Get().ImportTextAllTargets, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LocalizationDashboard.ImportTextAllTargetsAllCultures"))
167   Вызывает CommandList->MapAction(FLocalizationDashboardCommands::Get().ExportTextAllTargets, FExecuteAction::CreateSP(this, &FLocalizationTargetSetDetailCustomization::ExportTextAllTargets), FCanExecuteAction::CreateSP(this, &FLocalizationTargetSetDetailCustomization::CanExportTextAllTargets))
168   Вызывает ToolBarBuilder.AddToolBarButton(FLocalizationDashboardCommands::Get().ExportTextAllTargets, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LocalizationDashboard.ExportTextAllTargetsAllCultures"))
170   Вызывает CommandList->MapAction(FLocalizationDashboardCommands::Get().ImportDialogueScriptAllTargets, FExecuteAction::CreateSP(this, &FLocalizationTargetSetDetailCustomization::ImportDialogueScriptAllTargets), FCanExecuteAction::CreateSP(this, &FLocalizationTargetSetDetailCustomization::CanImportDialogueScriptAllTargets))
171   Вызывает ToolBarBuilder.AddToolBarButton(FLocalizationDashboardCommands::Get().ImportDialogueScriptAllTargets, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LocalizationDashboard.ImportDialogueScriptAllTargetsAllCultures"))
173   Вызывает CommandList->MapAction(FLocalizationDashboardCommands::Get().ExportDialogueScriptAllTargets, FExecuteAction::CreateSP(this, &FLocalizationTargetSetDetailCustomization::ExportDialogueScriptAllTargets), FCanExecuteAction::CreateSP(this, &FLocalizationTargetSetDetailCustomization::CanExportDialogueScriptAllTargets))
174   Вызывает ToolBarBuilder.AddToolBarButton(FLocalizationDashboardCommands::Get().ExportDialogueScriptAllTargets, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LocalizationDashboard.ExportDialogueScriptAllTargetsAllCultures"))
176   Вызывает CommandList->MapAction(FLocalizationDashboardCommands::Get().ImportDialogueAllTargets, FExecuteAction::CreateSP(this, &FLocalizationTargetSetDetailCustomization::ImportDialogueAllTargets), FCanExecuteAction::CreateSP(this, &FLocalizationTargetSetDetailCustomization::CanImportDialogueAllTargets))
177   Вызывает ToolBarBuilder.AddToolBarButton(FLocalizationDashboardCommands::Get().ImportDialogueAllTargets, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LocalizationDashboard.ImportDialogueAllTargetsAllCultures"))
179   Вызывает CommandList->MapAction(FLocalizationDashboardCommands::Get().CountWordsForAllTargets, FExecuteAction::CreateSP(this, &FLocalizationTargetSetDetailCustomization::CountWordsForAllTargets), FCanExecuteAction::CreateSP(this, &FLocalizationTargetSetDetailCustomization::CanCountWordsForAllTargets))
180   Вызывает ToolBarBuilder.AddToolBarButton(FLocalizationDashboardCommands::Get().CountWordsForAllTargets, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LocalizationDashboard.CountWordsForAllTargets"))
182   Вызывает CommandList->MapAction(FLocalizationDashboardCommands::Get().CompileTextAllTargets, FExecuteAction::CreateSP(this, &FLocalizationTargetSetDetailCustomization::CompileTextAllTargets), FCanExecuteAction::CreateSP(this, &FLocalizationTargetSetDetailCustomization::CanCompileTextAllTargets))
183   Вызывает ToolBarBuilder.AddToolBarButton(FLocalizationDashboardCommands::Get().CompileTextAllTargets, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LocalizationDashboard.CompileTextAllTargetsAllCultures"))
185   Если (ILocalizationServiceModule::Get().IsEnabled())
187     Вызывает ToolBarBuilder.BeginSection("LocalizationService")
188     Вызывает ToolBarBuilder.EndSection()
191   Вызывает BuildTargetsList()
193   Операция — DetailCategoryBuilder.AddCustomRow(TargetObjectsPropertyHandle->GetPropertyDisplayName()) .WholeRowContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ ToolBarBuilder.MakeWidget() ] +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(TargetsListView, SListView< TSharedPtr<IPropertyHandle> >) .OnGenerateRow(this, &FLocalizationTargetSetDetailCustomization::OnGenerateRow) .ListItemsSource(&TargetsList) .SelectionMode(ESelectionMode::None) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column("Target") .DefaultLabel( LOCTEXT("TargetColumnLabel", "Target")) .HAlignHeader(HAlign_Left) .HAlignCell(HAlign_Left) .VAlignCell(VAlign_Center) +SHeaderRow::Column("Status") .DefaultLabel( LOCTEXT("StatusColumnLabel", "Conflict Status")) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) +SHeaderRow::Column("WordCount") .DefaultLabel( LOCTEXT("WordCountColumnLabel", "Word Count")) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) +SHeaderRow::Column("Actions") .DefaultLabel(FText::GetEmpty()) .HAlignHeader(HAlign_Right) .HAlignCell(HAlign_Right) .VAlignCell(VAlign_Center) ) ] +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("AddNewTargetButtonLabel", "Add New Target")) .OnClicked(this, &FLocalizationTargetSetDetailCustomization::OnNewTargetButtonClicked) ] ]
```

<a id="sym-1055620"></a>

## FLocalizationTargetSetDetailCustomization::CustomizeDetails::__anond3acb65e0202

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 158 · function

```
FText FLocalizationTargetSetDetailCustomization::CustomizeDetails::__anond3acb65e0202()
```

Лямбда AST · строки 158–160

```
157 Захват лямбды — [this]
159 Возвращает CanGatherTextAllTargets() ? FLocalizationDashboardCommands::Get().GatherTextAllTargets->GetDescription() : LOCTEXT("GatherAllTargetsDisabledToolTip", "At least one target must have a native culture specified in order to gather.")
```

<a id="sym-1055621"></a>

## FLocalizationTargetSetDetailCustomization::BuildTargetsList

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 247 · function

```
void FLocalizationTargetSetDetailCustomization::BuildTargetsList()
```

AST · строки 247–260

```
249 Объявляет — const TSharedPtr<IPropertyHandleArray> TargetObjectsArrayPropertyHandle = TargetObjectsPropertyHandle->AsArray();
250 Если (TargetObjectsArrayPropertyHandle.IsValid())
252   Объявляет — uint32 ElementCount = 0;
253   Вызывает TargetObjectsArrayPropertyHandle->GetNumElements(ElementCount)
254   Цикл — for (uint32 i = 0; i < ElementCount; ++i)
256     Объявляет — const TSharedPtr<IPropertyHandle> TargetObjectPropertyHandle = TargetObjectsArrayPropertyHandle->GetElement(i);
257     Вызывает TargetsList.Add(TargetObjectPropertyHandle)
```

<a id="sym-1055622"></a>

## FLocalizationTargetSetDetailCustomization::RebuildTargetsList

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 262 · function

```
void FLocalizationTargetSetDetailCustomization::RebuildTargetsList()
```

AST · строки 262–304

```
264 Объявляет — const TSharedPtr<IPropertyHandleArray> TargetObjectsArrayPropertyHandle = TargetObjectsPropertyHandle->AsArray();
265 Если (TargetObjectsArrayPropertyHandle.IsValid() && NewEntryIndexToBeInitialized != INDEX_NONE)
267   Объявляет — const TSharedPtr<IPropertyHandle> TargetObjectPropertyHandle = TargetObjectsArrayPropertyHandle->GetElement(NewEntryIndexToBeInitialized);
268   Если (TargetObjectPropertyHandle.IsValid() && TargetObjectPropertyHandle->IsValidHandle())
270     Объявляет — ULocalizationTarget* const NewTarget = NewObject<ULocalizationTarget>(TargetSet.Get());
272     Объявляет — TArray<void*> RawData;
273     Вызывает TargetObjectsPropertyHandle->AccessRawData(RawData)
274     Объявляет — void* RawDatum = RawData.Top();
275     Объявляет — TArray<ULocalizationTarget*>& TargetObjectsArray = *(reinterpret_cast< TArray<ULocalizationTarget*>* >(RawDatum));
276     Объявляет — FString NewTargetName = "NewTarget";
277     Объявляет — auto TargetNameIsIdentical = [&](ULocalizationTarget* Target) -> bool { return (Target != NewTarget) && Target && (Target->Settings.Name == NewTargetName); };
282     Цикл — for (uint32 i = 0; TargetObjectsArray.ContainsByPredicate(TargetNameIsIdentical); ++i)
284       Записывает в NewTargetName значение FString::Printf(TEXT("NewTarget%u"), i)
287     Записывает в NewTarget->Settings.Name значение NewTargetName
288     Объявляет — const int32 NativeCultureIndex = NewTarget->Settings.SupportedCulturesStatistics.Add( FCultureStatistics(FInternationalization::Get().GetCurrentCulture()->GetName()) );
289     Записывает в NewTarget->Settings.NativeCultureIndex значение NativeCultureIndex
291     Вызывает TargetObjectPropertyHandle->SetValue(NewTarget)
293     Записывает в NewEntryIndexToBeInitialized значение INDEX_NONE
297 Вызывает TargetsList.Empty()
298 Вызывает BuildTargetsList()
300 Если (TargetsListView.IsValid())
302   Вызывает TargetsListView->RequestListRefresh()
```

<a id="sym-1055623"></a>

## FLocalizationTargetSetDetailCustomization::RebuildTargetsList::__anond3acb65e0302

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 278 · function

```
bool FLocalizationTargetSetDetailCustomization::RebuildTargetsList::__anond3acb65e0302(ULocalizationTarget* Target)
```

Лямбда AST · строки 278–280

```
277 Захват лямбды — [&]
279 Возвращает (Target != NewTarget) && Target && (Target->Settings.Name == NewTargetName)
```

<a id="sym-1055624"></a>

## FLocalizationTargetSetDetailCustomization::CanGatherTextAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 306 · function

```
bool FLocalizationTargetSetDetailCustomization::CanGatherTextAllTargets() const
```

AST · строки 306–318

```
308 Перебор — for (ULocalizationTarget* const LocalizationTarget : TargetSet->TargetObjects)
311   Если (LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex))
313     Возвращает true
317 Возвращает false
```

<a id="sym-1055625"></a>

## FLocalizationTargetSetDetailCustomization::GatherTextAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 320 · function

```
void FLocalizationTargetSetDetailCustomization::GatherTextAllTargets()
```

AST · строки 320–363

```
323 Объявляет — const bool bPromptUserToSave = true;
324 Объявляет — const bool bSaveMapPackages = true;
325 Объявляет — const bool bSaveContentPackages = true;
326 Объявляет — const bool bFastSave = false;
327 Объявляет — const bool bNotifyNoPackagesSaved = false;
328 Объявляет — const bool bCanBeDeclined = true;
329 Объявляет — bool DidPackagesNeedSaving;
330 Объявляет — const bool WerePackagesSaved = FEditorFileUtils::SaveDirtyPackages(bPromptUserToSave, bSaveMapPackages, bSaveContentPackages, bFastSave, bNotifyNoPackagesSaved, bCanBeDeclined, &DidPackagesNeedSaving);
332 Если (DidPackagesNeedSaving && !WerePackagesSaved)
335   Объявляет — const FText MessageText = NSLOCTEXT("LocalizationCultureActions", "UnsavedPackagesWarningDialogMessage", "There are unsaved changes. These changes may not be gathered from correctly.");
336   Объявляет — const FText TitleText = NSLOCTEXT("LocalizationCultureActions", "UnsavedPackagesWarningDialogTitle", "Unsaved Changes Before Gather");
337   Выбор ветви — switch(FMessageDialog::Open(EAppMsgType::OkCancel, MessageText, TitleText))
339     Ветка EAppReturnType::Cancel
341       Завершает вызов без значения
346 Объявляет — TArray<ULocalizationTarget*> TargetObjectsToProcess;
347 Перебор — for (ULocalizationTarget* const LocalizationTarget : TargetSet->TargetObjects)
349   Если (LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0)
351     Вызывает TargetObjectsToProcess.Add(LocalizationTarget)
356 Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(DetailLayoutBuilder->GetDetailsViewSharedPtr().ToSharedRef());
357 Вызывает LocalizationCommandletTasks::GatherTextForTargets(ParentWindow.ToSharedRef(), TargetObjectsToProcess)
359 Перебор — for (ULocalizationTarget* const LocalizationTarget : TargetObjectsToProcess)
361   Вызывает UpdateTargetFromReports(LocalizationTarget)
```

<a id="sym-1055626"></a>

## FLocalizationTargetSetDetailCustomization::CanImportTextAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 365 · function

```
bool FLocalizationTargetSetDetailCustomization::CanImportTextAllTargets() const
```

AST · строки 365–377

```
367 Перебор — for (ULocalizationTarget* const LocalizationTarget : TargetSet->TargetObjects)
370   Если (LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex))
372     Возвращает true
376 Возвращает false
```

<a id="sym-1055627"></a>

## FLocalizationTargetSetDetailCustomization::ImportTextAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 379 · function

```
void FLocalizationTargetSetDetailCustomization::ImportTextAllTargets()
```

AST · строки 379–415

```
381 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
382 Если (DesktopPlatform)
384   Объявляет — void* ParentWindowWindowHandle = NULL;
385   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(DetailLayoutBuilder->GetDetailsViewSharedPtr().ToSharedRef());
386   Если (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid())
388     Записывает в ParentWindowWindowHandle значение ParentWindow->GetNativeWindow()->GetOSWindowHandle()
392   Объявляет — const FString DefaultPath = FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir() / TEXT("Localization"));
395   Объявляет — FString OutputDirectory;
396   Если (DesktopPlatform->OpenDirectoryDialog(ParentWindowWindowHandle, LOCTEXT("ImportAllTranslationsDialogTitle", "Import All Translations from Directory").ToString(), DefaultPath, OutputDirectory))
398     Объявляет — TArray<ULocalizationTarget*> TargetObjectsToProcess;
399     Перебор — for (ULocalizationTarget* const LocalizationTarget : TargetSet->TargetObjects)
401       Если (LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0)
403         Вызывает TargetObjectsToProcess.Add(LocalizationTarget)
407     Вызывает LocalizationCommandletTasks::ImportTextForTargets(ParentWindow.ToSharedRef(), TargetObjectsToProcess, TOptional<FString>(OutputDirectory))
409     Перебор — for (ULocalizationTarget* const LocalizationTarget : TargetObjectsToProcess)
411       Вызывает UpdateTargetFromReports(LocalizationTarget)
```

<a id="sym-1055628"></a>

## FLocalizationTargetSetDetailCustomization::CanExportTextAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 417 · function

```
bool FLocalizationTargetSetDetailCustomization::CanExportTextAllTargets() const
```

AST · строки 417–429

```
419 Перебор — for (ULocalizationTarget* const LocalizationTarget : TargetSet->TargetObjects)
422   Если (LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex))
424     Возвращает true
428 Возвращает false
```

<a id="sym-1055629"></a>

## FLocalizationTargetSetDetailCustomization::ExportTextAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 431 · function

```
void FLocalizationTargetSetDetailCustomization::ExportTextAllTargets()
```

AST · строки 431–461

```
433 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
434 Если (DesktopPlatform)
436   Объявляет — void* ParentWindowWindowHandle = NULL;
437   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(DetailLayoutBuilder->GetDetailsViewSharedPtr().ToSharedRef());
438   Если (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid())
440     Записывает в ParentWindowWindowHandle значение ParentWindow->GetNativeWindow()->GetOSWindowHandle()
443   Объявляет — const FString DefaultPath = FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir() / TEXT("Localization"));
446   Объявляет — FString OutputDirectory;
447   Если (DesktopPlatform->OpenDirectoryDialog(ParentWindowWindowHandle, LOCTEXT("ExportAllTranslationsDialogTitle", "Export All Translations to Directory").ToString(), DefaultPath, OutputDirectory))
449     Объявляет — TArray<ULocalizationTarget*> TargetObjectsToProcess;
450     Перебор — for (ULocalizationTarget* const LocalizationTarget : TargetSet->TargetObjects)
452       Если (LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0)
454         Вызывает TargetObjectsToProcess.Add(LocalizationTarget)
458     Вызывает LocalizationCommandletTasks::ExportTextForTargets(ParentWindow.ToSharedRef(), TargetObjectsToProcess, TOptional<FString>(OutputDirectory))
```

<a id="sym-1055630"></a>

## FLocalizationTargetSetDetailCustomization::CanImportDialogueScriptAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 463 · function

```
bool FLocalizationTargetSetDetailCustomization::CanImportDialogueScriptAllTargets() const
```

AST · строки 463–475

```
465 Перебор — for (ULocalizationTarget* const LocalizationTarget : TargetSet->TargetObjects)
468   Если (LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex))
470     Возвращает true
474 Возвращает false
```

<a id="sym-1055631"></a>

## FLocalizationTargetSetDetailCustomization::ImportDialogueScriptAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 477 · function

```
void FLocalizationTargetSetDetailCustomization::ImportDialogueScriptAllTargets()
```

AST · строки 477–513

```
479 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
480 Если (DesktopPlatform)
482   Объявляет — void* ParentWindowWindowHandle = NULL;
483   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(DetailLayoutBuilder->GetDetailsViewSharedPtr().ToSharedRef());
484   Если (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid())
486     Записывает в ParentWindowWindowHandle значение ParentWindow->GetNativeWindow()->GetOSWindowHandle()
490   Объявляет — const FString DefaultPath = FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir() / TEXT("Localization"));
493   Объявляет — FString OutputDirectory;
494   Если (DesktopPlatform->OpenDirectoryDialog(ParentWindowWindowHandle, LOCTEXT("ImportAllDialogueScriptsDialogTitle", "Import All Dialogue Scripts from Directory").ToString(), DefaultPath, OutputDirectory))
496     Объявляет — TArray<ULocalizationTarget*> TargetObjectsToProcess;
497     Перебор — for (ULocalizationTarget* const LocalizationTarget : TargetSet->TargetObjects)
499       Если (LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0)
501         Вызывает TargetObjectsToProcess.Add(LocalizationTarget)
505     Вызывает LocalizationCommandletTasks::ImportDialogueScriptForTargets(ParentWindow.ToSharedRef(), TargetObjectsToProcess, TOptional<FString>(OutputDirectory))
507     Перебор — for (ULocalizationTarget* const LocalizationTarget : TargetObjectsToProcess)
509       Вызывает UpdateTargetFromReports(LocalizationTarget)
```

<a id="sym-1055632"></a>

## FLocalizationTargetSetDetailCustomization::CanExportDialogueScriptAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 515 · function

```
bool FLocalizationTargetSetDetailCustomization::CanExportDialogueScriptAllTargets() const
```

AST · строки 515–527

```
517 Перебор — for (ULocalizationTarget* const LocalizationTarget : TargetSet->TargetObjects)
520   Если (LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex))
522     Возвращает true
526 Возвращает false
```

<a id="sym-1055633"></a>

## FLocalizationTargetSetDetailCustomization::ExportDialogueScriptAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 529 · function

```
void FLocalizationTargetSetDetailCustomization::ExportDialogueScriptAllTargets()
```

AST · строки 529–559

```
531 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
532 Если (DesktopPlatform)
534   Объявляет — void* ParentWindowWindowHandle = NULL;
535   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(DetailLayoutBuilder->GetDetailsViewSharedPtr().ToSharedRef());
536   Если (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid())
538     Записывает в ParentWindowWindowHandle значение ParentWindow->GetNativeWindow()->GetOSWindowHandle()
541   Объявляет — const FString DefaultPath = FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir() / TEXT("Localization"));
544   Объявляет — FString OutputDirectory;
545   Если (DesktopPlatform->OpenDirectoryDialog(ParentWindowWindowHandle, LOCTEXT("ExportAllDialogueScriptsDialogTitle", "Export All Dialogue Scripts to Directory").ToString(), DefaultPath, OutputDirectory))
547     Объявляет — TArray<ULocalizationTarget*> TargetObjectsToProcess;
548     Перебор — for (ULocalizationTarget* const LocalizationTarget : TargetSet->TargetObjects)
550       Если (LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0)
552         Вызывает TargetObjectsToProcess.Add(LocalizationTarget)
556     Вызывает LocalizationCommandletTasks::ExportDialogueScriptForTargets(ParentWindow.ToSharedRef(), TargetObjectsToProcess, TOptional<FString>(OutputDirectory))
```

<a id="sym-1055634"></a>

## FLocalizationTargetSetDetailCustomization::CanImportDialogueAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 561 · function

```
bool FLocalizationTargetSetDetailCustomization::CanImportDialogueAllTargets() const
```

AST · строки 561–573

```
563 Перебор — for (ULocalizationTarget* const LocalizationTarget : TargetSet->TargetObjects)
566   Если (LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex))
568     Возвращает true
572 Возвращает false
```

<a id="sym-1055635"></a>

## FLocalizationTargetSetDetailCustomization::ImportDialogueAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 575 · function

```
void FLocalizationTargetSetDetailCustomization::ImportDialogueAllTargets()
```

AST · строки 575–595

```
577 Объявляет — TArray<ULocalizationTarget*> TargetObjectsToProcess;
578 Перебор — for (ULocalizationTarget* const LocalizationTarget : TargetSet->TargetObjects)
580   Если (LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0)
582     Вызывает TargetObjectsToProcess.Add(LocalizationTarget)
587 Если (!LocalizationCommandletTasks::ReportLoadedAudioAssets(TargetObjectsToProcess))
589   Завершает вызов без значения
593 Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(DetailLayoutBuilder->GetDetailsViewSharedPtr().ToSharedRef());
594 Вызывает LocalizationCommandletTasks::ImportDialogueForTargets(ParentWindow.ToSharedRef(), TargetObjectsToProcess)
```

<a id="sym-1055636"></a>

## FLocalizationTargetSetDetailCustomization::CanCountWordsForAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 597 · function

```
bool FLocalizationTargetSetDetailCustomization::CanCountWordsForAllTargets() const
```

AST · строки 597–609

```
599 Перебор — for (ULocalizationTarget* const LocalizationTarget : TargetSet->TargetObjects)
602   Если (LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex))
604     Возвращает true
608 Возвращает false
```

<a id="sym-1055637"></a>

## FLocalizationTargetSetDetailCustomization::CountWordsForAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 611 · function

```
void FLocalizationTargetSetDetailCustomization::CountWordsForAllTargets()
```

AST · строки 611–625

```
613 Объявляет — TArray<ULocalizationTarget*> TargetObjectsToProcess;
614 Перебор — for (ULocalizationTarget* const LocalizationTarget : TargetSet->TargetObjects)
616   Если (LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0)
618     Вызывает TargetObjectsToProcess.Add(LocalizationTarget)
623 Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(DetailLayoutBuilder->GetDetailsViewSharedPtr().ToSharedRef());
624 Вызывает LocalizationCommandletTasks::GenerateWordCountReportsForTargets(ParentWindow.ToSharedRef(), TargetObjectsToProcess)
```

<a id="sym-1055638"></a>

## FLocalizationTargetSetDetailCustomization::CanCompileTextAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 627 · function

```
bool FLocalizationTargetSetDetailCustomization::CanCompileTextAllTargets() const
```

AST · строки 627–639

```
629 Перебор — for (ULocalizationTarget* const LocalizationTarget : TargetSet->TargetObjects)
632   Если (LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex))
634     Возвращает true
638 Возвращает false
```

<a id="sym-1055639"></a>

## FLocalizationTargetSetDetailCustomization::CompileTextAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 641 · function

```
void FLocalizationTargetSetDetailCustomization::CompileTextAllTargets()
```

AST · строки 641–655

```
643 Объявляет — TArray<ULocalizationTarget*> TargetObjectsToProcess;
644 Перебор — for (ULocalizationTarget* const LocalizationTarget : TargetSet->TargetObjects)
646   Если (LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0)
648     Вызывает TargetObjectsToProcess.Add(LocalizationTarget)
653 Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(DetailLayoutBuilder->GetDetailsViewSharedPtr().ToSharedRef());
654 Вызывает LocalizationCommandletTasks::CompileTextForTargets(ParentWindow.ToSharedRef(), TargetObjectsToProcess)
```

<a id="sym-1055640"></a>

## FLocalizationTargetSetDetailCustomization::UpdateTargetFromReports

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 657 · function

```
void FLocalizationTargetSetDetailCustomization::UpdateTargetFromReports(ULocalizationTarget * const LocalizationTarget)
```

AST · строки 657–704

```
698 Вызывает LocalizationTarget->UpdateWordCountsFromCSV()
699 Вызывает LocalizationTarget->UpdateStatusFromConflictReport()
```

<a id="sym-1055641"></a>

## FLocalizationTargetSetDetailCustomization::OnGenerateRow

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 706 · function

```
TSharedRef<ITableRow> FLocalizationTargetSetDetailCustomization::OnGenerateRow(TSharedPtr<IPropertyHandle> TargetObjectPropertyHandle,const TSharedRef<STableViewBase> & Table)
```

AST · строки 706–709

```
708 Возвращает SNew(SLocalizationDashboardTargetRow, Table, DetailLayoutBuilder->GetPropertyUtilities(), TargetObjectPropertyHandle.ToSharedRef())
```

<a id="sym-1055642"></a>

## FLocalizationTargetSetDetailCustomization::OnNewTargetButtonClicked

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.cpp, строка 711 · function

```
FReply FLocalizationTargetSetDetailCustomization::OnNewTargetButtonClicked()
```

AST · строки 711–722

```
713 Если (TargetObjectsPropertyHandle.IsValid() && TargetObjectsPropertyHandle->IsValidHandle())
715   Объявляет — uint32 NewElementIndex;
716   Вызывает TargetObjectsPropertyHandle->AsArray()->GetNumElements(NewElementIndex)
717   Записывает в NewEntryIndexToBeInitialized значение NewElementIndex
718   Вызывает TargetObjectsPropertyHandle->AsArray()->AddItem()
721 Возвращает FReply::Handled()
```

<a id="sym-1055643"></a>

## FLocalizationTargetSetDetailCustomization::FLocalizationTargetSetDetailCustomization

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.h, строка 31 · prototype

```
FLocalizationTargetSetDetailCustomization::FLocalizationTargetSetDetailCustomization()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055615)

<a id="sym-1055644"></a>

## FLocalizationTargetSetDetailCustomization::CustomizeDetails

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.h, строка 32 · prototype

```
void FLocalizationTargetSetDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055619)

<a id="sym-1055645"></a>

## FLocalizationTargetSetDetailCustomization::BuildTargetsList

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.h, строка 35 · prototype

```
void FLocalizationTargetSetDetailCustomization::BuildTargetsList()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055621)

<a id="sym-1055646"></a>

## FLocalizationTargetSetDetailCustomization::RebuildTargetsList

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.h, строка 36 · prototype

```
void FLocalizationTargetSetDetailCustomization::RebuildTargetsList()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055622)

<a id="sym-1055647"></a>

## FLocalizationTargetSetDetailCustomization::CanGatherTextAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.h, строка 38 · prototype

```
bool FLocalizationTargetSetDetailCustomization::CanGatherTextAllTargets() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055624)

<a id="sym-1055648"></a>

## FLocalizationTargetSetDetailCustomization::GatherTextAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.h, строка 39 · prototype

```
void FLocalizationTargetSetDetailCustomization::GatherTextAllTargets()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055625)

<a id="sym-1055649"></a>

## FLocalizationTargetSetDetailCustomization::CanImportTextAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.h, строка 41 · prototype

```
bool FLocalizationTargetSetDetailCustomization::CanImportTextAllTargets() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055626)

<a id="sym-1055650"></a>

## FLocalizationTargetSetDetailCustomization::ImportTextAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.h, строка 42 · prototype

```
void FLocalizationTargetSetDetailCustomization::ImportTextAllTargets()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055627)

<a id="sym-1055651"></a>

## FLocalizationTargetSetDetailCustomization::CanExportTextAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.h, строка 44 · prototype

```
bool FLocalizationTargetSetDetailCustomization::CanExportTextAllTargets() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055628)

<a id="sym-1055652"></a>

## FLocalizationTargetSetDetailCustomization::ExportTextAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.h, строка 45 · prototype

```
void FLocalizationTargetSetDetailCustomization::ExportTextAllTargets()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055629)

<a id="sym-1055653"></a>

## FLocalizationTargetSetDetailCustomization::CanImportDialogueScriptAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.h, строка 47 · prototype

```
bool FLocalizationTargetSetDetailCustomization::CanImportDialogueScriptAllTargets() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055630)

<a id="sym-1055654"></a>

## FLocalizationTargetSetDetailCustomization::ImportDialogueScriptAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.h, строка 48 · prototype

```
void FLocalizationTargetSetDetailCustomization::ImportDialogueScriptAllTargets()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055631)

<a id="sym-1055655"></a>

## FLocalizationTargetSetDetailCustomization::CanExportDialogueScriptAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.h, строка 50 · prototype

```
bool FLocalizationTargetSetDetailCustomization::CanExportDialogueScriptAllTargets() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055632)

<a id="sym-1055656"></a>

## FLocalizationTargetSetDetailCustomization::ExportDialogueScriptAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.h, строка 51 · prototype

```
void FLocalizationTargetSetDetailCustomization::ExportDialogueScriptAllTargets()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055633)

<a id="sym-1055657"></a>

## FLocalizationTargetSetDetailCustomization::CanImportDialogueAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.h, строка 53 · prototype

```
bool FLocalizationTargetSetDetailCustomization::CanImportDialogueAllTargets() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055634)

<a id="sym-1055658"></a>

## FLocalizationTargetSetDetailCustomization::ImportDialogueAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.h, строка 54 · prototype

```
void FLocalizationTargetSetDetailCustomization::ImportDialogueAllTargets()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055635)

<a id="sym-1055659"></a>

## FLocalizationTargetSetDetailCustomization::CanCountWordsForAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.h, строка 56 · prototype

```
bool FLocalizationTargetSetDetailCustomization::CanCountWordsForAllTargets() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055636)

<a id="sym-1055660"></a>

## FLocalizationTargetSetDetailCustomization::CountWordsForAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.h, строка 57 · prototype

```
void FLocalizationTargetSetDetailCustomization::CountWordsForAllTargets()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055637)

<a id="sym-1055661"></a>

## FLocalizationTargetSetDetailCustomization::CanCompileTextAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.h, строка 59 · prototype

```
bool FLocalizationTargetSetDetailCustomization::CanCompileTextAllTargets() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055638)

<a id="sym-1055662"></a>

## FLocalizationTargetSetDetailCustomization::CompileTextAllTargets

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.h, строка 60 · prototype

```
void FLocalizationTargetSetDetailCustomization::CompileTextAllTargets()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055639)

<a id="sym-1055663"></a>

## FLocalizationTargetSetDetailCustomization::UpdateTargetFromReports

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.h, строка 62 · prototype

```
void FLocalizationTargetSetDetailCustomization::UpdateTargetFromReports(ULocalizationTarget * const LocalizationTarget)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055640)

<a id="sym-1055664"></a>

## FLocalizationTargetSetDetailCustomization::OnGenerateRow

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.h, строка 64 · prototype

```
TSharedRef<ITableRow> FLocalizationTargetSetDetailCustomization::OnGenerateRow(TSharedPtr<IPropertyHandle> TargetObjectPropertyHandle,const TSharedRef<STableViewBase> & Table)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055641)

<a id="sym-1055665"></a>

## FLocalizationTargetSetDetailCustomization::OnNewTargetButtonClicked

Source/Editor/LocalizationDashboard/Private/LocalizationTargetSetDetailCustomization.h, строка 65 · prototype

```
FReply FLocalizationTargetSetDetailCustomization::OnNewTargetButtonClicked()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055642)

<a id="sym-1055666"></a>

## SLocalizationDashboardTargetRow::Construct

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 51 · function

```
void SLocalizationDashboardTargetRow::Construct(const FTableRowArgs & InArgs,const TSharedRef<STableViewBase> & OwnerTableView,const TSharedRef<IPropertyUtilities> & InPropertyUtilities,const TSharedRef<IPropertyHandle> & InTargetObjectPropertyHandle)
```

AST · строки 51–57

```
53 Записывает в PropertyUtilities значение InPropertyUtilities
54 Записывает в TargetObjectPropertyHandle значение InTargetObjectPropertyHandle
56 Вызывает FSuperRowType::Construct(InArgs, OwnerTableView)
```

<a id="sym-1055667"></a>

## SLocalizationDashboardTargetRow::GenerateWidgetForColumn

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 59 · function

```
TSharedRef<SWidget> SLocalizationDashboardTargetRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 59–109

```
61 Объявляет — TSharedPtr<SWidget> Return;
63 Если (ColumnName == "Target")
66   Записывает в Return значение SNew(SHyperlink) .Text(this, &SLocalizationDashboardTargetRow::GetTargetName) .OnNavigate(this, &SLocalizationDashboardTargetRow::OnNavigate)
70 Иначе
70   Если (ColumnName == "Status")
72     Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
73     Если (LocalizationTarget)
76       Записывает в Return значение SNew(SLocalizationTargetStatusButton, *LocalizationTarget)
79   Иначе
79     Если (ColumnName == "WordCount")
82       Записывает в Return значение SNew(STextBlock) .Text(this, &SLocalizationDashboardTargetRow::GetWordCountText)
85     Иначе
85       Если (ColumnName == "Actions")
87         Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
88         Записывает в Return значение HorizontalBox
91         Операция — HorizontalBox->AddSlot() .FillWidth(1.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), TEXT("HoverHintOnly") ) .ToolTipText(LOCTEXT("DeleteButtonLabel", "Delete this target.")) .OnClicked(this, &SLocalizationDashboardTargetRow::EnqueueDeletion) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("LocalizationDashboard.DeleteTarget")) ] ]
108 Возвращает Return.IsValid() ? Return.ToSharedRef() : SNullWidget::NullWidget
```

<a id="sym-1055668"></a>

## SLocalizationDashboardTargetRow::GetTarget

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 111 · function

```
ULocalizationTarget * SLocalizationDashboardTargetRow::GetTarget() const
```

AST · строки 111–122

```
113 Если (TargetObjectPropertyHandle.IsValid() && TargetObjectPropertyHandle->IsValidHandle())
115   Объявляет — UObject* Object = nullptr;
116   Если (FPropertyAccess::Result::Success == TargetObjectPropertyHandle->GetValue(Object))
118     Возвращает Cast<ULocalizationTarget>(Object)
121 Возвращает nullptr
```

<a id="sym-1055669"></a>

## SLocalizationDashboardTargetRow::GetTargetSettings

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 124 · function

```
FLocalizationTargetSettings * SLocalizationDashboardTargetRow::GetTargetSettings() const
```

AST · строки 124–128

```
126 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
127 Возвращает LocalizationTarget ? &(LocalizationTarget->Settings) : nullptr
```

<a id="sym-1055670"></a>

## SLocalizationDashboardTargetRow::GetTargetName

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 130 · function

```
FText SLocalizationDashboardTargetRow::GetTargetName() const
```

AST · строки 130–134

```
132 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
133 Возвращает LocalizationTarget ? FText::FromString(LocalizationTarget->Settings.Name) : FText::GetEmpty()
```

<a id="sym-1055671"></a>

## SLocalizationDashboardTargetRow::OnNavigate

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 136 · function

```
void SLocalizationDashboardTargetRow::OnNavigate()
```

AST · строки 136–148

```
138 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
139 Если (LocalizationTarget)
141   Объявляет — FLocalizationDashboard* const LocalizationDashboard = FLocalizationDashboard::Get();
143   Если (LocalizationDashboard)
145     Записывает в TargetEditorDockTab значение LocalizationDashboard->ShowTargetEditorTab(LocalizationTarget)
```

<a id="sym-1055672"></a>

## SLocalizationDashboardTargetRow::GetCulturesText

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 150 · function

```
FText SLocalizationDashboardTargetRow::GetCulturesText() const
```

AST · строки 150–182

```
152 Объявляет — FLocalizationTargetSettings* const TargetSettings = GetTargetSettings();
153 Если (TargetSettings)
155   Объявляет — TArray<FString> OrderedCultureNames;
156   Перебор — for (const auto& CultureStatistics : TargetSettings->SupportedCulturesStatistics)
158     Вызывает OrderedCultureNames.Add(CultureStatistics.CultureName)
161   Объявляет — FString Result;
162   Перебор — for (FString& CultureName : OrderedCultureNames)
164     Объявляет — const FCulturePtr Culture = FInternationalization::Get().GetCulture(CultureName);
165     Если (Culture.IsValid())
167       Объявляет — const FString CultureDisplayName = Culture->GetDisplayName();
169       Если (!Result.IsEmpty())
171         Вызывает Result.Append(TEXT(", "))
174       Вызывает Result.Append(CultureDisplayName)
178   Возвращает FText::FromString(Result)
181 Возвращает FText::GetEmpty()
```

<a id="sym-1055673"></a>

## SLocalizationDashboardTargetRow::GetWordCount

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 184 · function

```
uint32 SLocalizationDashboardTargetRow::GetWordCount() const
```

AST · строки 184–188

```
186 Объявляет — FLocalizationTargetSettings* const TargetSettings = GetTargetSettings();
187 Возвращает TargetSettings && TargetSettings->SupportedCulturesStatistics.IsValidIndex(TargetSettings->NativeCultureIndex) ? TargetSettings->SupportedCulturesStatistics[TargetSettings->NativeCultureIndex].WordCount : 0
```

<a id="sym-1055674"></a>

## SLocalizationDashboardTargetRow::GetNativeWordCount

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 190 · function

```
uint32 SLocalizationDashboardTargetRow::GetNativeWordCount() const
```

AST · строки 190–194

```
192 Объявляет — FLocalizationTargetSettings* const TargetSettings = GetTargetSettings();
193 Возвращает TargetSettings && TargetSettings->SupportedCulturesStatistics.IsValidIndex(TargetSettings->NativeCultureIndex) ? TargetSettings->SupportedCulturesStatistics[TargetSettings->NativeCultureIndex].WordCount : 0
```

<a id="sym-1055675"></a>

## SLocalizationDashboardTargetRow::GetWordCountText

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 196 · function

```
FText SLocalizationDashboardTargetRow::GetWordCountText() const
```

AST · строки 196–199

```
198 Возвращает FText::AsNumber(GetWordCount())
```

<a id="sym-1055676"></a>

## SLocalizationDashboardTargetRow::UpdateTargetFromReports

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 201 · function

```
void SLocalizationDashboardTargetRow::UpdateTargetFromReports()
```

AST · строки 201–252

```
203 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
204 Если (LocalizationTarget)
245   Вызывает LocalizationTarget->UpdateWordCountsFromCSV()
246   Вызывает LocalizationTarget->UpdateStatusFromConflictReport()
```

<a id="sym-1055677"></a>

## SLocalizationDashboardTargetRow::CanGatherText

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 254 · function

```
bool SLocalizationDashboardTargetRow::CanGatherText() const
```

AST · строки 254–258

```
256 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
257 Возвращает LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex)
```

<a id="sym-1055678"></a>

## SLocalizationDashboardTargetRow::GatherText

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 260 · function

```
FReply SLocalizationDashboardTargetRow::GatherText()
```

AST · строки 260–297

```
262 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
263 Если (LocalizationTarget)
266   Объявляет — const bool bPromptUserToSave = true;
267   Объявляет — const bool bSaveMapPackages = true;
268   Объявляет — const bool bSaveContentPackages = true;
269   Объявляет — const bool bFastSave = false;
270   Объявляет — const bool bNotifyNoPackagesSaved = false;
271   Объявляет — const bool bCanBeDeclined = true;
272   Объявляет — bool DidPackagesNeedSaving;
273   Объявляет — const bool WerePackagesSaved = FEditorFileUtils::SaveDirtyPackages(bPromptUserToSave, bSaveMapPackages, bSaveContentPackages, bFastSave, bNotifyNoPackagesSaved, bCanBeDeclined, &DidPackagesNeedSaving);
275   Если (DidPackagesNeedSaving && !WerePackagesSaved)
278     Объявляет — const FText MessageText = NSLOCTEXT("LocalizationCultureActions", "UnsavedPackagesWarningDialogMessage", "There are unsaved changes. These changes may not be gathered from correctly.");
279     Объявляет — const FText TitleText = NSLOCTEXT("LocalizationCultureActions", "UnsavedPackagesWarningDialogTitle", "Unsaved Changes Before Gather");
280     Выбор ветви — switch(FMessageDialog::Open(EAppMsgType::OkCancel, MessageText, TitleText))
282       Ветка EAppReturnType::Cancel
284         Возвращает FReply::Handled()
290   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
291   Вызывает LocalizationCommandletTasks::GatherTextForTarget(ParentWindow.ToSharedRef(), LocalizationTarget)
293   Вызывает UpdateTargetFromReports()
296 Возвращает FReply::Handled()
```

<a id="sym-1055679"></a>

## SLocalizationDashboardTargetRow::CanImportText

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 299 · function

```
bool SLocalizationDashboardTargetRow::CanImportText() const
```

AST · строки 299–303

```
301 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
302 Возвращает LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex)
```

<a id="sym-1055680"></a>

## SLocalizationDashboardTargetRow::ImportText

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 305 · function

```
FReply SLocalizationDashboardTargetRow::ImportText()
```

AST · строки 305–337

```
307 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
308 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
309 Если (LocalizationTarget && DesktopPlatform)
311   Объявляет — void* ParentWindowWindowHandle = NULL;
312   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
313   Если (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid())
315     Записывает в ParentWindowWindowHandle значение ParentWindow->GetNativeWindow()->GetOSWindowHandle()
318   Объявляет — const FString DefaultPath = FPaths::ConvertRelativePathToFull(LocalizationConfigurationScript::GetDataDirectory(LocalizationTarget));
320   Объявляет — FText DialogTitle;
322   Объявляет — FFormatNamedArguments FormatArguments;
323   Вызывает FormatArguments.Add(TEXT("TargetName"), FText::FromString(LocalizationTarget->Settings.Name))
324   Записывает в DialogTitle значение FText::Format(LOCTEXT("ImportAllTranslationsForTargetDialogTitleFormat", "Import All Translations for {TargetName} from Directory"), FormatArguments)
328   Объявляет — FString OutputDirectory;
329   Если (DesktopPlatform->OpenDirectoryDialog(ParentWindowWindowHandle, DialogTitle.ToString(), DefaultPath, OutputDirectory))
331     Вызывает LocalizationCommandletTasks::ImportTextForTarget(ParentWindow.ToSharedRef(), LocalizationTarget, TOptional<FString>(OutputDirectory))
332     Вызывает UpdateTargetFromReports()
336 Возвращает FReply::Handled()
```

<a id="sym-1055681"></a>

## SLocalizationDashboardTargetRow::CanExportText

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 339 · function

```
bool SLocalizationDashboardTargetRow::CanExportText() const
```

AST · строки 339–343

```
341 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
342 Возвращает LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex)
```

<a id="sym-1055682"></a>

## SLocalizationDashboardTargetRow::ExportText

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 345 · function

```
FReply SLocalizationDashboardTargetRow::ExportText()
```

AST · строки 345–376

```
347 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
348 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
349 Если (LocalizationTarget && DesktopPlatform)
351   Объявляет — void* ParentWindowWindowHandle = NULL;
352   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
353   Если (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid())
355     Записывает в ParentWindowWindowHandle значение ParentWindow->GetNativeWindow()->GetOSWindowHandle()
358   Объявляет — const FString DefaultPath = FPaths::ConvertRelativePathToFull(LocalizationConfigurationScript::GetDataDirectory(LocalizationTarget));
360   Объявляет — FText DialogTitle;
362   Объявляет — FFormatNamedArguments FormatArguments;
363   Вызывает FormatArguments.Add(TEXT("TargetName"), FText::FromString(LocalizationTarget->Settings.Name))
364   Записывает в DialogTitle значение FText::Format(LOCTEXT("ExportAllTranslationsForTargetDialogTitleFormat", "Export All Translations for {TargetName} to Directory"), FormatArguments)
368   Объявляет — FString OutputDirectory;
369   Если (DesktopPlatform->OpenDirectoryDialog(ParentWindowWindowHandle, DialogTitle.ToString(), DefaultPath, OutputDirectory))
371     Вызывает LocalizationCommandletTasks::ExportTextForTarget(ParentWindow.ToSharedRef(), LocalizationTarget, TOptional<FString>(OutputDirectory))
375 Возвращает FReply::Handled()
```

<a id="sym-1055683"></a>

## SLocalizationDashboardTargetRow::CanImportDialogueScript

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 378 · function

```
bool SLocalizationDashboardTargetRow::CanImportDialogueScript() const
```

AST · строки 378–382

```
380 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
381 Возвращает LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex)
```

<a id="sym-1055684"></a>

## SLocalizationDashboardTargetRow::ImportDialogueScript

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 384 · function

```
FReply SLocalizationDashboardTargetRow::ImportDialogueScript()
```

AST · строки 384–416

```
386 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
387 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
388 Если (LocalizationTarget && DesktopPlatform)
390   Объявляет — void* ParentWindowWindowHandle = NULL;
391   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
392   Если (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid())
394     Записывает в ParentWindowWindowHandle значение ParentWindow->GetNativeWindow()->GetOSWindowHandle()
397   Объявляет — const FString DefaultPath = FPaths::ConvertRelativePathToFull(LocalizationConfigurationScript::GetDataDirectory(LocalizationTarget));
399   Объявляет — FText DialogTitle;
401   Объявляет — FFormatNamedArguments FormatArguments;
402   Вызывает FormatArguments.Add(TEXT("TargetName"), FText::FromString(LocalizationTarget->Settings.Name))
403   Записывает в DialogTitle значение FText::Format(LOCTEXT("ImportAllDialogueScriptsForTargetDialogTitleFormat", "Import All Dialogue Scripts for {TargetName} from Directory"), FormatArguments)
407   Объявляет — FString OutputDirectory;
408   Если (DesktopPlatform->OpenDirectoryDialog(ParentWindowWindowHandle, DialogTitle.ToString(), DefaultPath, OutputDirectory))
410     Вызывает LocalizationCommandletTasks::ImportDialogueScriptForTarget(ParentWindow.ToSharedRef(), LocalizationTarget, TOptional<FString>(OutputDirectory))
411     Вызывает UpdateTargetFromReports()
415 Возвращает FReply::Handled()
```

<a id="sym-1055685"></a>

## SLocalizationDashboardTargetRow::CanExportDialogueScript

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 418 · function

```
bool SLocalizationDashboardTargetRow::CanExportDialogueScript() const
```

AST · строки 418–422

```
420 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
421 Возвращает LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex)
```

<a id="sym-1055686"></a>

## SLocalizationDashboardTargetRow::ExportDialogueScript

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 424 · function

```
FReply SLocalizationDashboardTargetRow::ExportDialogueScript()
```

AST · строки 424–455

```
426 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
427 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
428 Если (LocalizationTarget && DesktopPlatform)
430   Объявляет — void* ParentWindowWindowHandle = NULL;
431   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
432   Если (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid())
434     Записывает в ParentWindowWindowHandle значение ParentWindow->GetNativeWindow()->GetOSWindowHandle()
437   Объявляет — const FString DefaultPath = FPaths::ConvertRelativePathToFull(LocalizationConfigurationScript::GetDataDirectory(LocalizationTarget));
439   Объявляет — FText DialogTitle;
441   Объявляет — FFormatNamedArguments FormatArguments;
442   Вызывает FormatArguments.Add(TEXT("TargetName"), FText::FromString(LocalizationTarget->Settings.Name))
443   Записывает в DialogTitle значение FText::Format(LOCTEXT("ExportAllDialogueScriptsForTargetDialogTitleFormat", "Export All Dialogue Scripts for {TargetName} to Directory"), FormatArguments)
447   Объявляет — FString OutputDirectory;
448   Если (DesktopPlatform->OpenDirectoryDialog(ParentWindowWindowHandle, DialogTitle.ToString(), DefaultPath, OutputDirectory))
450     Вызывает LocalizationCommandletTasks::ExportDialogueScriptForTarget(ParentWindow.ToSharedRef(), LocalizationTarget, TOptional<FString>(OutputDirectory))
454 Возвращает FReply::Handled()
```

<a id="sym-1055687"></a>

## SLocalizationDashboardTargetRow::CanImportDialogue

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 457 · function

```
bool SLocalizationDashboardTargetRow::CanImportDialogue() const
```

AST · строки 457–461

```
459 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
460 Возвращает LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex)
```

<a id="sym-1055688"></a>

## SLocalizationDashboardTargetRow::ImportDialogue

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 463 · function

```
FReply SLocalizationDashboardTargetRow::ImportDialogue()
```

AST · строки 463–485

```
465 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
466 Если (LocalizationTarget)
470   Объявляет — TArray<ULocalizationTarget*> Targets;
471   Вызывает Targets.Add(LocalizationTarget)
473   Если (!LocalizationCommandletTasks::ReportLoadedAudioAssets(Targets))
475     Возвращает FReply::Handled()
480   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
481   Вызывает LocalizationCommandletTasks::ImportDialogueForTarget(ParentWindow.ToSharedRef(), LocalizationTarget)
484 Возвращает FReply::Handled()
```

<a id="sym-1055689"></a>

## SLocalizationDashboardTargetRow::CanCountWords

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 487 · function

```
bool SLocalizationDashboardTargetRow::CanCountWords() const
```

AST · строки 487–491

```
489 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
490 Возвращает LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex)
```

<a id="sym-1055690"></a>

## SLocalizationDashboardTargetRow::CountWords

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 493 · function

```
FReply SLocalizationDashboardTargetRow::CountWords()
```

AST · строки 493–507

```
495 Объявляет — bool HasSucceeded = false;
497 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
498 Если (LocalizationTarget)
500   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
501   Вызывает LocalizationCommandletTasks::GenerateWordCountReportForTarget(ParentWindow.ToSharedRef(), LocalizationTarget)
503   Вызывает UpdateTargetFromReports()
506 Возвращает FReply::Handled()
```

<a id="sym-1055691"></a>

## SLocalizationDashboardTargetRow::CanCompileText

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 509 · function

```
bool SLocalizationDashboardTargetRow::CanCompileText() const
```

AST · строки 509–513

```
511 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
512 Возвращает LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex)
```

<a id="sym-1055692"></a>

## SLocalizationDashboardTargetRow::CompileText

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 515 · function

```
FReply SLocalizationDashboardTargetRow::CompileText()
```

AST · строки 515–526

```
517 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
518 Если (LocalizationTarget)
521   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
522   Вызывает LocalizationCommandletTasks::CompileTextForTarget(ParentWindow.ToSharedRef(), LocalizationTarget)
525 Возвращает FReply::Handled()
```

<a id="sym-1055693"></a>

## SLocalizationDashboardTargetRow::EnqueueDeletion

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 528 · function

```
FReply SLocalizationDashboardTargetRow::EnqueueDeletion()
```

AST · строки 528–532

```
530 Вызывает PropertyUtilities->EnqueueDeferredAction(FSimpleDelegate::CreateSP(this, &SLocalizationDashboardTargetRow::Delete))
531 Возвращает FReply::Handled()
```

<a id="sym-1055694"></a>

## SLocalizationDashboardTargetRow::Delete

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.cpp, строка 534 · function

```
void SLocalizationDashboardTargetRow::Delete()
```

AST · строки 534–579

```
536 Объявляет — static bool IsExecuting = false;
537 Если (!IsExecuting)
539   Объявляет — TGuardValue<bool> ReentranceGuard(IsExecuting, true);
541   Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
542   Если (LocalizationTarget)
545     Объявляет — const FText FormatPattern = NSLOCTEXT("LocalizationDashboard", "DeleteTargetConfirmationDialogMessage", "This action can not be undone and data will be permanently lost. Are you sure you would like to delete {TargetName}?");
546     Объявляет — FFormatNamedArguments Arguments;
547     Вызывает Arguments.Add(TEXT("TargetName"), FText::FromString(LocalizationTarget->Settings.Name))
548     Объявляет — const FText MessageText = FText::Format(FormatPattern, Arguments);
549     Объявляет — const FText TitleText = NSLOCTEXT("LocalizationDashboard", "DeleteTargetConfirmationDialogTitle", "Confirm Target Deletion");
551     Выбор ветви — switch(FMessageDialog::Open(EAppMsgType::OkCancel, MessageText, TitleText))
553       Ветка EAppReturnType::Ok
555         Вызывает LocalizationTarget->DeleteFiles()
558         Если (TargetEditorDockTab.IsValid())
560           Объявляет — const TSharedPtr<SDockTab> OldTargetEditorTab = TargetEditorDockTab.Pin();
561           Вызывает OldTargetEditorTab->RequestCloseTab()
565         Объявляет — const TSharedPtr<IPropertyHandle> ParentPropertyHandle = TargetObjectPropertyHandle->GetParentHandle();
566         Если (ParentPropertyHandle.IsValid() && ParentPropertyHandle->IsValidHandle())
568           Объявляет — const TSharedPtr<IPropertyHandleArray> ParentArrayPropertyHandle = ParentPropertyHandle->AsArray();
569           Если (ParentArrayPropertyHandle.IsValid())
571             Вызывает ParentArrayPropertyHandle->DeleteItem(TargetObjectPropertyHandle->GetIndexInArray())
575         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1055695"></a>

## SLocalizationDashboardTargetRow::Construct

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 27 · prototype

```
void SLocalizationDashboardTargetRow::Construct(const FTableRowArgs & InArgs,const TSharedRef<STableViewBase> & OwnerTableView,const TSharedRef<IPropertyUtilities> & InPropertyUtilities,const TSharedRef<IPropertyHandle> & InTargetObjectPropertyHandle)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055666)

<a id="sym-1055696"></a>

## SLocalizationDashboardTargetRow::GenerateWidgetForColumn

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 28 · prototype

```
TSharedRef<SWidget> SLocalizationDashboardTargetRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055667)

<a id="sym-1055697"></a>

## SLocalizationDashboardTargetRow::GetTarget

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 31 · prototype

```
ULocalizationTarget * SLocalizationDashboardTargetRow::GetTarget() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055668)

<a id="sym-1055698"></a>

## SLocalizationDashboardTargetRow::GetTargetSettings

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 32 · prototype

```
FLocalizationTargetSettings * SLocalizationDashboardTargetRow::GetTargetSettings() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055669)

<a id="sym-1055699"></a>

## SLocalizationDashboardTargetRow::GetTargetName

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 34 · prototype

```
FText SLocalizationDashboardTargetRow::GetTargetName() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055670)

<a id="sym-1055700"></a>

## SLocalizationDashboardTargetRow::OnNavigate

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 35 · prototype

```
void SLocalizationDashboardTargetRow::OnNavigate()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055671)

<a id="sym-1055701"></a>

## SLocalizationDashboardTargetRow::GetCulturesText

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 37 · prototype

```
FText SLocalizationDashboardTargetRow::GetCulturesText() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055672)

<a id="sym-1055702"></a>

## SLocalizationDashboardTargetRow::GetWordCount

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 39 · prototype

```
uint32 SLocalizationDashboardTargetRow::GetWordCount() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055673)

<a id="sym-1055703"></a>

## SLocalizationDashboardTargetRow::GetNativeWordCount

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 40 · prototype

```
uint32 SLocalizationDashboardTargetRow::GetNativeWordCount() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055674)

<a id="sym-1055704"></a>

## SLocalizationDashboardTargetRow::GetWordCountText

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 41 · prototype

```
FText SLocalizationDashboardTargetRow::GetWordCountText() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055675)

<a id="sym-1055705"></a>

## SLocalizationDashboardTargetRow::UpdateTargetFromReports

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 43 · prototype

```
void SLocalizationDashboardTargetRow::UpdateTargetFromReports()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055676)

<a id="sym-1055706"></a>

## SLocalizationDashboardTargetRow::CanGatherText

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 45 · prototype

```
bool SLocalizationDashboardTargetRow::CanGatherText() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055677)

<a id="sym-1055707"></a>

## SLocalizationDashboardTargetRow::GatherText

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 46 · prototype

```
FReply SLocalizationDashboardTargetRow::GatherText()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055678)

<a id="sym-1055708"></a>

## SLocalizationDashboardTargetRow::CanImportText

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 48 · prototype

```
bool SLocalizationDashboardTargetRow::CanImportText() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055679)

<a id="sym-1055709"></a>

## SLocalizationDashboardTargetRow::ImportText

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 49 · prototype

```
FReply SLocalizationDashboardTargetRow::ImportText()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055680)

<a id="sym-1055710"></a>

## SLocalizationDashboardTargetRow::CanExportText

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 51 · prototype

```
bool SLocalizationDashboardTargetRow::CanExportText() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055681)

<a id="sym-1055711"></a>

## SLocalizationDashboardTargetRow::ExportText

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 52 · prototype

```
FReply SLocalizationDashboardTargetRow::ExportText()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055682)

<a id="sym-1055712"></a>

## SLocalizationDashboardTargetRow::CanImportDialogueScript

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 54 · prototype

```
bool SLocalizationDashboardTargetRow::CanImportDialogueScript() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055683)

<a id="sym-1055713"></a>

## SLocalizationDashboardTargetRow::ImportDialogueScript

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 55 · prototype

```
FReply SLocalizationDashboardTargetRow::ImportDialogueScript()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055684)

<a id="sym-1055714"></a>

## SLocalizationDashboardTargetRow::CanExportDialogueScript

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 57 · prototype

```
bool SLocalizationDashboardTargetRow::CanExportDialogueScript() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055685)

<a id="sym-1055715"></a>

## SLocalizationDashboardTargetRow::ExportDialogueScript

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 58 · prototype

```
FReply SLocalizationDashboardTargetRow::ExportDialogueScript()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055686)

<a id="sym-1055716"></a>

## SLocalizationDashboardTargetRow::CanImportDialogue

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 60 · prototype

```
bool SLocalizationDashboardTargetRow::CanImportDialogue() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055687)

<a id="sym-1055717"></a>

## SLocalizationDashboardTargetRow::ImportDialogue

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 61 · prototype

```
FReply SLocalizationDashboardTargetRow::ImportDialogue()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055688)

<a id="sym-1055718"></a>

## SLocalizationDashboardTargetRow::CanCountWords

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 63 · prototype

```
bool SLocalizationDashboardTargetRow::CanCountWords() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055689)

<a id="sym-1055719"></a>

## SLocalizationDashboardTargetRow::CountWords

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 64 · prototype

```
FReply SLocalizationDashboardTargetRow::CountWords()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055690)

<a id="sym-1055720"></a>

## SLocalizationDashboardTargetRow::CanCompileText

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 66 · prototype

```
bool SLocalizationDashboardTargetRow::CanCompileText() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055691)

<a id="sym-1055721"></a>

## SLocalizationDashboardTargetRow::CompileText

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 67 · prototype

```
FReply SLocalizationDashboardTargetRow::CompileText()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055692)

<a id="sym-1055722"></a>

## SLocalizationDashboardTargetRow::EnqueueDeletion

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 69 · prototype

```
FReply SLocalizationDashboardTargetRow::EnqueueDeletion()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055693)

<a id="sym-1055723"></a>

## SLocalizationDashboardTargetRow::Delete

Source/Editor/LocalizationDashboard/Private/SLocalizationDashboardTargetRow.h, строка 70 · prototype

```
void SLocalizationDashboardTargetRow::Delete()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055694)

<a id="sym-1055724"></a>

## SLocalizationTargetEditor::Construct

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditor.cpp, строка 21 · function

```
void SLocalizationTargetEditor::Construct(const FArguments & InArgs,ULocalizationTargetSet * const InProjectSettings,ULocalizationTarget * const InLocalizationTarget,const FIsPropertyEditingEnabled & IsPropertyEditingEnabled)
```

AST · строки 21–40

```
23 Вызывает check(InProjectSettings->TargetObjects.Contains(InLocalizationTarget))
24 Записывает в LocalizationTarget значение InLocalizationTarget
26 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
27 Объявляет — FDetailsViewArgs DetailsViewArgs;
28 Записывает в DetailsViewArgs.bAllowSearch значение false
29 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
31 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyModule.CreateDetailView(DetailsViewArgs);
32 Вызывает DetailsView->SetObject(InLocalizationTarget, true)
33 Вызывает DetailsView->SetIsPropertyEditingEnabledDelegate(IsPropertyEditingEnabled)
34 Вызывает DetailsView->OnFinishedChangingProperties().AddSP(this, &SLocalizationTargetEditor::OnFinishedChangingProperties)
36 Операция — ChildSlot [ DetailsView ]
```

<a id="sym-1055725"></a>

## SLocalizationTargetEditor::OnFinishedChangingProperties

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditor.cpp, строка 42 · function

```
void SLocalizationTargetEditor::OnFinishedChangingProperties(const FPropertyChangedEvent & InEvent)
```

AST · строки 42–49

```
44 Если (ULocalizationTarget* LocalizationTargetPtr = LocalizationTarget.Get())
47   Вызывает LocalizationConfigurationScript::GenerateAllConfigFiles(LocalizationTargetPtr)
```

<a id="sym-1055726"></a>

## SLocalizationTargetEditor::SLATE_BEGIN_ARGS

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditor.h, строка 18 · function

```
SLocalizationTargetEditor::SLATE_BEGIN_ARGS(SLocalizationTargetEditor)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1055727"></a>

## SLocalizationTargetEditor::SLATE_END_ARGS

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditor.h, строка 19 · prototype

```
SLocalizationTargetEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1055728"></a>

## SLocalizationTargetEditor::OnFinishedChangingProperties

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditor.h, строка 24 · prototype

```
void SLocalizationTargetEditor::OnFinishedChangingProperties(const FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055725)

<a id="sym-1055729"></a>

## SLocalizationTargetEditorCultureRow::Construct

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 24 · function

```
void SLocalizationTargetEditorCultureRow::Construct(const FTableRowArgs & InArgs,const TSharedRef<STableViewBase> & OwnerTableView,const TSharedRef<IPropertyUtilities> & InPropertyUtilities,const TSharedRef<IPropertyHandle> & InTargetSettingsPropertyHandle,const int32 InCultureIndex)
```

AST · строки 24–31

```
26 Записывает в PropertyUtilities значение InPropertyUtilities
27 Записывает в TargetSettingsPropertyHandle значение InTargetSettingsPropertyHandle
28 Записывает в CultureIndex значение InCultureIndex
30 Вызывает FSuperRowType::Construct(InArgs, OwnerTableView)
```

<a id="sym-1055730"></a>

## SLocalizationTargetEditorCultureRow::GenerateWidgetForColumn

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 33 · function

```
TSharedRef<SWidget> SLocalizationTargetEditorCultureRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 33–222

```
35 Объявляет — TSharedPtr<SWidget> Return;
37 Если (ColumnName == "IsNative")
39   Записывает в Return значение SNew(SCheckBox) .Style(&FCoreStyle::Get().GetWidgetStyle< FCheckBoxStyle >("RadioButton")) .IsChecked_Lambda([this](){return IsNativeCultureForTarget() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked;}) .OnCheckStateChanged(this, &SLocalizationTargetEditorCultureRow::OnNativeCultureCheckStateChanged)
44 Иначе
44   Если (ColumnName == "Culture")
47     Записывает в Return значение SNew(STextBlock) .Text(this, &SLocalizationTargetEditorCultureRow::GetCultureDisplayName) .ToolTipText(this, &SLocalizationTargetEditorCultureRow::GetCultureName)
51   Иначе
51     Если (ColumnName == "WordCount")
54       Записывает в Return значение SNew(SOverlay) +SOverlay::Slot() .VAlign(VAlign_Fill) .Padding(0.0f) [ SNew(SProgressBar) .Percent(this, &SLocalizationTargetEditorCultureRow::GetProgressPercentage) ] +SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.0f) [ SNew(STextBlock) .Text(this, &SLocalizationTargetEditorCultureRow::GetWordCountText) ]
71     Иначе
71       Если (ColumnName == "Actions")
73         Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
74         Записывает в Return значение HorizontalBox
77         Операция — HorizontalBox->AddSlot() .FillWidth(1.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), TEXT("HoverHintOnly") ) .ToolTipText( NSLOCTEXT("LocalizationTargetCultureActions", "EditButtonLabel", "Edit translations for this culture.") ) .IsEnabled(this, &SLocalizationTargetEditorCultureRow::CanEditText) .OnClicked(this, &SLocalizationTargetEditorCultureRow::EditText) .Content() [ SNew(SImage) .Image( FAppStyle::GetBrush("LocalizationTargetEditor.EditTranslations") ) ] ]
95         Операция — HorizontalBox->AddSlot() .FillWidth(1.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), TEXT("HoverHintOnly") ) .ToolTipText( NSLOCTEXT("LocalizationTargetCultureActions", "ImportTextButtonLabel", "Import translations for this culture.") ) .IsEnabled(this, &SLocalizationTargetEditorCultureRow::CanImportText) .OnClicked(this, &SLocalizationTargetEditorCultureRow::ImportText) .Content() [ SNew(SImage) .Image( FAppStyle::GetBrush("LocalizationTargetEditor.ImportTextCulture") ) ] ]
113         Операция — HorizontalBox->AddSlot() .FillWidth(1.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), TEXT("HoverHintOnly") ) .ToolTipText(NSLOCTEXT("LocalizationTargetCultureActions", "ExportTextButtonLabel", "Export translations for this culture.")) .IsEnabled(this, &SLocalizationTargetEditorCultureRow::CanExportText) .OnClicked(this, &SLocalizationTargetEditorCultureRow::ExportText) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("LocalizationTargetEditor.ExportTextCulture")) ] ]
131         Операция — HorizontalBox->AddSlot() .FillWidth(1.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("HoverHintOnly")) .ToolTipText(NSLOCTEXT("LocalizationTargetCultureActions", "ImportDialogueScriptButtonLabel", "Import dialogue scripts for this culture.")) .IsEnabled(this, &SLocalizationTargetEditorCultureRow::CanImportDialogueScript) .OnClicked(this, &SLocalizationTargetEditorCultureRow::ImportDialogueScript) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("LocalizationTargetEditor.ImportDialogueScriptCulture")) ] ]
149         Операция — HorizontalBox->AddSlot() .FillWidth(1.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("HoverHintOnly")) .ToolTipText(NSLOCTEXT("LocalizationTargetCultureActions", "ExportDialogueScriptButtonLabel", "Export dialogue scripts for this culture.")) .IsEnabled(this, &SLocalizationTargetEditorCultureRow::CanExportDialogueScript) .OnClicked(this, &SLocalizationTargetEditorCultureRow::ExportDialogueScript) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("LocalizationTargetEditor.ExportDialogueScriptCulture")) ] ]
167         Операция — HorizontalBox->AddSlot() .FillWidth(1.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("HoverHintOnly")) .ToolTipText(NSLOCTEXT("LocalizationTargetCultureActions", "ImportDialogueButtonLabel", "Import dialogue WAV files for this culture.")) .IsEnabled(this, &SLocalizationTargetEditorCultureRow::CanImportDialogue) .OnClicked(this, &SLocalizationTargetEditorCultureRow::ImportDialogue) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("LocalizationTargetEditor.ImportDialogueCulture")) ] ]
185         Операция — HorizontalBox->AddSlot() .FillWidth(1.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("HoverHintOnly")) .ToolTipText(NSLOCTEXT("LocalizationTargetCultureActions", "CompileTextButtonLabel", "Compile translations for this culture.")) .IsEnabled(this, &SLocalizationTargetEditorCultureRow::CanCompileText) .OnClicked(this, &SLocalizationTargetEditorCultureRow::CompileText) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("LocalizationTargetEditor.CompileTextCulture")) ] ]
203         Операция — HorizontalBox->AddSlot() .FillWidth(1.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), TEXT("HoverHintOnly") ) .ToolTipText(NSLOCTEXT("LocalizationTargetActions", "DeleteButtonLabel", "Delete this culture.")) .IsEnabled(this, &SLocalizationTargetEditorCultureRow::CanDelete) .OnClicked(this, &SLocalizationTargetEditorCultureRow::EnqueueDeletion) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("LocalizationTargetEditor.DeleteCulture")) ] ]
221 Возвращает Return.IsValid() ? Return.ToSharedRef() : SNullWidget::NullWidget
```

<a id="sym-1055731"></a>

## SLocalizationTargetEditorCultureRow::GenerateWidgetForColumn::__anond65cf17c0102

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 41 · function

```
SLocalizationTargetEditorCultureRow::GenerateWidgetForColumn::__anond65cf17c0102()
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — [this]
41 Возвращает IsNativeCultureForTarget() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1055732"></a>

## SLocalizationTargetEditorCultureRow::GetTarget

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 224 · function

```
ULocalizationTarget * SLocalizationTargetEditorCultureRow::GetTarget() const
```

AST · строки 224–233

```
226 Если (TargetSettingsPropertyHandle.IsValid() && TargetSettingsPropertyHandle->IsValidHandle())
228   Объявляет — TArray<UObject*> OuterObjects;
229   Вызывает TargetSettingsPropertyHandle->GetOuterObjects(OuterObjects)
230   Возвращает CastChecked<ULocalizationTarget>(OuterObjects.Top())
232 Возвращает nullptr
```

<a id="sym-1055733"></a>

## SLocalizationTargetEditorCultureRow::GetTargetSettings

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 235 · function

```
FLocalizationTargetSettings * SLocalizationTargetEditorCultureRow::GetTargetSettings() const
```

AST · строки 235–244

```
237 Если (TargetSettingsPropertyHandle.IsValid() && TargetSettingsPropertyHandle->IsValidHandle())
239   Объявляет — TArray<void*> RawData;
240   Вызывает TargetSettingsPropertyHandle->AccessRawData(RawData)
241   Возвращает RawData.Num() ? reinterpret_cast<FLocalizationTargetSettings*>(RawData.Top()) : nullptr
243 Возвращает nullptr
```

<a id="sym-1055734"></a>

## SLocalizationTargetEditorCultureRow::GetCultureStatistics

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 246 · function

```
FCultureStatistics * SLocalizationTargetEditorCultureRow::GetCultureStatistics() const
```

AST · строки 246–254

```
248 Объявляет — FLocalizationTargetSettings* const TargetSettings = GetTargetSettings();
249 Если (TargetSettings)
251   Возвращает &TargetSettings->SupportedCulturesStatistics[CultureIndex]
253 Возвращает nullptr
```

<a id="sym-1055735"></a>

## SLocalizationTargetEditorCultureRow::GetCulture

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 256 · function

```
FCulturePtr SLocalizationTargetEditorCultureRow::GetCulture() const
```

AST · строки 256–264

```
258 Объявляет — FCultureStatistics* const CultureStatistics = GetCultureStatistics();
259 Если (CultureStatistics)
261   Возвращает FInternationalization::Get().GetCulture(CultureStatistics->CultureName)
263 Возвращает nullptr
```

<a id="sym-1055736"></a>

## SLocalizationTargetEditorCultureRow::IsNativeCultureForTarget

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 266 · function

```
bool SLocalizationTargetEditorCultureRow::IsNativeCultureForTarget() const
```

AST · строки 266–270

```
268 Объявляет — FLocalizationTargetSettings* const TargetSettings = GetTargetSettings();
269 Возвращает TargetSettings->SupportedCulturesStatistics.IsValidIndex(TargetSettings->NativeCultureIndex) && &(TargetSettings->SupportedCulturesStatistics[TargetSettings->NativeCultureIndex]) == GetCultureStatistics()
```

<a id="sym-1055737"></a>

## SLocalizationTargetEditorCultureRow::OnNativeCultureCheckStateChanged

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 272 · function

```
void SLocalizationTargetEditorCultureRow::OnNativeCultureCheckStateChanged(const ECheckBoxState CheckState)
```

AST · строки 272–305

```
274 Объявляет — FLocalizationTargetSettings* const TargetSettings = GetTargetSettings();
276 Если (TargetSettings && TargetSettingsPropertyHandle.IsValid() && TargetSettingsPropertyHandle->IsValidHandle() && CheckState == ECheckBoxState::Checked)
278   Объявляет — const FText FormatPattern = LOCTEXT("ChangingNativeCultureWarningMessage", "This action can not be undone and all translations be permanently lost. Are you sure you would like to set the native culture to {CultureName}?");
279   Объявляет — FFormatNamedArguments Arguments;
280   Вызывает Arguments.Add(TEXT("CultureName"), GetCultureDisplayName())
281   Объявляет — const FText MessageText = FText::Format(FormatPattern, Arguments);
282   Объявляет — const FText TitleText = LOCTEXT("ChangingNativeCultureWarningDialogTitle", "Change Native Culture");
284   Выбор ветви — switch(FMessageDialog::Open(EAppMsgType::YesNo, MessageText, TitleText))
286     Ветка EAppReturnType::Yes
288       Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
289       Если (LocalizationTarget)
292         Объявляет — const FString DataDirectory = LocalizationConfigurationScript::GetDataDirectory(LocalizationTarget);
293         Вызывает IFileManager::Get().DeleteDirectory(*DataDirectory, false, true)
296       Вызывает UpdateTargetFromReports()
298       Вызывает TargetSettingsPropertyHandle->NotifyPreChange()
299       Записывает в TargetSettings->NativeCultureIndex значение CultureIndex
300       Вызывает TargetSettingsPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
302       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1055738"></a>

## SLocalizationTargetEditorCultureRow::GetWordCount

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 307 · function

```
uint32 SLocalizationTargetEditorCultureRow::GetWordCount() const
```

AST · строки 307–315

```
309 Объявляет — FCultureStatistics* const CultureStatistics = GetCultureStatistics();
310 Если (CultureStatistics)
312   Возвращает CultureStatistics->WordCount
314 Возвращает 0
```

<a id="sym-1055739"></a>

## SLocalizationTargetEditorCultureRow::GetNativeWordCount

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 317 · function

```
uint32 SLocalizationTargetEditorCultureRow::GetNativeWordCount() const
```

AST · строки 317–321

```
319 Объявляет — FLocalizationTargetSettings* const TargetSettings = GetTargetSettings();
320 Возвращает TargetSettings && TargetSettings->SupportedCulturesStatistics.IsValidIndex(TargetSettings->NativeCultureIndex) ? TargetSettings->SupportedCulturesStatistics[TargetSettings->NativeCultureIndex].WordCount : 0
```

<a id="sym-1055740"></a>

## SLocalizationTargetEditorCultureRow::GetCultureDisplayName

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 323 · function

```
FText SLocalizationTargetEditorCultureRow::GetCultureDisplayName() const
```

AST · строки 323–327

```
325 Объявляет — const FCulturePtr Culture = GetCulture();
326 Возвращает Culture.IsValid() ? FText::FromString(Culture->GetDisplayName()) : FText::GetEmpty()
```

<a id="sym-1055741"></a>

## SLocalizationTargetEditorCultureRow::GetCultureName

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 329 · function

```
FText SLocalizationTargetEditorCultureRow::GetCultureName() const
```

AST · строки 329–333

```
331 Объявляет — const FCulturePtr Culture = GetCulture();
332 Возвращает Culture.IsValid() ? FText::FromString(Culture->GetName()) : FText::GetEmpty()
```

<a id="sym-1055742"></a>

## SLocalizationTargetEditorCultureRow::GetWordCountText

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 335 · function

```
FText SLocalizationTargetEditorCultureRow::GetWordCountText() const
```

AST · строки 335–342

```
337 Объявляет — FFormatNamedArguments Arguments;
338 Вызывает Arguments.Add(TEXT("TranslatedWordCount"), FText::AsNumber(GetWordCount()))
339 Объявляет — TOptional<float> Percentage = GetProgressPercentage();
340 Вызывает Arguments.Add(TEXT("TranslatedPercentage"), FText::AsPercent(Percentage.IsSet() ? Percentage.GetValue() : 0.0f))
341 Возвращает FText::Format(LOCTEXT("CultureWordCountProgressFormat", "{TranslatedWordCount} ({TranslatedPercentage})"), Arguments)
```

<a id="sym-1055743"></a>

## SLocalizationTargetEditorCultureRow::GetProgressPercentage

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 344 · function

```
TOptional<float> SLocalizationTargetEditorCultureRow::GetProgressPercentage() const
```

AST · строки 344–349

```
346 Объявляет — uint32 WordCount = GetWordCount();
347 Объявляет — uint32 NativeWordCount = GetNativeWordCount();
348 Возвращает IsNativeCultureForTarget() ? 1.0f : NativeWordCount != 0 ? float(WordCount) / float(NativeWordCount) : 0.0f
```

<a id="sym-1055744"></a>

## SLocalizationTargetEditorCultureRow::UpdateTargetFromReports

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 351 · function

```
void SLocalizationTargetEditorCultureRow::UpdateTargetFromReports()
```

AST · строки 351–391

```
353 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
354 Если (LocalizationTarget)
356   Объявляет — TArray< TSharedPtr<IPropertyHandle> > WordCountPropertyHandles;
358   Если (TargetSettingsPropertyHandle.IsValid() && TargetSettingsPropertyHandle->IsValidHandle())
360     Объявляет — const TSharedPtr<IPropertyHandle> SupportedCulturesStatisticsPropertyHandle = TargetSettingsPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLocalizationTargetSettings, SupportedCulturesStatistics));
361     Если (SupportedCulturesStatisticsPropertyHandle.IsValid() && SupportedCulturesStatisticsPropertyHandle->IsValidHandle())
363       Объявляет — uint32 SupportedCultureCount = 0;
364       Вызывает SupportedCulturesStatisticsPropertyHandle->GetNumChildren(SupportedCultureCount)
365       Цикл — for (uint32 i = 0; i < SupportedCultureCount; ++i)
367         Объявляет — const TSharedPtr<IPropertyHandle> ElementPropertyHandle = SupportedCulturesStatisticsPropertyHandle->GetChildHandle(i);
368         Если (ElementPropertyHandle.IsValid() && ElementPropertyHandle->IsValidHandle())
370           Объявляет — const TSharedPtr<IPropertyHandle> WordCountPropertyHandle = SupportedCulturesStatisticsPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FCultureStatistics, WordCount));
371           Если (WordCountPropertyHandle.IsValid() && WordCountPropertyHandle->IsValidHandle())
373             Вызывает WordCountPropertyHandles.Add(WordCountPropertyHandle)
380   Перебор — for (const TSharedPtr<IPropertyHandle>& WordCountPropertyHandle : WordCountPropertyHandles)
382     Вызывает WordCountPropertyHandle->NotifyPreChange()
384   Вызывает LocalizationTarget->UpdateWordCountsFromCSV()
385   Вызывает LocalizationTarget->UpdateStatusFromConflictReport()
386   Перебор — for (const TSharedPtr<IPropertyHandle>& WordCountPropertyHandle : WordCountPropertyHandles)
388     Вызывает WordCountPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-1055745"></a>

## SLocalizationTargetEditorCultureRow::CanEditText

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 393 · function

```
bool SLocalizationTargetEditorCultureRow::CanEditText() const
```

AST · строки 393–398

```
395 Объявляет — const FCulturePtr Culture = GetCulture();
396 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
397 Возвращает Culture.IsValid() && LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex)
```

<a id="sym-1055746"></a>

## SLocalizationTargetEditorCultureRow::EditText

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 400 · function

```
FReply SLocalizationTargetEditorCultureRow::EditText()
```

AST · строки 400–417

```
402 Объявляет — const FCulturePtr Culture = GetCulture();
403 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
404 Если (Culture.IsValid() && LocalizationTarget)
406   Объявляет — FString NativeCultureName;
407   Если (LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex))
409     Записывает в NativeCultureName значение LocalizationTarget->Settings.SupportedCulturesStatistics[LocalizationTarget->Settings.NativeCultureIndex].CultureName
412   Вызывает FModuleManager::Get().LoadModuleChecked("TranslationEditor")
413   Вызывает ITranslationEditor::OpenTranslationEditor(LocalizationTarget, Culture->GetName())
416 Возвращает FReply::Handled()
```

<a id="sym-1055747"></a>

## SLocalizationTargetEditorCultureRow::CanImportText

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 419 · function

```
bool SLocalizationTargetEditorCultureRow::CanImportText() const
```

AST · строки 419–424

```
421 Объявляет — const FCulturePtr Culture = GetCulture();
422 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
423 Возвращает Culture.IsValid() && LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex)
```

<a id="sym-1055748"></a>

## SLocalizationTargetEditorCultureRow::ImportText

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 426 · function

```
FReply SLocalizationTargetEditorCultureRow::ImportText()
```

AST · строки 426–470

```
428 Объявляет — const FCulturePtr Culture = GetCulture();
429 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
430 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
431 Если (Culture.IsValid() && LocalizationTarget && DesktopPlatform)
433   Объявляет — void* ParentWindowWindowHandle = NULL;
435   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
436   Если (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid())
438     Записывает в ParentWindowWindowHandle значение ParentWindow->GetNativeWindow()->GetOSWindowHandle()
442   Объявляет — const FString POFileName = LocalizationConfigurationScript::GetDefaultPOFileName(LocalizationTarget);
443   Объявляет — const FString POFileTypeDescription = LOCTEXT("PortableObjectFileDescription", "Portable Object").ToString();
444   Объявляет — const FString POFileExtension = FPaths::GetExtension(POFileName);
445   Объявляет — const FString POFileExtensionWildcard = FString::Printf(TEXT("*.%s"), *POFileExtension);
446   Объявляет — const FString FileTypes = FString::Printf(TEXT("%s (%s)|%s"), *POFileTypeDescription, *POFileExtensionWildcard, *POFileExtensionWildcard);
447   Объявляет — const FString DefaultFilename = POFileName;
448   Объявляет — const FString DefaultPath = FPaths::GetPath(LocalizationConfigurationScript::GetDefaultPOPath(LocalizationTarget, Culture->GetName()));
450   Объявляет — FText DialogTitle;
452   Объявляет — FFormatNamedArguments FormatArguments;
453   Вызывает FormatArguments.Add(TEXT("TargetName"), FText::FromString(LocalizationTarget->Settings.Name))
454   Вызывает FormatArguments.Add(TEXT("CultureName"), FText::FromString(Culture->GetDisplayName()))
455   Записывает в DialogTitle значение FText::Format(LOCTEXT("ImportSpecificTranslationsForTargetDialogTitleFormat", "Import {CultureName} Translations for {TargetName} from Directory"), FormatArguments)
459   Объявляет — TArray<FString> OpenFilenames;
460   Если (DesktopPlatform->OpenFileDialog(ParentWindowWindowHandle, DialogTitle.ToString(), DefaultPath, DefaultFilename, FileTypes, 0, OpenFilenames))
462     Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
463     Вызывает LocalizationCommandletTasks::ImportTextForCulture(ParentWindow.ToSharedRef(), LocalizationTarget, Culture->GetName(), TOptional<FString>(OpenFilenames.Top()))
465     Вызывает UpdateTargetFromReports()
469 Возвращает FReply::Handled()
```

<a id="sym-1055749"></a>

## SLocalizationTargetEditorCultureRow::CanExportText

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 472 · function

```
bool SLocalizationTargetEditorCultureRow::CanExportText() const
```

AST · строки 472–477

```
474 Объявляет — const FCulturePtr Culture = GetCulture();
475 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
476 Возвращает Culture.IsValid() && LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex)
```

<a id="sym-1055750"></a>

## SLocalizationTargetEditorCultureRow::ExportText

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 479 · function

```
FReply SLocalizationTargetEditorCultureRow::ExportText()
```

AST · строки 479–518

```
481 Объявляет — const FCulturePtr Culture = GetCulture();
482 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
483 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
484 Если (Culture.IsValid() && LocalizationTarget && DesktopPlatform)
486   Объявляет — void* ParentWindowWindowHandle = NULL;
487   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
488   Если (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid())
490     Записывает в ParentWindowWindowHandle значение ParentWindow->GetNativeWindow()->GetOSWindowHandle()
493   Объявляет — const FString POFileName = LocalizationConfigurationScript::GetDefaultPOFileName(LocalizationTarget);
494   Объявляет — const FString POFileTypeDescription = LOCTEXT("PortableObjectFileDescription", "Portable Object").ToString();
495   Объявляет — const FString POFileExtension = FPaths::GetExtension(POFileName);
496   Объявляет — const FString POFileExtensionWildcard = FString::Printf(TEXT("*.%s"), *POFileExtension);
497   Объявляет — const FString FileTypes = FString::Printf(TEXT("%s (%s)|%s"), *POFileTypeDescription, *POFileExtensionWildcard, *POFileExtensionWildcard);
498   Объявляет — const FString DefaultFilename = POFileName;
499   Объявляет — const FString DefaultPath = FPaths::GetPath(LocalizationConfigurationScript::GetDefaultPOPath(LocalizationTarget, Culture->GetName()));
501   Объявляет — FText DialogTitle;
503   Объявляет — FFormatNamedArguments FormatArguments;
504   Вызывает FormatArguments.Add(TEXT("TargetName"), FText::FromString(LocalizationTarget->Settings.Name))
505   Вызывает FormatArguments.Add(TEXT("CultureName"), FText::FromString(Culture->GetDisplayName()))
506   Записывает в DialogTitle значение FText::Format(LOCTEXT("ExportSpecificTranslationsForTargetDialogTitleFormat", "Export {CultureName} Translations for {TargetName} to Directory"), FormatArguments)
510   Объявляет — TArray<FString> SaveFilenames;
511   Если (DesktopPlatform->SaveFileDialog(ParentWindowWindowHandle, DialogTitle.ToString(), DefaultPath, DefaultFilename, FileTypes, 0, SaveFilenames))
513     Вызывает LocalizationCommandletTasks::ExportTextForCulture(ParentWindow.ToSharedRef(), LocalizationTarget, Culture->GetName(), TOptional<FString>(SaveFilenames.Top()))
517 Возвращает FReply::Handled()
```

<a id="sym-1055751"></a>

## SLocalizationTargetEditorCultureRow::CanImportDialogueScript

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 520 · function

```
bool SLocalizationTargetEditorCultureRow::CanImportDialogueScript() const
```

AST · строки 520–525

```
522 Объявляет — const FCulturePtr Culture = GetCulture();
523 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
524 Возвращает Culture.IsValid() && LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex)
```

<a id="sym-1055752"></a>

## SLocalizationTargetEditorCultureRow::ImportDialogueScript

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 527 · function

```
FReply SLocalizationTargetEditorCultureRow::ImportDialogueScript()
```

AST · строки 527–571

```
529 Объявляет — const FCulturePtr Culture = GetCulture();
530 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
531 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
532 Если (Culture.IsValid() && LocalizationTarget && DesktopPlatform)
534   Объявляет — void* ParentWindowWindowHandle = NULL;
536   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
537   Если (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid())
539     Записывает в ParentWindowWindowHandle значение ParentWindow->GetNativeWindow()->GetOSWindowHandle()
543   Объявляет — const FString DialogueScriptFileName = LocalizationConfigurationScript::GetDefaultDialogueScriptFileName(LocalizationTarget);
544   Объявляет — const FString DialogueScriptFileTypeDescription = LOCTEXT("DialogueScriptFileDescription", "Dialogue Script CSV").ToString();
545   Объявляет — const FString DialogueScriptFileExtension = FPaths::GetExtension(DialogueScriptFileName);
546   Объявляет — const FString DialogueScriptFileExtensionWildcard = FString::Printf(TEXT("*.%s"), *DialogueScriptFileExtension);
547   Объявляет — const FString FileTypes = FString::Printf(TEXT("%s (%s)|%s"), *DialogueScriptFileTypeDescription, *DialogueScriptFileExtensionWildcard, *DialogueScriptFileExtensionWildcard);
548   Объявляет — const FString DefaultFilename = DialogueScriptFileName;
549   Объявляет — const FString DefaultPath = FPaths::GetPath(LocalizationConfigurationScript::GetDefaultDialogueScriptPath(LocalizationTarget, Culture->GetName()));
551   Объявляет — FText DialogTitle;
553   Объявляет — FFormatNamedArguments FormatArguments;
554   Вызывает FormatArguments.Add(TEXT("TargetName"), FText::FromString(LocalizationTarget->Settings.Name))
555   Вызывает FormatArguments.Add(TEXT("CultureName"), FText::FromString(Culture->GetDisplayName()))
556   Записывает в DialogTitle значение FText::Format(LOCTEXT("ImportSpecificDialogueScriptsForTargetDialogTitleFormat", "Import {CultureName} Dialogue Scripts for {TargetName} from Directory"), FormatArguments)
560   Объявляет — TArray<FString> OpenFilenames;
561   Если (DesktopPlatform->OpenFileDialog(ParentWindowWindowHandle, DialogTitle.ToString(), DefaultPath, DefaultFilename, FileTypes, 0, OpenFilenames))
563     Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
564     Вызывает LocalizationCommandletTasks::ImportDialogueScriptForCulture(ParentWindow.ToSharedRef(), LocalizationTarget, Culture->GetName(), TOptional<FString>(OpenFilenames.Top()))
566     Вызывает UpdateTargetFromReports()
570 Возвращает FReply::Handled()
```

<a id="sym-1055753"></a>

## SLocalizationTargetEditorCultureRow::CanExportDialogueScript

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 573 · function

```
bool SLocalizationTargetEditorCultureRow::CanExportDialogueScript() const
```

AST · строки 573–578

```
575 Объявляет — const FCulturePtr Culture = GetCulture();
576 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
577 Возвращает Culture.IsValid() && LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex)
```

<a id="sym-1055754"></a>

## SLocalizationTargetEditorCultureRow::ExportDialogueScript

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 580 · function

```
FReply SLocalizationTargetEditorCultureRow::ExportDialogueScript()
```

AST · строки 580–619

```
582 Объявляет — const FCulturePtr Culture = GetCulture();
583 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
584 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
585 Если (Culture.IsValid() && LocalizationTarget && DesktopPlatform)
587   Объявляет — void* ParentWindowWindowHandle = NULL;
588   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
589   Если (ParentWindow.IsValid() && ParentWindow->GetNativeWindow().IsValid())
591     Записывает в ParentWindowWindowHandle значение ParentWindow->GetNativeWindow()->GetOSWindowHandle()
594   Объявляет — const FString DialogueScriptFileName = LocalizationConfigurationScript::GetDefaultDialogueScriptFileName(LocalizationTarget);
595   Объявляет — const FString DialogueScriptFileTypeDescription = LOCTEXT("DialogueScriptFileDescription", "Dialogue Script CSV").ToString();
596   Объявляет — const FString DialogueScriptFileExtension = FPaths::GetExtension(DialogueScriptFileName);
597   Объявляет — const FString DialogueScriptFileExtensionWildcard = FString::Printf(TEXT("*.%s"), *DialogueScriptFileExtension);
598   Объявляет — const FString FileTypes = FString::Printf(TEXT("%s (%s)|%s"), *DialogueScriptFileTypeDescription, *DialogueScriptFileExtensionWildcard, *DialogueScriptFileExtensionWildcard);
599   Объявляет — const FString DefaultFilename = DialogueScriptFileName;
600   Объявляет — const FString DefaultPath = FPaths::GetPath(LocalizationConfigurationScript::GetDefaultDialogueScriptPath(LocalizationTarget, Culture->GetName()));
602   Объявляет — FText DialogTitle;
604   Объявляет — FFormatNamedArguments FormatArguments;
605   Вызывает FormatArguments.Add(TEXT("TargetName"), FText::FromString(LocalizationTarget->Settings.Name))
606   Вызывает FormatArguments.Add(TEXT("CultureName"), FText::FromString(Culture->GetDisplayName()))
607   Записывает в DialogTitle значение FText::Format(LOCTEXT("ExportSpecificDialogueScriptsForTargetDialogTitleFormat", "Export {CultureName} Dialogue Scripts for {TargetName} to Directory"), FormatArguments)
611   Объявляет — TArray<FString> SaveFilenames;
612   Если (DesktopPlatform->SaveFileDialog(ParentWindowWindowHandle, DialogTitle.ToString(), DefaultPath, DefaultFilename, FileTypes, 0, SaveFilenames))
614     Вызывает LocalizationCommandletTasks::ExportDialogueScriptForCulture(ParentWindow.ToSharedRef(), LocalizationTarget, Culture->GetName(), TOptional<FString>(SaveFilenames.Top()))
618 Возвращает FReply::Handled()
```

<a id="sym-1055755"></a>

## SLocalizationTargetEditorCultureRow::CanImportDialogue

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 621 · function

```
bool SLocalizationTargetEditorCultureRow::CanImportDialogue() const
```

AST · строки 621–626

```
623 Объявляет — const FCulturePtr Culture = GetCulture();
624 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
625 Возвращает Culture.IsValid() && LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex)
```

<a id="sym-1055756"></a>

## SLocalizationTargetEditorCultureRow::ImportDialogue

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 628 · function

```
FReply SLocalizationTargetEditorCultureRow::ImportDialogue()
```

AST · строки 628–650

```
630 Объявляет — const FCulturePtr Culture = GetCulture();
631 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
632 Если (Culture.IsValid() && LocalizationTarget)
636   Объявляет — TArray<ULocalizationTarget*> Targets;
637   Вызывает Targets.Add(LocalizationTarget)
639   Если (!LocalizationCommandletTasks::ReportLoadedAudioAssets(Targets))
641     Возвращает FReply::Handled()
645   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
646   Вызывает LocalizationCommandletTasks::ImportDialogueForCulture(ParentWindow.ToSharedRef(), LocalizationTarget, Culture->GetName())
649 Возвращает FReply::Handled()
```

<a id="sym-1055757"></a>

## SLocalizationTargetEditorCultureRow::CanCompileText

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 652 · function

```
bool SLocalizationTargetEditorCultureRow::CanCompileText() const
```

AST · строки 652–657

```
654 Объявляет — const FCulturePtr Culture = GetCulture();
655 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
656 Возвращает Culture.IsValid() && LocalizationTarget && LocalizationTarget->Settings.SupportedCulturesStatistics.Num() > 0 && LocalizationTarget->Settings.SupportedCulturesStatistics.IsValidIndex(LocalizationTarget->Settings.NativeCultureIndex)
```

<a id="sym-1055758"></a>

## SLocalizationTargetEditorCultureRow::CompileText

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 659 · function

```
FReply SLocalizationTargetEditorCultureRow::CompileText()
```

AST · строки 659–670

```
661 Объявляет — const FCulturePtr Culture = GetCulture();
662 Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
663 Если (Culture.IsValid() && LocalizationTarget)
665   Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
666   Вызывает LocalizationCommandletTasks::CompileTextForCulture(ParentWindow.ToSharedRef(), LocalizationTarget, Culture->GetName())
669 Возвращает FReply::Handled()
```

<a id="sym-1055759"></a>

## SLocalizationTargetEditorCultureRow::CanDelete

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 672 · function

```
bool SLocalizationTargetEditorCultureRow::CanDelete() const
```

AST · строки 672–675

```
674 Возвращает !IsNativeCultureForTarget()
```

<a id="sym-1055760"></a>

## SLocalizationTargetEditorCultureRow::EnqueueDeletion

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 677 · function

```
FReply SLocalizationTargetEditorCultureRow::EnqueueDeletion()
```

AST · строки 677–681

```
679 Вызывает PropertyUtilities->EnqueueDeferredAction(FSimpleDelegate::CreateSP(this, &SLocalizationTargetEditorCultureRow::Delete))
680 Возвращает FReply::Handled()
```

<a id="sym-1055761"></a>

## SLocalizationTargetEditorCultureRow::Delete

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.cpp, строка 683 · function

```
void SLocalizationTargetEditorCultureRow::Delete()
```

AST · строки 683–736

```
685 Объявляет — static bool IsExecuting = false;
686 Если (!IsExecuting)
688   Объявляет — TGuardValue<bool> ReentranceGuard(IsExecuting, true);
690   Объявляет — const FCulturePtr Culture = GetCulture();
691   Объявляет — ULocalizationTarget* const LocalizationTarget = GetTarget();
692   Если (Culture.IsValid() && LocalizationTarget)
694     Объявляет — FText TitleText;
695     Объявляет — FText MessageText;
698     Объявляет — const FText FormatPattern = LOCTEXT("DeleteCultureConfirmationDialogMessage", "This action can not be undone and data will be permanently lost. Are you sure you would like to delete {CultureName}?");
699     Объявляет — FFormatNamedArguments Arguments;
700     Вызывает Arguments.Add(TEXT("CultureName"), FText::FromString(Culture->GetDisplayName()))
701     Записывает в MessageText значение FText::Format(FormatPattern, Arguments)
702     Записывает в TitleText значение LOCTEXT("DeleteCultureConfirmationDialogTitle", "Confirm Culture Deletion")
704     Выбор ветви — switch(FMessageDialog::Open(EAppMsgType::OkCancel, MessageText, TitleText))
706       Ветка EAppReturnType::Ok
708         Объявляет — const FString CultureName = Culture->GetName();
709         Вызывает LocalizationTarget->DeleteFiles(&CultureName)
712         Объявляет — const TSharedPtr<IPropertyHandle> SupportedCulturesStatisticsPropertyHandle = TargetSettingsPropertyHandle.IsValid() && TargetSettingsPropertyHandle->IsValidHandle() ? TargetSettingsPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLocalizationTargetSettings, SupportedCulturesStatistics)) : nullptr;
713         Если (SupportedCulturesStatisticsPropertyHandle.IsValid() && SupportedCulturesStatisticsPropertyHandle->IsValidHandle())
715           Объявляет — const TSharedPtr<IPropertyHandleArray> ArrayPropertyHandle = SupportedCulturesStatisticsPropertyHandle->AsArray();
716           Если (ArrayPropertyHandle.IsValid())
720             Объявляет — FLocalizationTargetSettings* const TargetSettings = GetTargetSettings();
721             Если (CultureIndex < TargetSettings->NativeCultureIndex)
723               Вызывает TargetSettingsPropertyHandle->NotifyPreChange()
724               Операция — TargetSettings->NativeCultureIndex--
725               Вызывает TargetSettingsPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
728             Вызывает ArrayPropertyHandle->DeleteItem(CultureIndex)
732         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1055762"></a>

## SLocalizationTargetEditorCultureRow::Construct

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 20 · prototype

```
void SLocalizationTargetEditorCultureRow::Construct(const FTableRowArgs & InArgs,const TSharedRef<STableViewBase> & OwnerTableView,const TSharedRef<IPropertyUtilities> & InPropertyUtilities,const TSharedRef<IPropertyHandle> & InTargetSettingsPropertyHandle,const int32 InCultureIndex)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055729)

<a id="sym-1055763"></a>

## SLocalizationTargetEditorCultureRow::GenerateWidgetForColumn

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 21 · prototype

```
TSharedRef<SWidget> SLocalizationTargetEditorCultureRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055730)

<a id="sym-1055764"></a>

## SLocalizationTargetEditorCultureRow::GetTarget

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 24 · prototype

```
ULocalizationTarget * SLocalizationTargetEditorCultureRow::GetTarget() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055732)

<a id="sym-1055765"></a>

## SLocalizationTargetEditorCultureRow::GetTargetSettings

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 25 · prototype

```
FLocalizationTargetSettings * SLocalizationTargetEditorCultureRow::GetTargetSettings() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055733)

<a id="sym-1055766"></a>

## SLocalizationTargetEditorCultureRow::GetCultureStatistics

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 26 · prototype

```
FCultureStatistics * SLocalizationTargetEditorCultureRow::GetCultureStatistics() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055734)

<a id="sym-1055767"></a>

## SLocalizationTargetEditorCultureRow::GetCulture

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 27 · prototype

```
FCulturePtr SLocalizationTargetEditorCultureRow::GetCulture() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055735)

<a id="sym-1055768"></a>

## SLocalizationTargetEditorCultureRow::IsNativeCultureForTarget

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 28 · prototype

```
bool SLocalizationTargetEditorCultureRow::IsNativeCultureForTarget() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055736)

<a id="sym-1055769"></a>

## SLocalizationTargetEditorCultureRow::OnNativeCultureCheckStateChanged

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 30 · prototype

```
void SLocalizationTargetEditorCultureRow::OnNativeCultureCheckStateChanged(const ECheckBoxState CheckState)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055737)

<a id="sym-1055770"></a>

## SLocalizationTargetEditorCultureRow::GetWordCount

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 31 · prototype

```
uint32 SLocalizationTargetEditorCultureRow::GetWordCount() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055738)

<a id="sym-1055771"></a>

## SLocalizationTargetEditorCultureRow::GetNativeWordCount

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 32 · prototype

```
uint32 SLocalizationTargetEditorCultureRow::GetNativeWordCount() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055739)

<a id="sym-1055772"></a>

## SLocalizationTargetEditorCultureRow::GetCultureDisplayName

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 34 · prototype

```
FText SLocalizationTargetEditorCultureRow::GetCultureDisplayName() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055740)

<a id="sym-1055773"></a>

## SLocalizationTargetEditorCultureRow::GetCultureName

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 35 · prototype

```
FText SLocalizationTargetEditorCultureRow::GetCultureName() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055741)

<a id="sym-1055774"></a>

## SLocalizationTargetEditorCultureRow::GetWordCountText

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 37 · prototype

```
FText SLocalizationTargetEditorCultureRow::GetWordCountText() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055742)

<a id="sym-1055775"></a>

## SLocalizationTargetEditorCultureRow::GetProgressPercentage

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 38 · prototype

```
TOptional<float> SLocalizationTargetEditorCultureRow::GetProgressPercentage() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055743)

<a id="sym-1055776"></a>

## SLocalizationTargetEditorCultureRow::UpdateTargetFromReports

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 40 · prototype

```
void SLocalizationTargetEditorCultureRow::UpdateTargetFromReports()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055744)

<a id="sym-1055777"></a>

## SLocalizationTargetEditorCultureRow::CanEditText

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 42 · prototype

```
bool SLocalizationTargetEditorCultureRow::CanEditText() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055745)

<a id="sym-1055778"></a>

## SLocalizationTargetEditorCultureRow::EditText

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 43 · prototype

```
FReply SLocalizationTargetEditorCultureRow::EditText()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055746)

<a id="sym-1055779"></a>

## SLocalizationTargetEditorCultureRow::CanImportText

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 45 · prototype

```
bool SLocalizationTargetEditorCultureRow::CanImportText() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055747)

<a id="sym-1055780"></a>

## SLocalizationTargetEditorCultureRow::ImportText

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 46 · prototype

```
FReply SLocalizationTargetEditorCultureRow::ImportText()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055748)

<a id="sym-1055781"></a>

## SLocalizationTargetEditorCultureRow::CanExportText

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 48 · prototype

```
bool SLocalizationTargetEditorCultureRow::CanExportText() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055749)

<a id="sym-1055782"></a>

## SLocalizationTargetEditorCultureRow::ExportText

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 49 · prototype

```
FReply SLocalizationTargetEditorCultureRow::ExportText()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055750)

<a id="sym-1055783"></a>

## SLocalizationTargetEditorCultureRow::CanImportDialogueScript

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 51 · prototype

```
bool SLocalizationTargetEditorCultureRow::CanImportDialogueScript() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055751)

<a id="sym-1055784"></a>

## SLocalizationTargetEditorCultureRow::ImportDialogueScript

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 52 · prototype

```
FReply SLocalizationTargetEditorCultureRow::ImportDialogueScript()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055752)

<a id="sym-1055785"></a>

## SLocalizationTargetEditorCultureRow::CanExportDialogueScript

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 54 · prototype

```
bool SLocalizationTargetEditorCultureRow::CanExportDialogueScript() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055753)

<a id="sym-1055786"></a>

## SLocalizationTargetEditorCultureRow::ExportDialogueScript

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 55 · prototype

```
FReply SLocalizationTargetEditorCultureRow::ExportDialogueScript()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055754)

<a id="sym-1055787"></a>

## SLocalizationTargetEditorCultureRow::CanImportDialogue

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 57 · prototype

```
bool SLocalizationTargetEditorCultureRow::CanImportDialogue() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055755)

<a id="sym-1055788"></a>

## SLocalizationTargetEditorCultureRow::ImportDialogue

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 58 · prototype

```
FReply SLocalizationTargetEditorCultureRow::ImportDialogue()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055756)

<a id="sym-1055789"></a>

## SLocalizationTargetEditorCultureRow::CanCompileText

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 60 · prototype

```
bool SLocalizationTargetEditorCultureRow::CanCompileText() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055757)

<a id="sym-1055790"></a>

## SLocalizationTargetEditorCultureRow::CompileText

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 61 · prototype

```
FReply SLocalizationTargetEditorCultureRow::CompileText()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055758)

<a id="sym-1055791"></a>

## SLocalizationTargetEditorCultureRow::CanDelete

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 63 · prototype

```
bool SLocalizationTargetEditorCultureRow::CanDelete() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055759)

<a id="sym-1055792"></a>

## SLocalizationTargetEditorCultureRow::EnqueueDeletion

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 64 · prototype

```
FReply SLocalizationTargetEditorCultureRow::EnqueueDeletion()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055760)

<a id="sym-1055793"></a>

## SLocalizationTargetEditorCultureRow::Delete

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetEditorCultureRow.h, строка 65 · prototype

```
void SLocalizationTargetEditorCultureRow::Delete()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055761)

<a id="sym-1055794"></a>

## SLocalizationTargetStatusButton::Construct

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetStatusButton.cpp, строка 23 · function

```
void SLocalizationTargetStatusButton::Construct(const FArguments & InArgs,ULocalizationTarget & InTarget)
```

AST · строки 23–42

```
25 Записывает в Target значение &InTarget
27 Вызывает SButton::Construct( SButton::FArguments() .ButtonStyle( FAppStyle::Get(), TEXT("HoverHintOnly") ) .OnClicked(this, &SLocalizationTargetStatusButton::OnClicked) )
33 Операция — ChildSlot .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &SLocalizationTargetStatusButton::GetImageBrush) .ColorAndOpacity(this, &SLocalizationTargetStatusButton::GetColorAndOpacity) .ToolTipText(this, &SLocalizationTargetStatusButton::GetToolTipText) ]
```

<a id="sym-1055795"></a>

## SLocalizationTargetStatusButton::GetImageBrush

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetStatusButton.cpp, строка 44 · function

```
const FSlateBrush * SLocalizationTargetStatusButton::GetImageBrush() const
```

AST · строки 44–56

```
46 Выбор ветви — switch (Target->Settings.ConflictStatus)
48   Ветка default
49   Ветка ELocalizationTargetConflictStatus::Unknown
50     Возвращает FAppStyle::GetBrush("Icons.Warning")
51   Ветка ELocalizationTargetConflictStatus::Clear
52     Возвращает FAppStyle::GetBrush("Symbols.Check")
53   Ветка ELocalizationTargetConflictStatus::ConflictsPresent
54     Возвращает FAppStyle::GetBrush("Symbols.X")
```

<a id="sym-1055796"></a>

## SLocalizationTargetStatusButton::GetColorAndOpacity

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetStatusButton.cpp, строка 58 · function

```
FSlateColor SLocalizationTargetStatusButton::GetColorAndOpacity() const
```

AST · строки 58–70

```
60 Выбор ветви — switch (Target->Settings.ConflictStatus)
62   Ветка default
63   Ветка ELocalizationTargetConflictStatus::Unknown
64     Возвращает FLinearColor::White
65   Ветка ELocalizationTargetConflictStatus::Clear
66     Возвращает FLinearColor::Green
67   Ветка ELocalizationTargetConflictStatus::ConflictsPresent
68     Возвращает FLinearColor::Red
```

<a id="sym-1055797"></a>

## SLocalizationTargetStatusButton::GetToolTipText

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetStatusButton.cpp, строка 72 · function

```
FText SLocalizationTargetStatusButton::GetToolTipText() const
```

AST · строки 72–84

```
74 Выбор ветви — switch (Target->Settings.ConflictStatus)
76   Ветка default
77   Ветка ELocalizationTargetConflictStatus::Unknown
78     Возвращает LOCTEXT("StatusToolTip_Unknown", "Conflict report file not detected. Perform a gather to generate a conflict report file.")
79   Ветка ELocalizationTargetConflictStatus::Clear
80     Возвращает LOCTEXT("StatusToolTip_Clear", "No conflicts detected.")
81   Ветка ELocalizationTargetConflictStatus::ConflictsPresent
82     Возвращает LOCTEXT("StatusToolTip_ConflictsPresent", "Conflicts detected. Click to open the conflict report.")
```

<a id="sym-1055798"></a>

## SLocalizationTargetStatusButton::OnClicked

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetStatusButton.cpp, строка 86 · function

```
FReply SLocalizationTargetStatusButton::OnClicked()
```

AST · строки 86–102

```
88 Выбор ветви — switch (Target->Settings.ConflictStatus)
90   Ветка ELocalizationTargetConflictStatus::Unknown
92     Выходит из ближайшего цикла или switch — break;
93   Ветка ELocalizationTargetConflictStatus::Clear
95     Выходит из ближайшего цикла или switch — break;
96   Ветка ELocalizationTargetConflictStatus::ConflictsPresent
97     Вызывает FPlatformProcess::LaunchFileInDefaultExternalApplication(*FPaths::ConvertRelativePathToFull(LocalizationConfigurationScript::GetConflictReportPath(Target)), nullptr, ELaunchVerb::Open)
98     Выходит из ближайшего цикла или switch — break;
101 Возвращает FReply::Handled()
```

<a id="sym-1055799"></a>

## SLocalizationTargetStatusButton::SLATE_BEGIN_ARGS

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetStatusButton.h, строка 16 · function

```
SLocalizationTargetStatusButton::SLATE_BEGIN_ARGS(SLocalizationTargetStatusButton)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1055800"></a>

## SLocalizationTargetStatusButton::SLATE_END_ARGS

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetStatusButton.h, строка 17 · prototype

```
SLocalizationTargetStatusButton::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1055801"></a>

## SLocalizationTargetStatusButton::GetImageBrush

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetStatusButton.h, строка 22 · prototype

```
const FSlateBrush * SLocalizationTargetStatusButton::GetImageBrush() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055795)

<a id="sym-1055802"></a>

## SLocalizationTargetStatusButton::GetColorAndOpacity

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetStatusButton.h, строка 23 · prototype

```
FSlateColor SLocalizationTargetStatusButton::GetColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055796)

<a id="sym-1055803"></a>

## SLocalizationTargetStatusButton::GetToolTipText

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetStatusButton.h, строка 24 · prototype

```
FText SLocalizationTargetStatusButton::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055797)

<a id="sym-1055804"></a>

## SLocalizationTargetStatusButton::OnClicked

Source/Editor/LocalizationDashboard/Private/SLocalizationTargetStatusButton.h, строка 25 · prototype

```
FReply SLocalizationTargetStatusButton::OnClicked()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055798)

<a id="sym-1055805"></a>

## FTargetsTableEntry::FTargetsTableEntry

Source/Editor/LocalizationDashboard/Private/TargetsTableEntry.h, строка 13 · function

```
FTargetsTableEntry::FTargetsTableEntry()
```

AST · строки 13–15

```
14 Инициализирует — : CultureIndex(INDEX_NONE)
15 Пустое тело функции.
```

<a id="sym-1055806"></a>

## FTargetsTableEntry::FTargetsTableEntry

Source/Editor/LocalizationDashboard/Private/TargetsTableEntry.h, строка 17 · function

```
FTargetsTableEntry::FTargetsTableEntry(const TSharedPtr<IPropertyHandle> & InTargetObjectPropertyHandle,const int32 InCultureIndex=INDEX_NONE)
```

AST · строки 17–20

```
18 Инициализирует — : TargetObjectPropertyHandle(InTargetObjectPropertyHandle) , CultureIndex(InCultureIndex)
20 Пустое тело функции.
```

<a id="sym-1055807"></a>

## FTargetsTableEntry::GetTarget

Source/Editor/LocalizationDashboard/Private/TargetsTableEntry.h, строка 22 · function

```
ULocalizationTarget * FTargetsTableEntry::GetTarget()
```

AST · строки 22–31

```
24 Если (TargetObjectPropertyHandle.IsValid() && TargetObjectPropertyHandle->IsValidHandle())
26   Объявляет — UObject* Value = nullptr;
27   Вызывает TargetObjectPropertyHandle->GetValue(Value)
28   Возвращает Cast<ULocalizationTarget>(Value)
30 Возвращает nullptr
```

<a id="sym-1055808"></a>

## ILocalizationDashboardModule::~ILocalizationDashboardModule

Source/Editor/LocalizationDashboard/Public/ILocalizationDashboardModule.h, строка 19 · prototype

```
ILocalizationDashboardModule::~ILocalizationDashboardModule()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1055809"></a>

## ILocalizationDashboardModule::Show

Source/Editor/LocalizationDashboard/Public/ILocalizationDashboardModule.h, строка 24 · prototype

```
void ILocalizationDashboardModule::Show()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1055810"></a>

## ILocalizationDashboardModule::GetLocalizationServiceProviders

Source/Editor/LocalizationDashboard/Public/ILocalizationDashboardModule.h, строка 26 · prototype

```
const TArray<ILocalizationServiceProvider * > & ILocalizationDashboardModule::GetLocalizationServiceProviders() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1055811"></a>

## ILocalizationDashboardModule::GetCurrentLocalizationServiceProvider

Source/Editor/LocalizationDashboard/Public/ILocalizationDashboardModule.h, строка 27 · prototype

```
ILocalizationServiceProvider * ILocalizationDashboardModule::GetCurrentLocalizationServiceProvider() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1055812"></a>

## ILocalizationDashboardModule::Get

Source/Editor/LocalizationDashboard/Public/ILocalizationDashboardModule.h, строка 29 · function

```
ILocalizationDashboardModule & ILocalizationDashboardModule::Get()
```

Границы Ctags · строки 29–32

```
31 Возвращает FModuleManager::LoadModuleChecked<ILocalizationDashboardModule>("LocalizationDashboard")
```

<a id="sym-1055813"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 63 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(MainFrameActions,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1055814"></a>

## FMainFrameCommands::ActionList

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 66 · prototype

```
TSharedRef<FUICommandList> FMainFrameCommands::ActionList(new FUICommandList ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1055815"></a>

## FMainFrameCommands::FMainFrameCommands

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 76 · function

```
FMainFrameCommands::FMainFrameCommands()
```

AST · строки 76–88

```
77 Инициализирует — : TCommands<FMainFrameCommands>( TEXT("MainFrame"), // Context name for fast lookup LOCTEXT( "MainFrame", "Main Frame" ), // Localized context name for displaying NAME_None, // No parent context FAppStyle::GetAppStyleSetName() ), // Icon Style Set ToggleFullscreenConsoleCommand( TEXT( "MainFrame.ToggleFullscreen" ), TEXT( "Toggles the editor between \"full screen\" mode and \"normal\" mode.  In full screen mode, the task bar and window title area are hidden." ), FConsoleCommandDelegate::CreateStatic( &FMainFrameActionCallbacks::ToggleFullscreen_Execute ) )
87 Вызывает AddBundle(SwitchProjectBundle, LOCTEXT("SwitchProjectBundle", "Switch Project"))
```

<a id="sym-1055816"></a>

## FMainFrameCommands::RegisterCommands

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 91 · function

```
void FMainFrameCommands::RegisterCommands()
```

AST · строки 91–273

```
94 Если ( !IsRunningCommandlet() && FApp::HasProjectName() && !IsRunningDedicatedServer())
97   Вызывает FSlateApplication::Get().SetUnhandledKeyDownEventHandler( FOnKeyEvent::CreateStatic( &FMainFrameActionCallbacks::OnUnhandledKeyDownEvent ) )
101 Объявляет — FCanExecuteAction DefaultExecuteAction = FCanExecuteAction::CreateStatic( &FMainFrameActionCallbacks::DefaultCanExecuteAction );
103 Вызывает UI_COMMAND( SaveAll, "Save All", "Saves all unsaved levels and assets to disk", EUserInterfaceActionType::Button, FInputChord( EModifierKey::Control | EModifierKey::Shift, EKeys::S ) )
104 Вызывает ActionList->MapAction( SaveAll, FExecuteAction::CreateStatic( &FMainFrameActionCallbacks::SaveAll ), FCanExecuteAction::CreateStatic( &FMainFrameActionCallbacks::CanSaveWorld ) )
106 Вызывает UI_COMMAND( ChooseFilesToSave, "Choose Files to Save...", "Opens a dialog with save options for content and levels", EUserInterfaceActionType::Button, FInputChord( EModifierKey::Control | EModifierKey::Alt | EModifierKey::Shift, EKeys::S ) )
107 Вызывает ActionList->MapAction( ChooseFilesToSave, FExecuteAction::CreateStatic( &FMainFrameActionCallbacks::ChoosePackagesToSave ), FCanExecuteAction::CreateStatic( &FMainFrameActionCallbacks::CanSaveWorld ) )
109 Вызывает UI_COMMAND( ViewChangelists, "View Changes", "Opens a dialog displaying current changes.", EUserInterfaceActionType::Button, FInputChord() )
110 Вызывает ActionList->MapAction(ViewChangelists, FExecuteAction::CreateStatic( &FMainFrameActionCallbacks::ViewChangelists ), FCanExecuteAction::CreateStatic( &FMainFrameActionCallbacks::CanViewChangelists ) )
112 Вызывает UI_COMMAND( ViewSnapshotHistory, "Open Branch History", "See all the changes that have been made to this branch over time.", EUserInterfaceActionType::Button, FInputChord())
113 Вызывает ActionList->MapAction( ViewSnapshotHistory, FExecuteAction::CreateStatic( &FMainFrameActionCallbacks::ViewSnapshotHistory ), FCanExecuteAction::CreateStatic( &FMainFrameActionCallbacks::CanViewSnapshotHistory ) )
115 Вызывает UI_COMMAND( ViewBranchExplorer, "Open Branch Explorer (Beta)", "See all the branches which this project uses.", EUserInterfaceActionType::Button, FInputChord() )
116 Вызывает ActionList->MapAction( ViewBranchExplorer, FExecuteAction::CreateStatic( &FMainFrameActionCallbacks::ViewBranchExplorer ), FCanExecuteAction::CreateStatic( &FMainFrameActionCallbacks::CanViewBranchExplorer ), FGetActionCheckState(), FIsActionButtonVisible::CreateStatic( &FMainFrameActionCallbacks::IsVisibleBranchExplorer ) )
118 Вызывает UI_COMMAND( SubmitContent, "Submit Content", "Opens a dialog with check in options for content and levels.", EUserInterfaceActionType::Button, FInputChord() )
119 Вызывает ActionList->MapAction( SubmitContent, FExecuteAction::CreateLambda([]() { FSourceControlWindows::ChoosePackagesToCheckIn(); }), FCanExecuteAction::CreateStatic( &FMainFrameActionCallbacks::CanSubmitContent ) )
121 Вызывает UI_COMMAND( SyncContent, "Sync Content", "Saves all unsaved levels and assets to disk and then downloads the latest versions from revision control.", EUserInterfaceActionType::Button, FInputChord() )
122 Вызывает ActionList->MapAction( SyncContent, FExecuteAction::CreateLambda([]() { FSourceControlWindows::SyncLatest(); }), FCanExecuteAction::CreateStatic(&FMainFrameActionCallbacks::CanSyncContent) )
124 Вызывает UI_COMMAND( CheckOutModifiedFiles, "Check Out Modified Files", "Opens a dialog to check out any assets which have been modified.", EUserInterfaceActionType::Button, FInputChord())
125 Вызывает ActionList->MapAction( CheckOutModifiedFiles, FExecuteAction::CreateStatic( &FMainFrameActionCallbacks::CheckOutModifiedFiles ), FCanExecuteAction::CreateStatic( &FMainFrameActionCallbacks::CanCheckOutModifiedFiles ) )
127 Вызывает UI_COMMAND( ConnectToSourceControl, "Connect to Revision Control...", "Connect to a revision control system for tracking changes to your content and levels.", EUserInterfaceActionType::Button, FInputChord() )
128 Вызывает ActionList->MapAction( ConnectToSourceControl, FExecuteAction::CreateStatic( &FMainFrameActionCallbacks::ConnectToSourceControl ), DefaultExecuteAction )
130 Вызывает UI_COMMAND( ChangeSourceControlSettings, "Change Revision Control Settings...", "Opens a dialog to change revision control settings.", EUserInterfaceActionType::Button, FInputChord() )
131 Вызывает ActionList->MapAction( ChangeSourceControlSettings, FExecuteAction::CreateStatic(&FMainFrameActionCallbacks::ConnectToSourceControl), DefaultExecuteAction)
133 Вызывает UI_COMMAND( NewProject, "New Project...", "Opens a dialog to create a new game project", EUserInterfaceActionType::Button, FInputChord() )
134 Вызывает ActionList->MapAction( NewProject, FExecuteAction::CreateStatic( &FMainFrameActionCallbacks::NewProject, false, true), DefaultExecuteAction )
136 Вызывает UI_COMMAND( OpenProject, "Open Project...", "Opens a dialog to choose a game project to open", EUserInterfaceActionType::Button, FInputChord() )
137 Вызывает ActionList->MapAction( OpenProject, FExecuteAction::CreateStatic( &FMainFrameActionCallbacks::NewProject, true, false), DefaultExecuteAction )
139 Вызывает UI_COMMAND(AddCodeToProject, "New C++ Class...", "Adds C++ code to the project. The code can only be compiled if you have an appropriate C++ compiler installed.", EUserInterfaceActionType::Button, FInputChord())
140 Вызывает ActionList->MapAction(AddCodeToProject, FExecuteAction::CreateStatic(&FMainFrameActionCallbacks::AddCodeToProject), FCanExecuteAction::CreateStatic(&FMainFrameActionCallbacks::CanAddCodeToProject), FGetActionCheckState(), FIsActionButtonVisible::CreateStatic(&FMainFrameActionCallbacks::IsAddCodeToProjectVisible))
142 Вызывает UI_COMMAND(RefreshCodeProject, "Refresh code project", "Refreshes your C++ code project.", EUserInterfaceActionType::Button, FInputChord())
143 Вызывает ActionList->MapAction(RefreshCodeProject, FExecuteAction::CreateStatic(&FMainFrameActionCallbacks::RefreshCodeProject), FCanExecuteAction::CreateStatic(&FMainFrameActionCallbacks::CanRefreshCodeProject), FGetActionCheckState(), FIsActionButtonVisible::CreateStatic(&FMainFrameActionCallbacks::IsRefreshCodeProjectVisible))
145 Вызывает UI_COMMAND(OpenIDE, "Open IDE", "Opens your C++ code in an integrated development environment.", EUserInterfaceActionType::Button, FInputChord())
146 Вызывает ActionList->MapAction(OpenIDE, FExecuteAction::CreateStatic(&FMainFrameActionCallbacks::OpenIDE), FCanExecuteAction::CreateStatic(&FMainFrameActionCallbacks::CanOpenIDE), FGetActionCheckState(), FIsActionButtonVisible::CreateStatic(&FMainFrameActionCallbacks::IsOpenIDEVisible))
148 Вызывает UI_COMMAND( ZipUpProject, "Zip Project", "Zips the project into a zip file.", EUserInterfaceActionType::Button, FInputChord() )
149 Вызывает ActionList->MapAction(ZipUpProject, FExecuteAction::CreateStatic( &FMainFrameActionCallbacks::ZipUpProject ), DefaultExecuteAction)
151 Вызывает UI_COMMAND(OpenCurrentProjectDirectory, "Open Current Project Directory", "Opens the current project's directory in explorer.", EUserInterfaceActionType::Button, FInputChord())
152 Вызывает ActionList->MapAction(OpenCurrentProjectDirectory, FExecuteAction::CreateStatic(&FMainFrameActionCallbacks::OpenCurrentProjectDirectory), DefaultExecuteAction)
157 Объявляет — const int32 MaxProjects = 20;
158 Цикл — for( int32 CurProjectIndex = 0; CurProjectIndex < MaxProjects; ++CurProjectIndex )
162   Объявляет — FFormatNamedArguments Arguments;
163   Вызывает Arguments.Add(TEXT("CurrentProjectIndex"), CurProjectIndex)
164   Объявляет — const FText Message = FText::Format( LOCTEXT( "SwitchProject", "Switch Project {CurrentProjectIndex}" ), Arguments );
165   Объявляет — TSharedRef< FUICommandInfo > SwitchProject = FUICommandInfoDecl( this->AsShared(), FName( *FString::Printf( TEXT( "SwitchProject%i" ), CurProjectIndex ) ), Message, LOCTEXT( "SwitchProjectToolTip", "Restarts the editor and switches to selected project" ), SwitchProjectBundle) .UserInterfaceType( EUserInterfaceActionType::Button ) .DefaultChord( FInputChord() );
174   Вызывает SwitchProjectCommands.Add( SwitchProject )
176   Вызывает ActionList->MapAction( SwitchProjectCommands[ CurProjectIndex ], FExecuteAction::CreateStatic( &FMainFrameActionCallbacks::SwitchProjectByIndex, CurProjectIndex ), FCanExecuteAction::CreateStatic( &FMainFrameActionCallbacks::CanSwitchToProject, CurProjectIndex ), FIsActionChecked::CreateStatic( &FMainFrameActionCallbacks::IsSwitchProjectChecked, CurProjectIndex ) )
181 Вызывает UI_COMMAND( Exit, "Exit", "Exits the application", EUserInterfaceActionType::Button, FInputChord() )
182 Вызывает ActionList->MapAction( Exit, FExecuteAction::CreateStatic( &FMainFrameActionCallbacks::Exit ), DefaultExecuteAction )
184 Вызывает ActionList->MapAction( FGenericCommands::Get().Undo, FExecuteAction::CreateStatic( &FMainFrameActionCallbacks::ExecuteExecCommand, FString( TEXT("TRANSACTION UNDO") ) ), FCanExecuteAction::CreateStatic( &FMainFrameActionCallbacks::Undo_CanExecute ) )
186 Вызывает ActionList->MapAction( FGenericCommands::Get().Redo, FExecuteAction::CreateStatic( &FMainFrameActionCallbacks::ExecuteExecCommand, FString( TEXT("TRANSACTION REDO") ) ), FCanExecuteAction::CreateStatic( &FMainFrameActionCallbacks::Redo_CanExecute ) )
188 Вызывает UI_COMMAND( OpenDeviceManagerApp, "Device Manager", "Opens up the device manager app", EUserInterfaceActionType::Check, FInputChord() )
189 Вызывает ActionList->MapAction( OpenDeviceManagerApp, FExecuteAction::CreateStatic( &FMainFrameActionCallbacks::OpenSlateApp, FName( TEXT( "DeviceManager" ) ) ), FCanExecuteAction(), FIsActionChecked::CreateStatic( &FMainFrameActionCallbacks::OpenSlateApp_IsChecked, FName( TEXT( "DeviceManager" ) ) ) )
194 Вызывает UI_COMMAND( OpenSessionManagerApp, "Session Manager", "Opens up the session manager app", EUserInterfaceActionType::Check, FInputChord() )
195 Вызывает ActionList->MapAction( OpenSessionManagerApp, FExecuteAction::CreateStatic( &FMainFrameActionCallbacks::OpenSlateApp, FName( "SessionFrontend" ) ), FCanExecuteAction(), FIsActionChecked::CreateStatic( &FMainFrameActionCallbacks::OpenSlateApp_IsChecked, FName("SessionFrontend" ) ) )
200 Вызывает UI_COMMAND(DocumentationHome, "Documentation Home", "Authoritative, in-depth technical resources for using Unreal Engine", EUserInterfaceActionType::Button, FInputChord())
201 Вызывает ActionList->MapAction(DocumentationHome, FExecuteAction::CreateStatic(&FMainFrameActionCallbacks::DocumentationHome))
203 Вызывает UI_COMMAND(BrowseAPIReference, "C++ API Reference", "Classes, functions, and other elements that make up the C++ API", EUserInterfaceActionType::Button, FInputChord())
204 Вызывает ActionList->MapAction(BrowseAPIReference, FExecuteAction::CreateStatic(&FMainFrameActionCallbacks::BrowseAPIReference))
206 Вызывает UI_COMMAND(BrowseCVars, "Console Variables", "Reference companion for console variables and commands", EUserInterfaceActionType::Button, FInputChord())
207 Вызывает ActionList->MapAction(BrowseCVars, FExecuteAction::CreateStatic(&FMainFrameActionCallbacks::BrowseCVars))
209 Вызывает UI_COMMAND(VisitCommunityHome, "Dev Community", "Join the worldwide community of Unreal developers and explore all the resources it has to offer", EUserInterfaceActionType::Button, FInputChord())
210 Вызывает ActionList->MapAction(VisitCommunityHome, FExecuteAction::CreateStatic(&FMainFrameActionCallbacks::VisitCommunityHome))
212 Вызывает UI_COMMAND(VisitOnlineLearning, "Learning Library", "Learn Unreal Engine for free with easy-to-follow video courses and guided learning paths", EUserInterfaceActionType::Button, FInputChord())
213 Вызывает ActionList->MapAction(VisitOnlineLearning, FExecuteAction::CreateStatic(&FMainFrameActionCallbacks::VisitOnlineLearning))
215 Вызывает UI_COMMAND(VisitForums, "Forums", "View announcements and engage in discussions with other developers", EUserInterfaceActionType::Button, FInputChord())
216 Вызывает ActionList->MapAction(VisitForums, FExecuteAction::CreateStatic(&FMainFrameActionCallbacks::VisitForums))
218 Вызывает UI_COMMAND(VisitSearchForAnswersPage, "Q&A", "Search for answers, ask questions, and share your knowledge with other developers", EUserInterfaceActionType::Button, FInputChord())
219 Вызывает ActionList->MapAction(VisitSearchForAnswersPage, FExecuteAction::CreateStatic(&FMainFrameActionCallbacks::VisitSearchForAnswersPage))
221 Вызывает UI_COMMAND(VisitCommunitySnippets, "Snippets", "Access and share ready-to-use code blocks and scripts", EUserInterfaceActionType::Button, FInputChord())
222 Вызывает ActionList->MapAction(VisitCommunitySnippets, FExecuteAction::CreateStatic(&FMainFrameActionCallbacks::VisitCommunitySnippets))
224 Вызывает UI_COMMAND(VisitSupportWebSite, "Support", "Options for personalized technical support", EUserInterfaceActionType::Button, FInputChord())
225 Вызывает ActionList->MapAction(VisitSupportWebSite, FExecuteAction::CreateStatic(&FMainFrameActionCallbacks::VisitSupportWebSite))
227 Вызывает UI_COMMAND(ReportABug, "Report a Bug", "Found a bug? Let us know about it", EUserInterfaceActionType::Button, FInputChord())
228 Вызывает ActionList->MapAction(ReportABug, FExecuteAction::CreateStatic(&FMainFrameActionCallbacks::ReportABug))
230 Вызывает UI_COMMAND(OpenIssueTracker, "Issue Tracker", "Check the current status of public bugs and other issues", EUserInterfaceActionType::Button, FInputChord())
231 Вызывает ActionList->MapAction(OpenIssueTracker, FExecuteAction::CreateStatic(&FMainFrameActionCallbacks::OpenIssueTracker))
233 Вызывает UI_COMMAND( AboutUnrealEd, "About Unreal Editor", "Version and copyright information", EUserInterfaceActionType::Button, FInputChord() )
234 Вызывает ActionList->MapAction( AboutUnrealEd, FExecuteAction::CreateStatic( &FMainFrameActionCallbacks::AboutUnrealEd_Execute ) )
236 Вызывает UI_COMMAND( CreditsUnrealEd, "Credits", "Contributors to this version of Unreal Engine", EUserInterfaceActionType::Button, FInputChord() )
237 Вызывает ActionList->MapAction( CreditsUnrealEd, FExecuteAction::CreateStatic(&FMainFrameActionCallbacks::CreditsUnrealEd_Execute) )
239 Вызывает UI_COMMAND(VisitEpicGamesDotCom, "Visit UnrealEngine.com", "Learn more about Unreal technology", EUserInterfaceActionType::Button, FInputChord())
240 Вызывает ActionList->MapAction(VisitEpicGamesDotCom, FExecuteAction::CreateStatic(&FMainFrameActionCallbacks::VisitEpicGamesDotCom))
243 Вызывает UI_COMMAND(ImportLayout, "Import Layout...", "Import a custom layout (or set of layouts) from a different directory and load it into your current instance of the Unreal Editor UI", EUserInterfaceActionType::Button, FInputChord())
244 Вызывает ActionList->MapAction(ImportLayout, FExecuteAction::CreateStatic(&FLayoutsMenuLoad::ImportLayout))
246 Вызывает UI_COMMAND(SaveLayoutAs, "Save Layout As...", "Save the current layout customization on disk so it can be loaded later", EUserInterfaceActionType::Button, FInputChord())
247 Вызывает ActionList->MapAction(SaveLayoutAs, FExecuteAction::CreateStatic(&FLayoutsMenuSave::SaveLayoutAs))
249 Вызывает UI_COMMAND(ExportLayout, "Export Layout...", "Export the custom layout customization to a different directory", EUserInterfaceActionType::Button, FInputChord())
250 Вызывает ActionList->MapAction(ExportLayout, FExecuteAction::CreateStatic(&FLayoutsMenuSave::ExportLayout))
252 Вызывает UI_COMMAND(RemoveUserLayouts, "Remove All User Layouts...", "Remove all the layout customizations created by the user", EUserInterfaceActionType::Button, FInputChord())
253 Вызывает ActionList->MapAction( RemoveUserLayouts, FExecuteAction::CreateStatic(&FLayoutsMenuRemove::RemoveUserLayouts), FCanExecuteAction::CreateStatic(&FLayoutsMenu::IsThereUserLayouts) )
260 Ветка препроцессора — #if !PLATFORM_MAC && !PLATFORM_LINUX // Fullscreen mode in the editor is currently unsupported on Mac and Linux
261   Вызывает UI_COMMAND( ToggleFullscreen, "Enable Fullscreen", "Enables fullscreen mode for the application, expanding across the entire monitor", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Shift, EKeys::F11) )
262   Вызывает ActionList->MapAction( ToggleFullscreen, FExecuteAction::CreateStatic( &FMainFrameActionCallbacks::ToggleFullscreen_Execute ), FCanExecuteAction(), FIsActionChecked::CreateStatic( &FMainFrameActionCallbacks::FullScreen_IsChecked ) )
269 Вызывает UI_COMMAND(OpenWidgetReflector, "Open Widget Reflector", "Opens the Widget Reflector", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Shift | EModifierKey::Control , EKeys::W))
270 Вызывает ActionList->MapAction(OpenWidgetReflector, FExecuteAction::CreateStatic(&FMainFrameActionCallbacks::OpenWidgetReflector_Execute))
272 Вызывает FGlobalEditorCommonCommands::MapActions(ActionList)
```

<a id="sym-1055817"></a>

## FMainFrameCommands::RegisterCommands::__anonab6ecad00202

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 119 · function

```
FMainFrameCommands::RegisterCommands::__anonab6ecad00202()
```

Лямбда AST · строки 119–119

```
119 Захват лямбды — []
119 Вызывает FSourceControlWindows::ChoosePackagesToCheckIn()
```

<a id="sym-1055818"></a>

## FMainFrameCommands::RegisterCommands::__anonab6ecad00302

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 122 · function

```
FMainFrameCommands::RegisterCommands::__anonab6ecad00302()
```

Лямбда AST · строки 122–122

```
122 Захват лямбды — []
122 Вызывает FSourceControlWindows::SyncLatest()
```

<a id="sym-1055819"></a>

## FMainFrameActionCallbacks::OnUnhandledKeyDownEvent

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 275 · function

```
FReply FMainFrameActionCallbacks::OnUnhandledKeyDownEvent(const FKeyEvent & InKeyEvent)
```

AST · строки 275–290

```
277 Если (!GIsSlowTask)
279   Если (FMainFrameCommands::ActionList->ProcessCommandBindings(InKeyEvent))
281     Возвращает FReply::Handled()
283   Иначе
283     Если (FPlayWorldCommands::GlobalPlayWorldActions.IsValid() && FPlayWorldCommands::GlobalPlayWorldActions->ProcessCommandBindings(InKeyEvent))
285       Возвращает FReply::Handled()
289 Возвращает FReply::Unhandled()
```

<a id="sym-1055820"></a>

## FMainFrameActionCallbacks::DefaultCanExecuteAction

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 292 · function

```
bool FMainFrameActionCallbacks::DefaultCanExecuteAction()
```

AST · строки 292–295

```
294 Возвращает FSlateApplication::Get().IsNormalExecution()
```

<a id="sym-1055821"></a>

## FMainFrameActionCallbacks::ChoosePackagesToSave

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 297 · function

```
void FMainFrameActionCallbacks::ChoosePackagesToSave()
```

AST · строки 297–311

```
299 Объявляет — const bool bPromptUserToSave = true;
300 Объявляет — const bool bSaveMapPackages = true;
301 Объявляет — const bool bSaveContentPackages = true;
302 Объявляет — const bool bFastSave = false;
303 Объявляет — const bool bClosingEditor = false;
304 Объявляет — const bool bNotifyNoPackagesSaved = true;
305 Объявляет — const bool bCanBeDeclined = false;
308 Объявляет — const bool bSkipExternalObjectSave = true;
310 Вызывает FEditorFileUtils::SaveDirtyPackages( bPromptUserToSave, bSaveMapPackages, bSaveContentPackages, bFastSave, bNotifyNoPackagesSaved, bCanBeDeclined, nullptr, FEditorFileUtils::FShouldIgnorePackage::Default, bSkipExternalObjectSave)
```

<a id="sym-1055822"></a>

## FMainFrameActionCallbacks::ViewChangelists

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 313 · function

```
void FMainFrameActionCallbacks::ViewChangelists()
```

AST · строки 313–316

```
315 Вызывает ISourceControlWindowsModule::Get().ShowChangelistsTab()
```

<a id="sym-1055823"></a>

## FMainFrameActionCallbacks::CanViewChangelists

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 318 · function

```
bool FMainFrameActionCallbacks::CanViewChangelists()
```

AST · строки 318–321

```
320 Возвращает ISourceControlWindowsModule::Get().CanShowChangelistsTab()
```

<a id="sym-1055824"></a>

## FMainFrameActionCallbacks::ViewSnapshotHistory

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 323 · function

```
void FMainFrameActionCallbacks::ViewSnapshotHistory()
```

AST · строки 323–326

```
325 Возвращает ISourceControlWindowsModule::Get().ShowSnapshotHistoryTab()
```

<a id="sym-1055825"></a>

## FMainFrameActionCallbacks::CanViewSnapshotHistory

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 328 · function

```
bool FMainFrameActionCallbacks::CanViewSnapshotHistory()
```

AST · строки 328–331

```
330 Возвращает ISourceControlWindowsModule::Get().CanShowSnapshotHistoryTab()
```

<a id="sym-1055826"></a>

## FMainFrameActionCallbacks::ViewBranchExplorer

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 333 · function

```
void FMainFrameActionCallbacks::ViewBranchExplorer()
```

AST · строки 333–336

```
335 Вызывает ISourceControlWindowsModule::Get().ShowBranchExplorerTab()
```

<a id="sym-1055827"></a>

## FMainFrameActionCallbacks::CanViewBranchExplorer

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 338 · function

```
bool FMainFrameActionCallbacks::CanViewBranchExplorer()
```

AST · строки 338–341

```
340 Возвращает ISourceControlWindowsModule::Get().CanShowBranchExplorerTab()
```

<a id="sym-1055828"></a>

## FMainFrameActionCallbacks::IsVisibleBranchExplorer

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 343 · function

```
bool FMainFrameActionCallbacks::IsVisibleBranchExplorer()
```

AST · строки 343–346

```
345 Возвращает ISourceControlWindowsModule::Get().IsVisibleBranchExplorerTab()
```

<a id="sym-1055829"></a>

## FMainFrameActionCallbacks::CheckOutModifiedFiles

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 348 · function

```
void FMainFrameActionCallbacks::CheckOutModifiedFiles()
```

AST · строки 348–359

```
350 Объявляет — TArray<UPackage*> PackagesToSave;
351 Вызывает FEditorFileUtils::GetDirtyPackages(PackagesToSave)
353 Объявляет — FEditorFileUtils::FPromptForCheckoutAndSaveParams SaveParams;
354 Записывает в SaveParams.bCheckDirty значение true
355 Записывает в SaveParams.bPromptToSave значение false
356 Записывает в SaveParams.bIsExplicitSave значение true
358 Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, SaveParams)
```

<a id="sym-1055830"></a>

## FMainFrameActionCallbacks::CanCheckOutModifiedFiles

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 361 · function

```
bool FMainFrameActionCallbacks::CanCheckOutModifiedFiles()
```

AST · строки 361–371

```
363 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
364 Если (ISourceControlModule::Get().IsEnabled() && ISourceControlModule::Get().GetProvider().IsAvailable())
367   Возвращает FEditorFileUtils::HasDirtyPackages()
370 Возвращает false
```

<a id="sym-1055831"></a>

## FMainFrameActionCallbacks::ConnectToSourceControl

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 373 · function

```
void FMainFrameActionCallbacks::ConnectToSourceControl()
```

AST · строки 373–377

```
375 Объявляет — ELoginWindowMode::Type Mode = !FSlateApplication::Get().GetActiveModalWindow().IsValid() ? ELoginWindowMode::Modeless : ELoginWindowMode::Modal;
376 Вызывает ISourceControlModule::Get().ShowLoginDialog(FSourceControlLoginClosed(), Mode, EOnLoginWindowStartup::PreserveProvider)
```

<a id="sym-1055832"></a>

## FMainFrameActionCallbacks::CanSaveWorld

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 379 · function

```
bool FMainFrameActionCallbacks::CanSaveWorld()
```

AST · строки 379–382

```
381 Возвращает FSlateApplication::Get().IsNormalExecution() && (!GUnrealEd || !GUnrealEd->GetPackageAutoSaver().IsAutoSaving())
```

<a id="sym-1055833"></a>

## FMainFrameActionCallbacks::SaveAll

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 384 · function

```
void FMainFrameActionCallbacks::SaveAll()
```

AST · строки 384–393

```
386 Объявляет — const bool bPromptUserToSave = false;
387 Объявляет — const bool bSaveMapPackages = true;
388 Объявляет — const bool bSaveContentPackages = true;
389 Объявляет — const bool bFastSave = false;
390 Объявляет — const bool bNotifyNoPackagesSaved = false;
391 Объявляет — const bool bCanBeDeclined = false;
392 Вызывает FEditorFileUtils::SaveDirtyPackages( bPromptUserToSave, bSaveMapPackages, bSaveContentPackages, bFastSave, bNotifyNoPackagesSaved, bCanBeDeclined )
```

<a id="sym-1055834"></a>

## FMainFrameActionCallbacks::CanSubmitContent

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 395 · function

```
bool FMainFrameActionCallbacks::CanSubmitContent()
```

AST · строки 395–401

```
400 Возвращает GLevelEditorModeTools().CanAutoSave() && FSourceControlWindows::CanChoosePackagesToCheckIn()
```

<a id="sym-1055835"></a>

## FMainFrameActionCallbacks::CanSyncContent

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 403 · function

```
bool FMainFrameActionCallbacks::CanSyncContent()
```

AST · строки 403–406

```
405 Возвращает GLevelEditorModeTools().CanAutoSave() && FSourceControlWindows::CanSyncLatest()
```

<a id="sym-1055836"></a>

## FMainFrameActionCallbacks::CacheProjectNames

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 410 · function

```
void FMainFrameActionCallbacks::CacheProjectNames()
```

AST · строки 410–414

```
413 Записывает в RecentProjects значение GetDefault<UEditorSettings>()->RecentlyOpenedProjectFiles
```

<a id="sym-1055837"></a>

## FMainFrameActionCallbacks::NewProject

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 416 · function

```
void FMainFrameActionCallbacks::NewProject(bool bAllowProjectOpening,bool bAllowProjectCreate)
```

AST · строки 416–446

```
418 Если (GUnrealEd->WarnIfLightingBuildIsCurrentlyRunning())
420   Завершает вызов без значения
423 Если (const TSharedPtr<SWindow> ExistingWindow = NewProjectWindowWeak.Pin())
425   Вызывает ExistingWindow->ShowWindow()
426   Вызывает ExistingWindow->BringToFront(/* bForce */ false)
427   Вызывает ExistingWindow->FlashWindow()
428   Завершает вызов без значения
431 Объявляет — TSharedRef<SWindow> NewProjectWindow = CreateProjectBrowserWindow(bAllowProjectOpening, bAllowProjectCreate);
433 Вызывает NewProjectWindow->SetContent( FGameProjectGenerationModule::Get().CreateGameProjectDialog(bAllowProjectOpening, bAllowProjectCreate) )
435 Записывает в NewProjectWindowWeak значение NewProjectWindow
437 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::GetModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
438 Если (MainFrameModule.GetParentWindow().IsValid())
440   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(NewProjectWindow, MainFrameModule.GetParentWindow().ToSharedRef())
442 Иначе
444   Вызывает FSlateApplication::Get().AddWindow(NewProjectWindow)
```

<a id="sym-1055838"></a>

## FMainFrameActionCallbacks::AddCodeToProject

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 448 · function

```
void FMainFrameActionCallbacks::AddCodeToProject()
```

AST · строки 448–451

```
450 Вызывает FGameProjectGenerationModule::Get().OpenAddCodeToProjectDialog()
```

<a id="sym-1055839"></a>

## FMainFrameActionCallbacks::CanAddCodeToProject

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 453 · function

```
bool FMainFrameActionCallbacks::CanAddCodeToProject()
```

Возвращает результат IsCPPAllowed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–456

```
455 Возвращает IsCPPAllowed()
```

<a id="sym-1055840"></a>

## FMainFrameActionCallbacks::IsAddCodeToProjectVisible

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 458 · function

```
bool FMainFrameActionCallbacks::IsAddCodeToProjectVisible()
```

Возвращает результат IsCPPAllowed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–461

```
460 Возвращает IsCPPAllowed()
```

<a id="sym-1055841"></a>

## FMainFrameActionCallbacks::RefreshCodeProject

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 463 · function

```
void FMainFrameActionCallbacks::RefreshCodeProject()
```

AST · строки 463–476

```
465 Если ( !FSourceCodeNavigation::IsCompilerAvailable() )
468   Вызывает FSourceCodeNavigation::AccessOnCompilerNotFound().Broadcast()
471 Объявляет — FText FailReason, FailLog;
472 Если (!FGameProjectGenerationModule::Get().UpdateCodeProject(FailReason, FailLog))
474   Вызывает SOutputLogDialog::Open(LOCTEXT("RefreshProject", "Refresh Project"), FailReason, FailLog, FText::GetEmpty())
```

<a id="sym-1055842"></a>

## FMainFrameActionCallbacks::CanRefreshCodeProject

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 478 · function

```
bool FMainFrameActionCallbacks::CanRefreshCodeProject()
```

AST · строки 478–481

```
480 Возвращает IsCPPAllowed() && IsCodeProject()
```

<a id="sym-1055843"></a>

## FMainFrameActionCallbacks::IsRefreshCodeProjectVisible

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 483 · function

```
bool FMainFrameActionCallbacks::IsRefreshCodeProjectVisible()
```

Возвращает результат IsCPPAllowed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 483–486

```
485 Возвращает IsCPPAllowed()
```

<a id="sym-1055844"></a>

## FMainFrameActionCallbacks::IsCodeProject

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 488 · function

```
bool FMainFrameActionCallbacks::IsCodeProject()
```

AST · строки 488–493

```
491 Объявляет — const bool bIsCodeProject = IFileManager::Get().DirectoryExists(*FPaths::GameSourceDir());
492 Возвращает bIsCodeProject
```

<a id="sym-1055845"></a>

## FMainFrameActionCallbacks::OpenIDE

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 495 · function

```
void FMainFrameActionCallbacks::OpenIDE()
```

AST · строки 495–509

```
497 Если ( !FSourceCodeNavigation::IsCompilerAvailable() )
500   Вызывает FSourceCodeNavigation::AccessOnCompilerNotFound().Broadcast()
502 Иначе
504   Если ( !FSourceCodeNavigation::OpenModuleSolution() )
506     Вызывает FMessageDialog::Open( EAppMsgType::Ok, LOCTEXT("OpenIDEFailed_UnableToOpenSolution", "Unable to open solution"))
```

<a id="sym-1055846"></a>

## FMainFrameActionCallbacks::CanOpenIDE

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 511 · function

```
bool FMainFrameActionCallbacks::CanOpenIDE()
```

AST · строки 511–514

```
513 Возвращает IsCPPAllowed() && IsCodeProject()
```

<a id="sym-1055847"></a>

## FMainFrameActionCallbacks::IsOpenIDEVisible

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 516 · function

```
bool FMainFrameActionCallbacks::IsOpenIDEVisible()
```

AST · строки 516–519

```
518 Возвращает IsCPPAllowed() && FSourceCodeNavigation::DoesModuleSolutionExist()
```

<a id="sym-1055848"></a>

## FMainFrameActionCallbacks::IsCPPAllowed

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 521 · function

```
bool FMainFrameActionCallbacks::IsCPPAllowed()
```

AST · строки 521–524

```
523 Возвращает ensure(GUnrealEd) && GUnrealEd->GetUnrealEdOptions()->IsCPPAllowed()
```

<a id="sym-1055849"></a>

## FMainFrameActionCallbacks::ZipUpProject

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 526 · function

```
void FMainFrameActionCallbacks::ZipUpProject()
```

AST · строки 526–557

```
528 Объявляет — bool bOpened = false;
529 Объявляет — TArray<FString> SaveFilenames;
530 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
531 Если (DesktopPlatform != NULL)
533   Записывает в bOpened значение DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), NSLOCTEXT("UnrealEd", "ZipUpProject", "Zip file location").ToString(), FPaths::ProjectDir(), FApp::GetProjectName(), TEXT("Zip file|*.zip"), EFileDialogFlags::None, SaveFilenames)
543 Если (bOpened)
545   Перебор — for (FString FileName : SaveFilenames)
548     Объявляет — FString FinalFileName = FPaths::ConvertRelativePathToFull(FileName);
549     Объявляет — FString ProjectPath = FPaths::IsProjectFilePathSet() ? FPaths::ConvertRelativePathToFull(FPaths::ProjectDir()) : FPaths::RootDir() / FApp::GetProjectName();
551     Объявляет — FString CommandLine = FString::Printf(TEXT("ZipProjectUp -nocompileeditor -project=\"%s\" -install=\"%s\""), *ProjectPath, *FinalFileName);
553     Вызывает IUATHelperModule::Get().CreateUatTask( CommandLine, GetTargetPlatformManager()->GetRunningTargetPlatform()->DisplayName(), LOCTEXT("ZipTaskName", "Zipping Up Project"), LOCTEXT("ZipTaskShortName", "Zip Project Task"), FAppStyle::GetBrush(TEXT("MainFrame.CookContent")), nullptr, IUATHelperModule::UatTaskResultCallack(), FPaths::GetPath(FinalFileName))
```

<a id="sym-1055850"></a>

## FMainFrameActionCallbacks::OpenCurrentProjectDirectory

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 559 · function

```
void FMainFrameActionCallbacks::OpenCurrentProjectDirectory()
```

AST · строки 559–563

```
561 Объявляет — FString ProjectDirectory = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir());
562 Вызывает FPlatformProcess::ExploreFolder(*ProjectDirectory)
```

<a id="sym-1055851"></a>

## FMainFrameActionCallbacks::SwitchProjectByIndex

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 565 · function

```
void FMainFrameActionCallbacks::SwitchProjectByIndex(int32 ProjectIndex)
```

AST · строки 565–568

```
567 Вызывает FUnrealEdMisc::Get().SwitchProject(RecentProjects[ProjectIndex].ProjectName)
```

<a id="sym-1055852"></a>

## FMainFrameActionCallbacks::SwitchProject

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 570 · function

```
void FMainFrameActionCallbacks::SwitchProject(const FString & GameOrProjectFileName)
```

AST · строки 570–573

```
572 Вызывает FUnrealEdMisc::Get().SwitchProject(GameOrProjectFileName)
```

<a id="sym-1055853"></a>

## FMainFrameActionCallbacks::OpenBackupDirectory

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 575 · function

```
void FMainFrameActionCallbacks::OpenBackupDirectory(FString BackupFile)
```

AST · строки 575–578

```
577 Вызывает FPlatformProcess::LaunchFileInDefaultExternalApplication(*FPaths::GetPath(FPaths::ConvertRelativePathToFull(BackupFile)))
```

<a id="sym-1055854"></a>

## FMainFrameActionCallbacks::ToggleFullscreen_Execute

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 580 · function

```
void FMainFrameActionCallbacks::ToggleFullscreen_Execute()
```

AST · строки 580–598

```
582 Ветка препроцессора — #if !PLATFORM_MAC && !PLATFORM_LINUX // Fullscreen mode in the editor is currently unsupported on Mac or Linux
583   Если ( GIsEditor && FApp::HasProjectName() )
585     Объявляет — TSharedPtr<SDockTab> LevelEditorTabPtr = FGlobalTabmanager::Get()->TryInvokeTab(FTabId("LevelEditor"));
586     Объявляет — const TSharedPtr<SWindow> LevelEditorWindow = FSlateApplication::Get().FindWidgetWindow( LevelEditorTabPtr.ToSharedRef() );
588     Если (LevelEditorWindow->GetWindowMode() == EWindowMode::Windowed)
590       Вызывает LevelEditorWindow->SetWindowMode(EWindowMode::WindowedFullscreen)
592     Иначе
594       Вызывает LevelEditorWindow->SetWindowMode(EWindowMode::Windowed)
```

<a id="sym-1055855"></a>

## FMainFrameActionCallbacks::FullScreen_IsChecked

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 600 · function

```
bool FMainFrameActionCallbacks::FullScreen_IsChecked()
```

AST · строки 600–611

```
602 Объявляет — const TSharedPtr<SDockTab> LevelEditorTabPtr = FModuleManager::Get().GetModuleChecked<FLevelEditorModule>( "LevelEditor" ).GetLevelEditorTab();
604 Объявляет — const TSharedPtr<SWindow> LevelEditorWindow = LevelEditorTabPtr.IsValid() ? LevelEditorTabPtr->GetParentWindow() : TSharedPtr<SWindow>();
608 Возвращает (LevelEditorWindow.IsValid()) ? (LevelEditorWindow->GetWindowMode() != EWindowMode::Windowed) : false
```

<a id="sym-1055856"></a>

## FMainFrameActionCallbacks::CanSwitchToProject

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 614 · function

```
bool FMainFrameActionCallbacks::CanSwitchToProject(int32 InProjectIndex)
```

AST · строки 614–627

```
616 Если (FApp::HasProjectName() && RecentProjects[InProjectIndex].ProjectName.StartsWith(FApp::GetProjectName()))
618   Возвращает false
621 Если (FPaths::IsProjectFilePathSet() && RecentProjects[InProjectIndex].ProjectName == FPaths::GetProjectFilePath())
623   Возвращает false
626 Возвращает true
```

<a id="sym-1055857"></a>

## FMainFrameActionCallbacks::IsSwitchProjectChecked

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 629 · function

```
bool FMainFrameActionCallbacks::IsSwitchProjectChecked(int32 InProjectIndex)
```

AST · строки 629–632

```
631 Возвращает CanSwitchToProject( InProjectIndex ) == false
```

<a id="sym-1055858"></a>

## FMainFrameActionCallbacks::Exit

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 635 · function

```
void FMainFrameActionCallbacks::Exit()
```

AST · строки 635–643

```
637 Вызывает FSlateApplication::Get().LeaveDebuggingMode()
642 Вызывает GEngine->DeferredCommands.Add( TEXT("CLOSE_SLATE_MAINFRAME"))
```

<a id="sym-1055859"></a>

## FMainFrameActionCallbacks::Undo_CanExecute

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 646 · function

```
bool FMainFrameActionCallbacks::Undo_CanExecute()
```

AST · строки 646–649

```
648 Возвращает GUnrealEd->Trans->CanUndo() && FSlateApplication::Get().IsNormalExecution()
```

<a id="sym-1055860"></a>

## FMainFrameActionCallbacks::Redo_CanExecute

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 651 · function

```
bool FMainFrameActionCallbacks::Redo_CanExecute()
```

AST · строки 651–654

```
653 Возвращает GUnrealEd->Trans->CanRedo() && FSlateApplication::Get().IsNormalExecution()
```

<a id="sym-1055861"></a>

## FMainFrameActionCallbacks::ExecuteExecCommand

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 657 · function

```
void FMainFrameActionCallbacks::ExecuteExecCommand(FString Command)
```

AST · строки 657–660

```
659 Вызывает GUnrealEd->Exec( GEditor->GetEditorWorldContext(false).World(), *Command )
```

<a id="sym-1055862"></a>

## FMainFrameActionCallbacks::OpenSlateApp_ViaModule

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 663 · function

```
void FMainFrameActionCallbacks::OpenSlateApp_ViaModule(FName AppName,FName ModuleName)
```

AST · строки 663–667

```
665 Вызывает FModuleManager::Get().LoadModule( ModuleName )
666 Вызывает OpenSlateApp( AppName )
```

<a id="sym-1055863"></a>

## FMainFrameActionCallbacks::OpenSlateApp

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 669 · function

```
void FMainFrameActionCallbacks::OpenSlateApp(FName AppName)
```

AST · строки 669–672

```
671 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId(AppName))
```

<a id="sym-1055864"></a>

## FMainFrameActionCallbacks::OpenSlateApp_IsChecked

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 674 · function

```
bool FMainFrameActionCallbacks::OpenSlateApp_IsChecked(FName AppName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 674–677

```
676 Возвращает false
```

<a id="sym-1055865"></a>

## FMainFrameActionCallbacks::ReportABug

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 679 · function

```
void FMainFrameActionCallbacks::ReportABug()
```

AST · строки 679–686

```
681 Объявляет — FString ReportABugURL;
682 Если (FUnrealEdMisc::Get().GetURL(TEXT("ReportABugURL"), ReportABugURL, false))
684   Вызывает FPlatformProcess::LaunchURL(*ReportABugURL, NULL, NULL)
```

<a id="sym-1055866"></a>

## FMainFrameActionCallbacks::OpenIssueTracker

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 688 · function

```
void FMainFrameActionCallbacks::OpenIssueTracker()
```

AST · строки 688–695

```
690 Объявляет — FString IssueTrackerURL;
691 Если (FUnrealEdMisc::Get().GetURL(TEXT("IssueTrackerURL"), IssueTrackerURL, false))
693   Вызывает FPlatformProcess::LaunchURL(*IssueTrackerURL, NULL, NULL)
```

<a id="sym-1055867"></a>

## FMainFrameActionCallbacks::VisitSearchForAnswersPage

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 697 · function

```
void FMainFrameActionCallbacks::VisitSearchForAnswersPage()
```

AST · строки 697–704

```
699 Объявляет — FString SearchForAnswersURL;
700 Если (FUnrealEdMisc::Get().GetURL( TEXT("SearchForAnswersURL"), SearchForAnswersURL, true ))
702   Вызывает FPlatformProcess::LaunchURL( *SearchForAnswersURL, NULL, NULL )
```

<a id="sym-1055868"></a>

## FMainFrameActionCallbacks::VisitSupportWebSite

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 706 · function

```
void FMainFrameActionCallbacks::VisitSupportWebSite()
```

AST · строки 706–713

```
708 Объявляет — FString SupportWebsiteURL;
709 Если (FUnrealEdMisc::Get().GetURL( TEXT("SupportWebsiteURL"), SupportWebsiteURL, true ))
711   Вызывает FPlatformProcess::LaunchURL( *SupportWebsiteURL, NULL, NULL )
```

<a id="sym-1055869"></a>

## FMainFrameActionCallbacks::VisitEpicGamesDotCom

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 715 · function

```
void FMainFrameActionCallbacks::VisitEpicGamesDotCom()
```

AST · строки 715–722

```
717 Объявляет — FString EpicGamesURL;
718 Если (FUnrealEdMisc::Get().GetURL( TEXT("EpicGamesURL"), EpicGamesURL ))
720   Вызывает FPlatformProcess::LaunchURL( *EpicGamesURL, NULL, NULL )
```

<a id="sym-1055870"></a>

## FMainFrameActionCallbacks::DocumentationHome

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 724 · function

```
void FMainFrameActionCallbacks::DocumentationHome()
```

AST · строки 724–727

```
726 Вызывает IDocumentation::Get()->OpenHome(FDocumentationSourceInfo(TEXT("help_menu")))
```

<a id="sym-1055871"></a>

## FMainFrameActionCallbacks::VisitOnlineLearning

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 729 · function

```
void FMainFrameActionCallbacks::VisitOnlineLearning()
```

AST · строки 729–736

```
731 Объявляет — FString URL;
732 Если (FUnrealEdMisc::Get().GetURL(TEXT("OnlineLearningURL"), URL))
734   Вызывает FPlatformProcess::LaunchURL(*URL, NULL, NULL)
```

<a id="sym-1055872"></a>

## FMainFrameActionCallbacks::BrowseAPIReference

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 738 · function

```
void FMainFrameActionCallbacks::BrowseAPIReference()
```

AST · строки 738–741

```
740 Вызывает IDocumentation::Get()->OpenAPIHome(FDocumentationSourceInfo(TEXT("help_menu")))
```

<a id="sym-1055873"></a>

## FMainFrameActionCallbacks::BrowseCVars

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 743 · function

```
void FMainFrameActionCallbacks::BrowseCVars()
```

AST · строки 743–746

```
745 Вызывает GEditor->Exec(GEditor->GetEditorWorldContext().World(), TEXT("help"))
```

<a id="sym-1055874"></a>

## FMainFrameActionCallbacks::VisitCommunityHome

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 748 · function

```
void FMainFrameActionCallbacks::VisitCommunityHome()
```

AST · строки 748–755

```
750 Объявляет — FString URL;
751 Если (FUnrealEdMisc::Get().GetURL(TEXT("CommunityHomeURL"), URL))
753   Вызывает FPlatformProcess::LaunchURL(*URL, NULL, NULL)
```

<a id="sym-1055875"></a>

## FMainFrameActionCallbacks::VisitForums

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 757 · function

```
void FMainFrameActionCallbacks::VisitForums()
```

AST · строки 757–764

```
759 Объявляет — FString URL;
760 Если (FUnrealEdMisc::Get().GetURL(TEXT("ForumsURL"), URL))
762   Вызывает FPlatformProcess::LaunchURL(*URL, NULL, NULL)
```

<a id="sym-1055876"></a>

## FMainFrameActionCallbacks::VisitCommunitySnippets

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 766 · function

```
void FMainFrameActionCallbacks::VisitCommunitySnippets()
```

AST · строки 766–773

```
768 Объявляет — FString URL;
769 Если (FUnrealEdMisc::Get().GetURL(TEXT("SnippetsURL"), URL))
771   Вызывает FPlatformProcess::LaunchURL(*URL, NULL, NULL)
```

<a id="sym-1055877"></a>

## FMainFrameActionCallbacks::AboutUnrealEd_Execute

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 775 · function

```
void FMainFrameActionCallbacks::AboutUnrealEd_Execute()
```

AST · строки 775–800

```
777 Объявляет — const FText AboutWindowTitle = LOCTEXT( "AboutUnrealEditor", "About Unreal Editor" );
779 Объявляет — TSharedPtr<SWindow> AboutWindow = SNew(SWindow) .Title( AboutWindowTitle ) .ClientSize(FVector2D(720.f, 538.f)) .SupportsMaximize(false) .SupportsMinimize(false) .SizingRule( ESizingRule::FixedSize ) [ SNew(SAboutScreen) ];
789 Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>( "MainFrame" );
790 Объявляет — TSharedPtr<SWindow> ParentWindow = MainFrame.GetParentWindow();
792 Если ( ParentWindow.IsValid() )
794   Вызывает FSlateApplication::Get().AddModalWindow(AboutWindow.ToSharedRef(), ParentWindow.ToSharedRef())
796 Иначе
798   Вызывает FSlateApplication::Get().AddWindow(AboutWindow.ToSharedRef())
```

<a id="sym-1055878"></a>

## FMainFrameActionCallbacks::CreditsUnrealEd_Execute

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 802 · function

```
void FMainFrameActionCallbacks::CreditsUnrealEd_Execute()
```

AST · строки 802–828

```
804 Объявляет — const FText CreditsWindowTitle = LOCTEXT("CreditsUnrealEditor", "Credits");
806 Объявляет — TSharedPtr<SWindow> CreditsWindow = SNew(SWindow) .Title(CreditsWindowTitle) .ClientSize(FVector2D(600.f, 700.f)) .SupportsMaximize(false) .SupportsMinimize(false) .SizingRule(ESizingRule::FixedSize) [ SNew(SCreditsScreen) ];
817 Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
818 Объявляет — TSharedPtr<SWindow> ParentWindow = MainFrame.GetParentWindow();
820 Если ( ParentWindow.IsValid() )
822   Вызывает FSlateApplication::Get().AddModalWindow(CreditsWindow.ToSharedRef(), ParentWindow.ToSharedRef())
824 Иначе
826   Вызывает FSlateApplication::Get().AddWindow(CreditsWindow.ToSharedRef())
```

<a id="sym-1055879"></a>

## FMainFrameActionCallbacks::OpenWidgetReflector_Execute

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 830 · function

```
void FMainFrameActionCallbacks::OpenWidgetReflector_Execute()
```

AST · строки 830–833

```
832 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId("WidgetReflector"))
```

<a id="sym-1055880"></a>

## FMainFrameActionCallbacks::CreateProjectBrowserWindow

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 835 · function

```
TSharedRef<SWindow> FMainFrameActionCallbacks::CreateProjectBrowserWindow(bool bAllowProjectOpening,bool bAllowProjectCreate)
```

AST · строки 835–862

```
837 Объявляет — FText Title;
838 Если (bAllowProjectOpening && bAllowProjectCreate)
840   Записывает в Title значение LOCTEXT("SelectProjectWindowHeader", "Select Project")
842 Иначе
842   Если (bAllowProjectOpening)
844     Записывает в Title значение LOCTEXT("OpenProjectWindowHeader", "Open Project")
846   Иначе
848     Записывает в Title значение LOCTEXT("NewProjectWindowHeader", "New Project")
851 Объявляет — constexpr float MinWidthToAvoidOverlap = 900.f;
852 Объявляет — constexpr float MinHeightToAvoidOverlap = 640.f;
854 Возвращает SNew(SWindow) .Title(Title) .ClientSize(FMainFrameModule::GetProjectBrowserWindowSize()) .SizingRule(ESizingRule::UserSized) .SupportsMinimize(false) .SupportsMaximize(false) .MinWidth(MinWidthToAvoidOverlap) .MinHeight(MinHeightToAvoidOverlap)
```

<a id="sym-1055881"></a>

## FMainFrameActionCallbacks::AddMessageLog

Source/Editor/MainFrame/Private/Frame/MainFrameActions.cpp, строка 868 · function

```
void FMainFrameActionCallbacks::AddMessageLog(const FText & Text,const FText & Detail,const FString & TutorialLink,const FString & DocumentationLink)
```

AST · строки 868–884

```
870 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error);
871 Вызывает Message->AddToken(FTextToken::Create(Text))
872 Вызывает Message->AddToken(FTextToken::Create(Detail))
873 Если (!TutorialLink.IsEmpty())
875   Вызывает Message->AddToken(FTutorialToken::Create(TutorialLink))
877 Если (!DocumentationLink.IsEmpty())
879   Вызывает Message->AddToken(FDocumentationToken::Create(DocumentationLink))
881 Объявляет — FMessageLog MessageLog("PackagingResults");
882 Вызывает MessageLog.AddMessage(Message)
883 Вызывает MessageLog.Open()
```

<a id="sym-1055882"></a>

## FMainFrameCommands::FMainFrameCommands

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 22 · prototype

```
FMainFrameCommands::FMainFrameCommands()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055815)

Комментарий исходника

```
FMainFrameCommands constructor
```

<a id="sym-1055883"></a>

## FMainFrameCommands::RegisterCommands

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 83 · prototype

```
void FMainFrameCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055816)

<a id="sym-1055884"></a>

## FMainFrameCommands::RegisterLayoutCommands

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 92 · prototype

```
void FMainFrameCommands::RegisterLayoutCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-1055885"></a>

## FMainFrameActionCallbacks::OnUnhandledKeyDownEvent

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 104 · prototype

```
FReply FMainFrameActionCallbacks::OnUnhandledKeyDownEvent(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055819)

Комментарий исходника

```
Global handler for unhandled key-down events in the editor.
```

<a id="sym-1055886"></a>

## FMainFrameActionCallbacks::DefaultCanExecuteAction

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 110 · prototype

```
bool FMainFrameActionCallbacks::DefaultCanExecuteAction()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055820)

Комментарий исходника

```
The default can execute action for all commands unless they override it
By default commands cannot be executed if the application is in K2 debug mode.
```

<a id="sym-1055887"></a>

## FMainFrameActionCallbacks::CanSaveWorld

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 113 · prototype

```
bool FMainFrameActionCallbacks::CanSaveWorld()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055832)

Комментарий исходника

```
Determine whether we are allowed to save the world at this moment
```

<a id="sym-1055888"></a>

## FMainFrameActionCallbacks::SaveAll

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 116 · prototype

```
void FMainFrameActionCallbacks::SaveAll()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055833)

Комментарий исходника

```
Saves all levels and asset packages
```

<a id="sym-1055889"></a>

## FMainFrameActionCallbacks::CanSubmitContent

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 119 · prototype

```
bool FMainFrameActionCallbacks::CanSubmitContent()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055834)

Комментарий исходника

```
Determine whether we are allowed to submit content at this moment
```

<a id="sym-1055890"></a>

## FMainFrameActionCallbacks::CanSyncContent

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 122 · prototype

```
bool FMainFrameActionCallbacks::CanSyncContent()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055835)

Комментарий исходника

```
Determine whether we are allocated to sync content at this moment
```

<a id="sym-1055891"></a>

## FMainFrameActionCallbacks::ChoosePackagesToSave

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 125 · prototype

```
void FMainFrameActionCallbacks::ChoosePackagesToSave()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055821)

Комментарий исходника

```
Opens a dialog to choose packages to save
```

<a id="sym-1055892"></a>

## FMainFrameActionCallbacks::ViewChangelists

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 128 · prototype

```
void FMainFrameActionCallbacks::ViewChangelists()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055822)

Комментарий исходника

```
Opens a dialog to view the pending changelists
```

<a id="sym-1055893"></a>

## FMainFrameActionCallbacks::CanViewChangelists

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 131 · prototype

```
bool FMainFrameActionCallbacks::CanViewChangelists()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055823)

Комментарий исходника

```
Determines whether we can show the changelist view
```

<a id="sym-1055894"></a>

## FMainFrameActionCallbacks::ViewSnapshotHistory

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 134 · prototype

```
void FMainFrameActionCallbacks::ViewSnapshotHistory()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055824)

Комментарий исходника

```
Opens a dialog to view the past snapshots
```

<a id="sym-1055895"></a>

## FMainFrameActionCallbacks::CanViewSnapshotHistory

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 137 · prototype

```
bool FMainFrameActionCallbacks::CanViewSnapshotHistory()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055825)

Комментарий исходника

```
Determines whether we can show the past snapshots view
```

<a id="sym-1055896"></a>

## FMainFrameActionCallbacks::ViewBranchExplorer

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 140 · prototype

```
void FMainFrameActionCallbacks::ViewBranchExplorer()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055826)

Комментарий исходника

```
Opens a dialog to view the branch explorer
```

<a id="sym-1055897"></a>

## FMainFrameActionCallbacks::CanViewBranchExplorer

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 143 · prototype

```
bool FMainFrameActionCallbacks::CanViewBranchExplorer()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055827)

Комментарий исходника

```
Determines whether we can show the branch explorer view
```

<a id="sym-1055898"></a>

## FMainFrameActionCallbacks::IsVisibleBranchExplorer

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 146 · prototype

```
bool FMainFrameActionCallbacks::IsVisibleBranchExplorer()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055828)

Комментарий исходника

```
Determines whether we can show the branch explorer menu item
```

<a id="sym-1055899"></a>

## FMainFrameActionCallbacks::CheckOutModifiedFiles

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 149 · prototype

```
void FMainFrameActionCallbacks::CheckOutModifiedFiles()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055829)

Комментарий исходника

```
Opens a dialog to check out any assets which have been modified
```

<a id="sym-1055900"></a>

## FMainFrameActionCallbacks::CanCheckOutModifiedFiles

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 152 · prototype

```
bool FMainFrameActionCallbacks::CanCheckOutModifiedFiles()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055830)

Комментарий исходника

```
Determines whether we can show the dialog to check out any assets which have been modified
```

<a id="sym-1055901"></a>

## FMainFrameActionCallbacks::ConnectToSourceControl

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 155 · prototype

```
void FMainFrameActionCallbacks::ConnectToSourceControl()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055831)

Комментарий исходника

```
Enable source control features
```

<a id="sym-1055902"></a>

## FMainFrameActionCallbacks::Exit

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 158 · prototype

```
void FMainFrameActionCallbacks::Exit()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055858)

Комментарий исходника

```
Quits the application
```

<a id="sym-1055903"></a>

## FMainFrameActionCallbacks::Undo_CanExecute

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 161 · prototype

```
bool FMainFrameActionCallbacks::Undo_CanExecute()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055859)

Комментарий исходника

```
Edit menu commands
```

<a id="sym-1055904"></a>

## FMainFrameActionCallbacks::Redo_CanExecute

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 162 · prototype

```
bool FMainFrameActionCallbacks::Redo_CanExecute()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055860)

<a id="sym-1055905"></a>

## FMainFrameActionCallbacks::ExecuteExecCommand

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 169 · prototype

```
void FMainFrameActionCallbacks::ExecuteExecCommand(FString Command)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055861)

Комментарий исходника

```
Called when many of the menu items in the main frame context menu are clicked

@param Command	The command to execute
```

<a id="sym-1055906"></a>

## FMainFrameActionCallbacks::OpenSlateApp_ViaModule

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 172 · prototype

```
void FMainFrameActionCallbacks::OpenSlateApp_ViaModule(FName AppName,FName ModuleName)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055862)

Комментарий исходника

```
Opens up the specified slate window by name after loading the module
```

<a id="sym-1055907"></a>

## FMainFrameActionCallbacks::OpenSlateApp

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 175 · prototype

```
void FMainFrameActionCallbacks::OpenSlateApp(FName AppName)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055863)

Комментарий исходника

```
Opens up the specified slate window by name
```

<a id="sym-1055908"></a>

## FMainFrameActionCallbacks::OpenSlateApp_IsChecked

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 178 · prototype

```
bool FMainFrameActionCallbacks::OpenSlateApp_IsChecked(FName AppName)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055864)

Комментарий исходника

```
Checks if a slate window is already open
```

<a id="sym-1055909"></a>

## FMainFrameActionCallbacks::ReportABug

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 181 · prototype

```
void FMainFrameActionCallbacks::ReportABug()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055865)

Комментарий исходника

```
Visits the report a bug page
```

<a id="sym-1055910"></a>

## FMainFrameActionCallbacks::OpenIssueTracker

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 184 · prototype

```
void FMainFrameActionCallbacks::OpenIssueTracker()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055866)

Комментарий исходника

```
Opens the issue tracker page
```

<a id="sym-1055911"></a>

## FMainFrameActionCallbacks::VisitSupportWebSite

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 187 · prototype

```
void FMainFrameActionCallbacks::VisitSupportWebSite()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055868)

Комментарий исходника

```
Visits the UDN support web site
```

<a id="sym-1055912"></a>

## FMainFrameActionCallbacks::VisitEpicGamesDotCom

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 190 · prototype

```
void FMainFrameActionCallbacks::VisitEpicGamesDotCom()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055869)

Комментарий исходника

```
Visits EpicGames.com
```

<a id="sym-1055913"></a>

## FMainFrameActionCallbacks::DocumentationHome

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 193 · prototype

```
void FMainFrameActionCallbacks::DocumentationHome()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055870)

Комментарий исходника

```
Opens the documentation home page
```

<a id="sym-1055914"></a>

## FMainFrameActionCallbacks::BrowseAPIReference

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 196 · prototype

```
void FMainFrameActionCallbacks::BrowseAPIReference()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055872)

Комментарий исходника

```
Opens the API documentation site
```

<a id="sym-1055915"></a>

## FMainFrameActionCallbacks::BrowseCVars

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 199 · prototype

```
void FMainFrameActionCallbacks::BrowseCVars()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055873)

Комментарий исходника

```
Creates an HTML file to browse the console variables and commands
```

<a id="sym-1055916"></a>

## FMainFrameActionCallbacks::VisitCommunityHome

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 202 · prototype

```
void FMainFrameActionCallbacks::VisitCommunityHome()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055874)

Комментарий исходника

```
Visits the home page of the Epic Games Dev Community web site
```

<a id="sym-1055917"></a>

## FMainFrameActionCallbacks::VisitOnlineLearning

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 205 · prototype

```
void FMainFrameActionCallbacks::VisitOnlineLearning()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055871)

Комментарий исходника

```
Visits the Learning Library on the Epic Games Dev Community web site
```

<a id="sym-1055918"></a>

## FMainFrameActionCallbacks::VisitForums

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 208 · prototype

```
void FMainFrameActionCallbacks::VisitForums()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055875)

Комментарий исходника

```
Visits the Unreal Engine community forums
```

<a id="sym-1055919"></a>

## FMainFrameActionCallbacks::VisitSearchForAnswersPage

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 211 · prototype

```
void FMainFrameActionCallbacks::VisitSearchForAnswersPage()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055867)

Комментарий исходника

```
Visits the Q&A section of the Unreal Engine community forums
```

<a id="sym-1055920"></a>

## FMainFrameActionCallbacks::VisitCommunitySnippets

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 214 · prototype

```
void FMainFrameActionCallbacks::VisitCommunitySnippets()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055876)

Комментарий исходника

```
Visits the Snippets Repository on the Epic Games Dev Community web site
```

<a id="sym-1055921"></a>

## FMainFrameActionCallbacks::AboutUnrealEd_Execute

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 216 · prototype

```
void FMainFrameActionCallbacks::AboutUnrealEd_Execute()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055877)

<a id="sym-1055922"></a>

## FMainFrameActionCallbacks::CreditsUnrealEd_Execute

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 218 · prototype

```
void FMainFrameActionCallbacks::CreditsUnrealEd_Execute()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055878)

<a id="sym-1055923"></a>

## FMainFrameActionCallbacks::OpenWidgetReflector_Execute

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 220 · prototype

```
void FMainFrameActionCallbacks::OpenWidgetReflector_Execute()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055879)

<a id="sym-1055924"></a>

## FMainFrameActionCallbacks::CreateProjectBrowserWindow

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 223 · prototype

```
TSharedRef<SWindow> FMainFrameActionCallbacks::CreateProjectBrowserWindow(bool bAllowProjectOpening,bool bAllowProjectCreate)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055880)

Комментарий исходника

```
Return the window used for the Open and New project Browser
```

<a id="sym-1055925"></a>

## FMainFrameActionCallbacks::NewProject

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 226 · prototype

```
void FMainFrameActionCallbacks::NewProject(bool bAllowProjectOpening,bool bAllowProjectCreate)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055837)

Комментарий исходника

```
Opens the new project dialog
```

<a id="sym-1055926"></a>

## FMainFrameActionCallbacks::AddCodeToProject

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 229 · prototype

```
void FMainFrameActionCallbacks::AddCodeToProject()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055838)

Комментарий исходника

```
Adds code to the current project if it does not already have any
```

<a id="sym-1055927"></a>

## FMainFrameActionCallbacks::CanAddCodeToProject

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 232 · prototype

```
bool FMainFrameActionCallbacks::CanAddCodeToProject()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055839)

Комментарий исходника

```
Whether we can add code to the current project
```

<a id="sym-1055928"></a>

## FMainFrameActionCallbacks::IsAddCodeToProjectVisible

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 235 · prototype

```
bool FMainFrameActionCallbacks::IsAddCodeToProjectVisible()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055840)

Комментарий исходника

```
Whether menu to add code to the current project is visible
```

<a id="sym-1055929"></a>

## FMainFrameActionCallbacks::RefreshCodeProject

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 238 · prototype

```
void FMainFrameActionCallbacks::RefreshCodeProject()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055841)

Комментарий исходника

```
Refresh the project in the current IDE
```

<a id="sym-1055930"></a>

## FMainFrameActionCallbacks::CanRefreshCodeProject

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 241 · prototype

```
bool FMainFrameActionCallbacks::CanRefreshCodeProject()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055842)

Комментарий исходника

```
Whether we can refresh the project in the current IDE
```

<a id="sym-1055931"></a>

## FMainFrameActionCallbacks::IsRefreshCodeProjectVisible

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 244 · prototype

```
bool FMainFrameActionCallbacks::IsRefreshCodeProjectVisible()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055843)

Комментарий исходника

```
Whether menu to refresh the project in the current IDE is visible
```

<a id="sym-1055932"></a>

## FMainFrameActionCallbacks::IsCodeProject

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 247 · prototype

```
bool FMainFrameActionCallbacks::IsCodeProject()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055844)

Комментарий исходника

```
Determines whether the project is a code project
```

<a id="sym-1055933"></a>

## FMainFrameActionCallbacks::OpenIDE

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 250 · prototype

```
void FMainFrameActionCallbacks::OpenIDE()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055845)

Комментарий исходника

```
Opens an IDE to edit c++ code
```

<a id="sym-1055934"></a>

## FMainFrameActionCallbacks::CanOpenIDE

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 253 · prototype

```
bool FMainFrameActionCallbacks::CanOpenIDE()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055846)

Комментарий исходника

```
Whether we can open the IDE to edit c++ code
```

<a id="sym-1055935"></a>

## FMainFrameActionCallbacks::IsOpenIDEVisible

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 256 · prototype

```
bool FMainFrameActionCallbacks::IsOpenIDEVisible()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055847)

Комментарий исходника

```
Whether menu to open the IDE to edit c++ code is visible
```

<a id="sym-1055936"></a>

## FMainFrameActionCallbacks::IsCPPAllowed

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 259 · prototype

```
bool FMainFrameActionCallbacks::IsCPPAllowed()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055848)

Комментарий исходника

```
Whether C++ edition/creation is allowed from the editor
```

<a id="sym-1055937"></a>

## FMainFrameActionCallbacks::ZipUpProject

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 262 · prototype

```
void FMainFrameActionCallbacks::ZipUpProject()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055849)

Комментарий исходника

```
Zips up the project
```

<a id="sym-1055938"></a>

## FMainFrameActionCallbacks::OpenCurrentProjectDirectory

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 265 · prototype

```
void FMainFrameActionCallbacks::OpenCurrentProjectDirectory()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055850)

Комментарий исходника

```
Opens up the project directory
```

<a id="sym-1055939"></a>

## FMainFrameActionCallbacks::LocalizeProject

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 268 · prototype

```
void FMainFrameActionCallbacks::LocalizeProject()
```

Комментарий исходника

```
Opens the Project Localization Dashboard
```

<a id="sym-1055940"></a>

## FMainFrameActionCallbacks::SwitchProjectByIndex

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 271 · prototype

```
void FMainFrameActionCallbacks::SwitchProjectByIndex(int32 ProjectIndex)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055851)

Комментарий исходника

```
Restarts the editor and switches projects
```

<a id="sym-1055941"></a>

## FMainFrameActionCallbacks::SwitchProject

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 274 · prototype

```
void FMainFrameActionCallbacks::SwitchProject(const FString & GameOrProjectFileName)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055852)

Комментарий исходника

```
Opens the specified project file or game. Restarts the editor
```

<a id="sym-1055942"></a>

## FMainFrameActionCallbacks::OpenBackupDirectory

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 277 · prototype

```
void FMainFrameActionCallbacks::OpenBackupDirectory(FString BackupFile)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055853)

Комментарий исходника

```
Opens the directory where the backup for preferences is stored.
```

<a id="sym-1055943"></a>

## FMainFrameActionCallbacks::ToggleFullscreen_Execute

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 280 · prototype

```
void FMainFrameActionCallbacks::ToggleFullscreen_Execute()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055854)

Комментарий исходника

```
Toggle the level editor's fullscreen mode
```

<a id="sym-1055944"></a>

## FMainFrameActionCallbacks::FullScreen_IsChecked

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 283 · prototype

```
bool FMainFrameActionCallbacks::FullScreen_IsChecked()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055855)

Комментарий исходника

```
Is the level editor fullscreen?
```

<a id="sym-1055945"></a>

## FMainFrameActionCallbacks::CanSwitchToProject

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 292 · prototype

```
bool FMainFrameActionCallbacks::CanSwitchToProject(int32 InProjectIndex)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055856)

Комментарий исходника

```
Checks if the selected project can be switched to

@param	InProjectIndex  Index from the available projects

@return true if the selected project can be switched to (i.e. it's not the current project)
```

<a id="sym-1055946"></a>

## FMainFrameActionCallbacks::IsSwitchProjectChecked

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 301 · prototype

```
bool FMainFrameActionCallbacks::IsSwitchProjectChecked(int32 InProjectIndex)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055857)

Комментарий исходника

```
Checks which Switch Project sub menu entry should be checked

@param	InProjectIndex  Index from the available projects

@return true if the menu entry should be checked
```

<a id="sym-1055947"></a>

## FMainFrameActionCallbacks::CacheProjectNames

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 304 · prototype

```
void FMainFrameActionCallbacks::CacheProjectNames()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055836)

Комментарий исходника

```
Gathers all available projects the user can switch to from main menu
```

<a id="sym-1055948"></a>

## FMainFrameActionCallbacks::AddMessageLog

Source/Editor/MainFrame/Private/Frame/MainFrameActions.h, строка 321 · prototype

```
void FMainFrameActionCallbacks::AddMessageLog(const FText & Text,const FText & Detail,const FString & TutorialLink,const FString & DocumentationLink)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055881)

Комментарий исходника

```
Adds a message to the message log.

@param Text The main message text.
@param Detail The detailed description.
@param TutorialLink A link to an associated tutorial.
@param DocumentationLink A link to documentation.
```

<a id="sym-1055949"></a>

## FMainFrameHandler::ShowMainFrameWindow

Source/Editor/MainFrame/Private/Frame/MainFrameHandler.cpp, строка 19 · function

```
void FMainFrameHandler::ShowMainFrameWindow(TSharedRef<SWindow> Window,const bool bStartImmersive,const bool bStartPIE) const
```

AST · строки 19–91

```
22 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked< FLevelEditorModule >( TEXT( "LevelEditor" ) );
24 Если ( bStartPIE )
28   Если ( bStartImmersive )
31     Объявляет — const bool bForceGameView = true;
34     Вызывает LevelEditor.GoImmersiveWithActiveLevelViewport( bForceGameView )
37   Вызывает LevelEditor.StartPlayInEditorSession()
38   Вызывает Window->ShowWindow()
40   Объявляет — bool bForceWindowToFront = true;
41   Вызывает Window->BringToFront( bForceWindowToFront )
44   Объявляет — TSharedPtr<IAssetViewport> Viewport = LevelEditor.GetFirstActiveViewport();
45   Вызывает Viewport->RegisterGameViewportIfPIE()
47   Если (!bStartImmersive)
50     Вызывает GEngine->TickDeferredCommands()
52     Если (ShowRestoreAssetsPromptInPIE && ShowRestoreAssetsPromptOnStartup)
55       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->RequestRestorePreviouslyOpenAssets()
59 Иначе
61   Если ( bStartImmersive )
64     Объявляет — const bool bForceGameView = true;
67     Вызывает LevelEditor.GoImmersiveWithActiveLevelViewport( bForceGameView )
71   Вызывает Window->ShowWindow()
73   Если ( bStartImmersive )
76     Объявляет — bool bForceWindowToFront = true;
77     Вызывает Window->BringToFront( bForceWindowToFront )
79   Иначе
82     Вызывает LevelEditor.FocusViewport()
84     Если (ShowRestoreAssetsPromptOnStartup)
87       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->RequestRestorePreviouslyOpenAssets()
```

<a id="sym-1055950"></a>

## FMainFrameHandler::ShutDownEditor

Source/Editor/MainFrame/Private/Frame/MainFrameHandler.cpp, строка 93 · function

```
void FMainFrameHandler::ShutDownEditor()
```

AST · строки 93–183

```
95 Вызывает FEditorDelegates::OnShutdownPostPackagesSaved.Broadcast()
98 Вызывает GUnrealEd->GetPackageAutoSaver().UpdateRestoreFile(false)
100 Вызывает GUnrealEd->GetPackageAutoSaver().ResetAutoSaveTimer()
102 Вызывает GEditor->RequestEndPlayMap()
105 Вызывает GEditor->EndPlayOnLocalPc()
108 Вызывает GEditor->CancelPlayingViaLauncher()
111 Вызывает GEditor->BroadcastEditorClose()
113 Объявляет — TSharedPtr<SWindow> RootWindow = RootWindowPtr.Pin();
116 Объявляет — bool bRenderOffScreen = FSlateApplication::Get().IsRenderingOffScreen();
117 Если (!GUsingNullRHI && !bRenderOffScreen && RootWindow.IsValid())
119   Объявляет — FSlateRect WindowRect = RootWindow->GetNonMaximizedRectInScreen();
121   Если (!RootWindow->HasOSWindowBorder())
125     Объявляет — const FMargin WindowBorder = RootWindow->GetNonMaximizedWindowBorderSize();
126     Обновляет WindowRect.Right операцией -= с WindowBorder.Left + WindowBorder.Right
127     Обновляет WindowRect.Bottom операцией -= с WindowBorder.Top + WindowBorder.Bottom
131   Объявляет — const float DPIScale = FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(WindowRect.Left, WindowRect.Top);
133   Объявляет — FRootWindowLocation RootWindowLocation(FVector2D(WindowRect.Left, WindowRect.Top)/ DPIScale, WindowRect.GetSize() / DPIScale, RootWindow->IsWindowMaximized());
134   Вызывает RootWindowLocation.SaveToIni()
138 Если (MainTabPtr.IsValid())
140   Вызывает MainTabPtr.Pin()->SetOnTabClosed(SDockTab::FOnTabClosedCallback())
143 Если (RootWindow.IsValid())
145   Вызывает RootWindow->SetRequestDestroyWindowOverride(FRequestDestroyWindowOverride())
146   Вызывает RootWindow->RequestDestroyWindow()
150 Вызывает GEditor->SaveConfig()
151 Вызывает GLevelEditorModeTools().SaveConfig()
154 Если (FUnrealEdMisc::Get().IsDeletePreferences())
156   Вызывает IFileManager::Get().Delete(*GEditorPerProjectIni)
160 Если (FApp::HasProjectName())
162   Объявляет — const FString ExistingBaseFilename = FString(FApp::GetProjectName()) + TEXT(".png");
163   Объявляет — const FString ExistingScreenshotFilename = FPaths::Combine(*FPaths::ProjectDir(), *ExistingBaseFilename);
166   Если (!FPaths::FileExists(ExistingScreenshotFilename))
168     Объявляет — const FString ScreenShotFilename = FPaths::Combine(*FPaths::ProjectSavedDir(), TEXT("AutoScreenshot.png"));
169     Объявляет — FViewport* Viewport = GEditor->GetActiveViewport();
170     Если (Viewport)
172       Вызывает UThumbnailManager::CaptureProjectThumbnail(Viewport, ScreenShotFilename, false)
182 Вызывает GEngine->DeferredCommands.Add(TEXT("QUIT_EDITOR"))
```

<a id="sym-1055951"></a>

## FMainFrameHandler::EnableTabClosedDelegate

Source/Editor/MainFrame/Private/Frame/MainFrameHandler.cpp, строка 185 · function

```
void FMainFrameHandler::EnableTabClosedDelegate()
```

AST · строки 185–192

```
187 Если (MainTabPtr.IsValid())
189   Вызывает MainTabPtr.Pin()->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateRaw(this, &FMainFrameHandler::ShutDownEditor))
190   Вызывает MainTabPtr.Pin()->SetCanCloseTab(SDockTab::FCanCloseTab::CreateRaw(this, &FMainFrameHandler::CanCloseTab))
```

<a id="sym-1055952"></a>

## FMainFrameHandler::DisableTabClosedDelegate

Source/Editor/MainFrame/Private/Frame/MainFrameHandler.cpp, строка 194 · function

```
void FMainFrameHandler::DisableTabClosedDelegate()
```

AST · строки 194–201

```
196 Если (MainTabPtr.IsValid())
198   Вызывает MainTabPtr.Pin()->SetOnTabClosed(SDockTab::FOnTabClosedCallback())
199   Вызывает MainTabPtr.Pin()->SetCanCloseTab(SDockTab::FCanCloseTab())
```

<a id="sym-1055953"></a>

## StaticGetApplicationTitle

Source/Editor/MainFrame/Private/Frame/MainFrameHandler.h, строка 30 · prototype

```
const FText StaticGetApplicationTitle(const bool bIncludeGameName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1055954"></a>

## FMainFrameHandler::ShutDownEditor

Source/Editor/MainFrame/Private/Frame/MainFrameHandler.h, строка 42 · function

```
void FMainFrameHandler::ShutDownEditor(TSharedRef<SDockTab> TabBeingClosed)
```

Передаёт управление ShutDownEditor без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает ShutDownEditor()
```

<a id="sym-1055955"></a>

## FMainFrameHandler::ShutDownEditor

Source/Editor/MainFrame/Private/Frame/MainFrameHandler.h, строка 50 · prototype

```
void FMainFrameHandler::ShutDownEditor()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055950)

Комментарий исходника

```
Shuts down the Editor.
```

<a id="sym-1055956"></a>

## FMainFrameHandler::CanCloseTab

Source/Editor/MainFrame/Private/Frame/MainFrameHandler.h, строка 57 · function

```
bool FMainFrameHandler::CanCloseTab()
```

AST · строки 57–65

```
59 Если ( IsEngineExitRequested() )
61   Вызывает UE_LOGF(LogMainFrame, Warning, "MainFrame: Shutdown already in progress when CanCloseTab was queried, approve tab for closure.")
62   Возвращает true
64 Возвращает CanCloseEditor()
```

<a id="sym-1055957"></a>

## FMainFrameHandler::CanCloseEditor

Source/Editor/MainFrame/Private/Frame/MainFrameHandler.h, строка 72 · function

```
bool FMainFrameHandler::CanCloseEditor()
```

AST · строки 72–191

```
75 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
76 Если (MainFrameModule.IsRecreatingDefaultMainFrame())
78   Возвращает false
81 Если ( FSlateApplication::IsInitialized() && !FSlateApplication::Get().IsNormalExecution())
89   Вызывает FSlateApplication::Get().LeaveDebuggingMode()
92   Вызывает GEngine->DeferredCommands.AddUnique( TEXT("CLOSE_SLATE_MAINFRAME") )
95   Возвращает false
97 Иначе
97   Если (UE::IsSavingPackage() || IsGarbageCollecting() || IsLoading() || GIsSlowTask)
105     Вызывает GEngine->DeferredCommands.AddUnique( TEXT("CLOSE_SLATE_MAINFRAME") )
108     Возвращает false
110   Иначе
114     Если (UInterchangeManager::GetInterchangeManager().WarnIfInterchangeIsActive())
114       Возвращает false
117     Если (FApp::IsUnattended())
119       Возвращает true
123     Если (GUnrealEd->WarnIfLightingBuildIsCurrentlyRunning())
123       Возвращает false
126     Объявляет — bool bOkToExit = FSlateApplication::IsInitialized() ? !FSlateApplication::Get().GetActiveModalWindow().IsValid() : true;
129     Если ( GLevelEditorModeTools().IsModeActive( FBuiltinEditorModes::EM_Level ) || GLevelEditorModeTools().IsModeActive( FBuiltinEditorModes::EM_StreamingLevel) )
132       Вызывает GLevelEditorModeTools().DeactivateMode(FBuiltinEditorModes::EM_Level)
133       Вызывает GLevelEditorModeTools().DeactivateMode(FBuiltinEditorModes::EM_StreamingLevel)
134       Записывает в bOkToExit значение false
140     Объявляет — TSet< TSharedRef<SDockTab> > TabsToIgnore;
141     Если ( MainTabPtr.IsValid() )
143       Вызывает TabsToIgnore.Add( MainTabPtr.Pin().ToSharedRef() )
146     Записывает в bOkToExit значение bOkToExit && FGlobalTabmanager::Get()->CanCloseManager(TabsToIgnore)
150     Записывает в bOkToExit значение bOkToExit && MainFrameModule.ExecuteCanCloseEditorDelegates()
153     Если ( FApp::HasProjectName() && !GIsDemoMode && !MainFrameModule.IsRecreatingDefaultMainFrame())
156       Объявляет — bool bHadPackagesToSave = false;
158       Объявляет — const bool bPromptUserToSave = true;
159       Объявляет — const bool bSaveMapPackages = true;
160       Объявляет — const bool bSaveContentPackages = true;
161       Объявляет — const bool bFastSave = false;
162       Объявляет — const bool bNotifyNoPackagesSaved = false;
163       Объявляет — const bool bCanBeDeclined = true;
164       Записывает в bOkToExit значение bOkToExit && FEditorFileUtils::SaveDirtyPackages(bPromptUserToSave, bSaveMapPackages, bSaveContentPackages, bFastSave, bNotifyNoPackagesSaved, bCanBeDeclined, &bHadPackagesToSave)
168       Объявляет — const bool bPromptedForExit = bHadPackagesToSave || !FUnrealEdMisc::Get().GetPendingProjectName().IsEmpty();
169       Если ( !bOkToExit && !bPromptedForExit )
171         Вызывает FUnrealEdMisc::Get().ClearPendingProjectName()
172         Вызывает FGlobalTabmanager::Get()->SetCanSavePersistentLayouts(true)
173         Вызывает FUnrealEdMisc::Get().ForceDeletePreferences(false)
174         Вызывает FUnrealEdMisc::Get().ClearConfigRestoreFilenames()
176       Иначе
176         Если (bOkToExit && !bPromptedForExit && GetDefault<UEditorPerProjectUserSettings>()->bConfirmEditorClose)
178           Объявляет — const EAppReturnType::Type Response = FMessageDialog::Open( EAppMsgCategory::Info, EAppMsgType::YesNo, LOCTEXT("ConfirmClose", "Are you sure you want to close the Unreal Editor?"), LOCTEXT("ConfirmCloseTitle", "Close Editor") );
185           Записывает в bOkToExit значение (Response == EAppReturnType::Yes)
189     Возвращает bOkToExit
```

<a id="sym-1055958"></a>

## FMainFrameHandler::CloseRootWindowOverride

Source/Editor/MainFrame/Private/Frame/MainFrameHandler.h, строка 193 · function

```
void FMainFrameHandler::CloseRootWindowOverride(const TSharedRef<SWindow> & WindowBeingClosed)
```

AST · строки 193–207

```
197 Объявляет — TSharedRef<FGlobalTabmanager> GlobalTabManager = FGlobalTabmanager::Get();
198 Если (GlobalTabManager->CanSavePersistentLayouts())
200   Вызывает GlobalTabManager->SaveAllVisualState()
203 Если (CanCloseEditor())
205   Вызывает ShutDownEditor()
```

<a id="sym-1055959"></a>

## FMainFrameHandler::OnMainFrameGenerated

Source/Editor/MainFrame/Private/Frame/MainFrameHandler.h, строка 213 · function

```
void FMainFrameHandler::OnMainFrameGenerated(const TSharedPtr<SDockTab> & MainTab,const TSharedRef<SWindow> & InRootWindow)
```

AST · строки 213–236

```
215 Объявляет — TSharedRef<FGlobalTabmanager> GlobalTabManager = FGlobalTabmanager::Get();
217 Если (MainTab.IsValid())
219   Вызывает GlobalTabManager->SetMainTab(MainTab.ToSharedRef())
223 Вызывает GlobalTabManager->SetOnPersistLayout(FTabManager::FOnPersistLayout::CreateRaw(this, &FMainFrameHandler::HandleTabManagerPersistLayout))
225 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
227 Объявляет — const bool bIncludeGameName = true;
228 Вызывает GlobalTabManager->SetApplicationTitle( MainFrameModule.GetApplicationTitle( bIncludeGameName ) )
230 Вызывает InRootWindow->SetRequestDestroyWindowOverride( FRequestDestroyWindowOverride::CreateRaw( this, &FMainFrameHandler::CloseRootWindowOverride ) )
232 Записывает в MainTabPtr значение MainTab
233 Записывает в RootWindowPtr значение InRootWindow
235 Вызывает EnableTabClosedDelegate()
```

<a id="sym-1055960"></a>

## FMainFrameHandler::ShowMainFrameWindow

Source/Editor/MainFrame/Private/Frame/MainFrameHandler.h, строка 244 · prototype

```
void FMainFrameHandler::ShowMainFrameWindow(TSharedRef<SWindow> Window,const bool bStartImmersive,const bool bStartPIE) const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055949)

Комментарий исходника

```
Shows the main frame window.  Call this after you've setup initial layouts to reveal the window 

@param bStartImmersive True to force a main frame viewport into immersive mode
@param bStartPIE True to start a PIE session right away
```

<a id="sym-1055961"></a>

## FMainFrameHandler::GetParentWindow

Source/Editor/MainFrame/Private/Frame/MainFrameHandler.h, строка 247 · function

```
TSharedPtr<SWindow> FMainFrameHandler::GetParentWindow() const
```

Возвращает результат RootWindowPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает RootWindowPtr.Pin()
```

<a id="sym-1055962"></a>

## FMainFrameHandler::SetMainTab

Source/Editor/MainFrame/Private/Frame/MainFrameHandler.h, строка 253 · function

```
void FMainFrameHandler::SetMainTab(const TSharedRef<SDockTab> & MainTab)
```

Выполняет присваивание MainTabPtr из MainTab. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 253–256

```
255 Записывает в MainTabPtr значение MainTab
```

<a id="sym-1055963"></a>

## FMainFrameHandler::EnableTabClosedDelegate

Source/Editor/MainFrame/Private/Frame/MainFrameHandler.h, строка 259 · prototype

```
void FMainFrameHandler::EnableTabClosedDelegate()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055951)

Комментарий исходника

```
Enables the delegate responsible for shutting down the editor when the main tab is closed
```

<a id="sym-1055964"></a>

## FMainFrameHandler::DisableTabClosedDelegate

Source/Editor/MainFrame/Private/Frame/MainFrameHandler.h, строка 262 · prototype

```
void FMainFrameHandler::DisableTabClosedDelegate()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055952)

Комментарий исходника

```
Disables the delegate responsible for shutting down the editor when the main tab is closed
```

<a id="sym-1055965"></a>

## FMainFrameHandler::HandleTabManagerPersistLayout

Source/Editor/MainFrame/Private/Frame/MainFrameHandler.h, строка 267 · function

```
void FMainFrameHandler::HandleTabManagerPersistLayout(const TSharedRef<FTabManager::FLayout> & LayoutToSave)
```

Передаёт управление FLayoutSaveRestore::SaveToConfig с аргументами GEditorLayoutIni, LayoutToSave. Сам вызов записан как отдельная инструкция.

AST · строки 267–270

```
269 Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, LayoutToSave)
```

<a id="sym-1055966"></a>

## FRootWindowLocation::FRootWindowLocation

Source/Editor/MainFrame/Private/Frame/RootWindowLocation.h, строка 36 · function

```
FRootWindowLocation::FRootWindowLocation()
```

AST · строки 36–41

```
37 Инициализирует — : WindowSize( VectorFromSettings(TEXT("WindowSize"), FVector2D(1280,720)) ) , InitiallyMaximized( BoolFromSettings(TEXT("InitiallyMaximized"), true) )
40 Записывает в ScreenPosition значение VectorFromSettings(TEXT("ScreenPosition"), GetCenteredScreenPosition() )
```

<a id="sym-1055967"></a>

## FRootWindowLocation::FRootWindowLocation

Source/Editor/MainFrame/Private/Frame/RootWindowLocation.h, строка 46 · function

```
FRootWindowLocation::FRootWindowLocation(FVector2D InWindowSize,bool InInitiallyMaximized)
```

AST · строки 46–51

```
47 Инициализирует — : WindowSize(InWindowSize) , InitiallyMaximized(InInitiallyMaximized)
50 Записывает в ScreenPosition значение GetCenteredScreenPosition()
```

<a id="sym-1055968"></a>

## FRootWindowLocation::FRootWindowLocation

Source/Editor/MainFrame/Private/Frame/RootWindowLocation.h, строка 56 · function

```
FRootWindowLocation::FRootWindowLocation(FVector2D InScreenPosition,FVector2D InWindowSize,bool InInitiallyMaximized)
```

AST · строки 56–60

```
57 Инициализирует — : ScreenPosition( InScreenPosition ) , WindowSize( InWindowSize ) , InitiallyMaximized( InInitiallyMaximized )
60 Пустое тело функции.
```

<a id="sym-1055969"></a>

## FRootWindowLocation::GetCenteredScreenPosition

Source/Editor/MainFrame/Private/Frame/RootWindowLocation.h, строка 68 · function

```
FVector2D FRootWindowLocation::GetCenteredScreenPosition() const
```

AST · строки 68–77

```
71 Объявляет — FDisplayMetrics DisplayMetrics;
72 Вызывает FSlateApplication::Get().GetCachedDisplayMetrics(DisplayMetrics)
73 Объявляет — const FVector2D DisplayTopLeft(DisplayMetrics.PrimaryDisplayWorkAreaRect.Left, DisplayMetrics.PrimaryDisplayWorkAreaRect.Top);
74 Объявляет — const FVector2D DisplaySize(DisplayMetrics.PrimaryDisplayWorkAreaRect.Right - DisplayMetrics.PrimaryDisplayWorkAreaRect.Left, DisplayMetrics.PrimaryDisplayWorkAreaRect.Bottom - DisplayMetrics.PrimaryDisplayWorkAreaRect.Top);
76 Возвращает DisplayTopLeft + (DisplaySize - WindowSize) * 0.5f
```

<a id="sym-1055970"></a>

## FRootWindowLocation::SaveToIni

Source/Editor/MainFrame/Private/Frame/RootWindowLocation.h, строка 82 · function

```
void FRootWindowLocation::SaveToIni()
```

AST · строки 82–87

```
84 Вызывает GConfig->SetString( TEXT("RootWindow"), TEXT("ScreenPosition"), *ScreenPosition.ToString(), GEditorPerProjectIni )
85 Вызывает GConfig->SetString( TEXT("RootWindow"), TEXT("WindowSize"), *WindowSize.ToString(), GEditorPerProjectIni )
86 Вызывает GConfig->SetBool( TEXT("RootWindow"), TEXT("InitiallyMaximized"), InitiallyMaximized, GEditorPerProjectIni )
```

<a id="sym-1055971"></a>

## FRootWindowLocation::VectorFromSettings

Source/Editor/MainFrame/Private/Frame/RootWindowLocation.h, строка 92 · function

```
FVector2D FRootWindowLocation::VectorFromSettings(const TCHAR * SettingName,FVector2D DefaultValue)
```

AST · строки 92–105

```
94 Объявляет — FVector2D ReturnValue = DefaultValue;
95 Объявляет — FString ValueAsString;
96 Если ( GConfig->GetString(TEXT("RootWindow"), SettingName, ValueAsString, GEditorPerProjectIni) && ReturnValue.InitFromString(ValueAsString) )
99   Возвращает ReturnValue
101 Иначе
103   Возвращает DefaultValue
```

<a id="sym-1055972"></a>

## FRootWindowLocation::BoolFromSettings

Source/Editor/MainFrame/Private/Frame/RootWindowLocation.h, строка 107 · function

```
bool FRootWindowLocation::BoolFromSettings(const TCHAR * SettingName,bool DefaultValue)
```

AST · строки 107–118

```
109 Объявляет — bool ReturnValue;
110 Если ( GConfig->GetBool(TEXT("RootWindow"), SettingName, ReturnValue, GEditorPerProjectIni) )
112   Возвращает ReturnValue
114 Иначе
116   Возвращает DefaultValue
```

<a id="sym-1055973"></a>

## FHomeScreenInteractionAnalyticsUtils::RegisterInteractionUserAnalytics

Source/Editor/MainFrame/Private/HomeScreen/HomeScreenAnalyticsUtils.cpp, строка 6 · function

```
void FHomeScreenInteractionAnalyticsUtils::RegisterInteractionUserAnalytics(FHomeScreenInteractionAnalyticsParam InParam)
```

AST · строки 6–36

```
8 Если (FEngineAnalytics::IsAvailable())
10   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
13   Объявляет — static const UEnum* InteractionTypeEnum = StaticEnum<EHomeScreenInteractionType>();
14   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("InteractionType"), InteractionTypeEnum->GetNameByValue((int64)InParam.InteractionType)))
17   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("HasProjectsOnMachine"), InParam.bHasProjectsOnMachine))
20   Объявляет — static const UEnum* MainSectionEnum = StaticEnum<EMainSectionMenu>();
21   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("ActiveSection"), MainSectionEnum->GetNameByValue((int64)InParam.ActiveSection)))
24   Объявляет — static const UEnum* LoadAtStartupEnum = StaticEnum<EAutoLoadProject>();
25   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("LoadAtStartup"), LoadAtStartupEnum->GetNameByValue((int64)InParam.LoadAtStartup)))
28   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("DestinationURL"), InParam.DestinationURL))
31   Объявляет — static const UEnum* HomeScreenElementEnum = StaticEnum<EHomeScreenElement>();
32   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("InteractedElement"), HomeScreenElementEnum->GetNameByValue((int64)InParam.HomeScreenElement)))
34   Вызывает FEngineAnalytics::GetProvider().RecordEvent("Editor.HomeScreen.Interaction", EventAttributes)
```

<a id="sym-1055974"></a>

## FHomeScreenInteractionAnalyticsParam::FHomeScreenInteractionAnalyticsParam

Source/Editor/MainFrame/Private/HomeScreen/HomeScreenAnalyticsUtils.h, строка 33 · function

```
FHomeScreenInteractionAnalyticsParam::FHomeScreenInteractionAnalyticsParam()
```

AST · строки 33–40

```
34 Инициализирует — : InteractionType(EHomeScreenInteractionType::None) , bHasProjectsOnMachine(true) , ActiveSection(EMainSectionMenu::None) , LoadAtStartup(EAutoLoadProject::MAX) , DestinationURL(TEXT("None")) , HomeScreenElement(EHomeScreenElement::None)
40 Пустое тело функции.
```

<a id="sym-1055975"></a>

## FHomeScreenInteractionAnalyticsUtils::RegisterInteractionUserAnalytics

Source/Editor/MainFrame/Private/HomeScreen/HomeScreenAnalyticsUtils.h, строка 66 · prototype

```
void FHomeScreenInteractionAnalyticsUtils::RegisterInteractionUserAnalytics(FHomeScreenInteractionAnalyticsParam InParam)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055973)

Комментарий исходника

```
Register a new HomeScreen analytics event based on the given parameters
```

<a id="sym-1055976"></a>

## UHomeScreenSettings::UHomeScreenSettings

Source/Editor/MainFrame/Private/HomeScreen/HomeScreenSettings.cpp, строка 7 · function

```
UHomeScreenSettings::UHomeScreenSettings()
```

AST · строки 7–12

```
9 Объявляет — FOnSetLoadAtStartup OnSetLoadAtStartup = FOnSetLoadAtStartup::CreateUObject(this, &UHomeScreenSettings::SetLoadAtStartupChanged);
10 Объявляет — FOnGetLoadAtStartup OnGetLoadAtStartup = FOnGetLoadAtStartup::CreateUObject(this, &UHomeScreenSettings::GetLoadAtStartupChanged);
11 Записывает в HomeScreenLoadAtStartupSetting значение FHomeScreenLoadAtStartupSetting(OnSetLoadAtStartup, OnGetLoadAtStartup)
```

<a id="sym-1055977"></a>

## UHomeScreenSettings::PostEditChangeProperty

Source/Editor/MainFrame/Private/HomeScreen/HomeScreenSettings.cpp, строка 14 · function

```
void UHomeScreenSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST с фрагментами · строки 14–38

```
16 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
17 Объявляет — FName NAME_LoadAtStartup = GET_MEMBER_NAME_CHECKED(UHomeScreenSettings, LoadAtStartup);
19 Если (PropertyChangedEvent.Property)
21   Если (PropertyChangedEvent.Property->GetFName() == NAME_LoadAtStartup)
23     Объявляет — UEditorSettings *Settings = GetMutableDefault<UEditorSettings>();
25     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Settings->bLoadTheMostRecentlyLoadedProjectAtStartup = LoadAtStartup == EAutoLoadProject::LastProject;
27     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FProperty* AutoloadProjectProperty = FindFProperty<FProperty>(Settings->GetClass(), "bLoadTheMostRecentlyLoadedProjectAtStartup");
30     Если (AutoloadProjectProperty != nullptr)
32       Объявляет — FPropertyChangedEvent PropertyUpdateStruct(AutoloadProjectProperty);
33       Вызывает Settings->PostEditChangeProperty(PropertyUpdateStruct)
```

<a id="sym-1055978"></a>

## UHomeScreenSettings::PostInitProperties

Source/Editor/MainFrame/Private/HomeScreen/HomeScreenSettings.cpp, строка 40 · function

```
void UHomeScreenSettings::PostInitProperties()
```

AST · строки 40–47

```
42 Вызывает Super::PostInitProperties()
43 Если (UEditorSettings *Settings = GetMutableDefault<UEditorSettings>())
45   Вызывает Settings->OnMostRecentProjectSettingChanged().AddUObject(this, &UHomeScreenSettings::OnMostRecentProjectEditorSettingChanged)
```

<a id="sym-1055979"></a>

## UHomeScreenSettings::GetLoadAtStartupSetting

Source/Editor/MainFrame/Private/HomeScreen/HomeScreenSettings.cpp, строка 49 · function

```
FHomeScreenLoadAtStartupSetting & UHomeScreenSettings::GetLoadAtStartupSetting()
```

Границы Ctags · строки 49–52

```
51 Возвращает HomeScreenLoadAtStartupSetting
```

<a id="sym-1055980"></a>

## UHomeScreenSettings::OnMostRecentProjectEditorSettingChanged

Source/Editor/MainFrame/Private/HomeScreen/HomeScreenSettings.cpp, строка 54 · function

```
void UHomeScreenSettings::OnMostRecentProjectEditorSettingChanged(bool bInAutoLoad)
```

AST с фрагментами · строки 54–64

```
56 Записывает в LoadAtStartup значение bInAutoLoad ? EAutoLoadProject::LastProject : EAutoLoadProject::HomeScreen
59 Вызывает HomeScreenLoadAtStartupSetting.OnLoadAtStartupChanged().Broadcast(LoadAtStartup)
61 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OnLoadAtStartupChanged().Broadcast(LoadAtStartup);
63 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1055981"></a>

## UHomeScreenSettings::SetLoadAtStartupChanged

Source/Editor/MainFrame/Private/HomeScreen/HomeScreenSettings.cpp, строка 66 · function

```
void UHomeScreenSettings::SetLoadAtStartupChanged(bool bInAutoLoad)
```

AST · строки 66–84

```
68 Объявляет — EAutoLoadProject NewValue = bInAutoLoad ? EAutoLoadProject::LastProject : EAutoLoadProject::HomeScreen;
70 Если (LoadAtStartup == NewValue)
72   Завершает вызов без значения
75 Записывает в LoadAtStartup значение NewValue
78 Объявляет — FProperty* LoadAtStartupProperty = FindFProperty<FProperty>(GetClass(), "LoadAtStartup");
79 Если (LoadAtStartupProperty != NULL)
81   Объявляет — FPropertyChangedEvent PropertyUpdateStruct(LoadAtStartupProperty);
82   Вызывает PostEditChangeProperty(PropertyUpdateStruct)
```

<a id="sym-1055982"></a>

## UHomeScreenSettings::GetLoadAtStartupChanged

Source/Editor/MainFrame/Private/HomeScreen/HomeScreenSettings.cpp, строка 86 · function

```
bool UHomeScreenSettings::GetLoadAtStartupChanged() const
```

Результат определяет оператор == для левого операнда LoadAtStartup и правого операнда EAutoLoadProject::LastProject.

AST · строки 86–89

```
88 Возвращает LoadAtStartup == EAutoLoadProject::LastProject
```

<a id="sym-1055983"></a>

## UHomeScreenWeb::NavigateTo

Source/Editor/MainFrame/Private/HomeScreen/HomeScreenWeb.cpp, строка 9 · function

```
void UHomeScreenWeb::NavigateTo(EMainSectionMenu InSectionToNavigate)
```

AST · строки 9–14

```
11 Записывает в SectionToNavigate значение InSectionToNavigate
13 Вызывает OnNavigationChangedDelegate.Broadcast(InSectionToNavigate)
```

<a id="sym-1055984"></a>

## UHomeScreenWeb::OpenGettingStartedProject

Source/Editor/MainFrame/Private/HomeScreen/HomeScreenWeb.cpp, строка 16 · function

```
void UHomeScreenWeb::OpenGettingStartedProject()
```

Передаёт управление OnTutorialProjectRequestedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает OnTutorialProjectRequestedDelegate.Broadcast()
```

<a id="sym-1055985"></a>

## UHomeScreenWeb::OpenWebPage

Source/Editor/MainFrame/Private/HomeScreen/HomeScreenWeb.cpp, строка 21 · function

```
void UHomeScreenWeb::OpenWebPage(const FString & InURL) const
```

AST · строки 21–36

```
23 Объявляет — const FString ValidURLRegex = TEXT("^https?://");
24 Объявляет — const FRegexPattern URLPattern(ValidURLRegex, ERegexPatternFlags::CaseInsensitive);
25 Объявляет — FRegexMatcher URLMatcher(URLPattern, InURL);
27 Если (URLMatcher.FindNext())
29   Вызывает OnOpenLinkDelegate.Broadcast(InURL)
31 Иначе
33   Объявляет — const FText ErrorText = FText::Format(LOCTEXT("LaunchingURLNotValid", "URL is not valid:\n {0}"), FText::FromString(InURL));
34   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorText)
```

<a id="sym-1055986"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/MainFrame/Private/HomeScreen/HomeScreenWeb.h, строка 8 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnNavigationChanged,const EMainSectionMenu)
```

Явное объявление · строки 8–8

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNavigationChanged,const EMainSectionMenu). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1055987"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Editor/MainFrame/Private/HomeScreen/HomeScreenWeb.h, строка 9 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnGettingStartedProjectRequested)
```

Явное объявление · строки 9–9

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGettingStartedProjectRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1055988"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/MainFrame/Private/HomeScreen/HomeScreenWeb.h, строка 10 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnOpenLink,FString)
```

Явное объявление · строки 10–10

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOpenLink,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1055989"></a>

## UHomeScreenWeb::NavigateTo

Source/Editor/MainFrame/Private/HomeScreen/HomeScreenWeb.h, строка 19 · prototype

```
void UHomeScreenWeb::NavigateTo(EMainSectionMenu InSectionToNavigate)
```

[Разбор связанной реализации](symbols-1056.md#sym-1055983)

<a id="sym-1055990"></a>

## UHomeScreenWeb::OnNavigationChanged

Source/Editor/MainFrame/Private/HomeScreen/HomeScreenWeb.h, строка 20 · function

```
FOnNavigationChanged & UHomeScreenWeb::OnNavigationChanged()
```

Границы Ctags · строки 20–20

```
20 Возвращает OnNavigationChangedDelegate
```

<a id="sym-1055991"></a>

## UHomeScreenWeb::OpenGettingStartedProject

Source/Editor/MainFrame/Private/HomeScreen/HomeScreenWeb.h, строка 23 · prototype

```
void UHomeScreenWeb::OpenGettingStartedProject()
```

[Разбор связанной реализации](symbols-1056.md#sym-1055984)

<a id="sym-1055992"></a>

## UHomeScreenWeb::OnTutorialProjectRequested

Source/Editor/MainFrame/Private/HomeScreen/HomeScreenWeb.h, строка 24 · function

```
FOnGettingStartedProjectRequested & UHomeScreenWeb::OnTutorialProjectRequested()
```

Границы Ctags · строки 24–24

```
24 Возвращает OnTutorialProjectRequestedDelegate
```

<a id="sym-1055993"></a>

## UHomeScreenWeb::OpenWebPage

Source/Editor/MainFrame/Private/HomeScreen/HomeScreenWeb.h, строка 27 · prototype

```
void UHomeScreenWeb::OpenWebPage(const FString & InURL) const
```

[Разбор связанной реализации](symbols-1056.md#sym-1055985)

<a id="sym-1055994"></a>

## UHomeScreenWeb::OnOpenLink

Source/Editor/MainFrame/Private/HomeScreen/HomeScreenWeb.h, строка 28 · function

```
FOnOpenLink & UHomeScreenWeb::OnOpenLink()
```

Границы Ctags · строки 28–28

```
28 Возвращает OnOpenLinkDelegate
```

<a id="sym-1055995"></a>

## SHomeScreen::~SHomeScreen

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 48 · function

```
SHomeScreen::~SHomeScreen()
```

AST · строки 48–71

```
50 Вызывает StopInternetConnectionTickCheck()
52 Если (WebObject.IsValid())
54   Вызывает WebObject->OnNavigationChanged().RemoveAll(this)
55   Вызывает WebObject->OnTutorialProjectRequested().RemoveAll(this)
56   Вызывает WebObject->OnOpenLink().RemoveAll(this)
59 Если (HttpRetryRequest.IsValid())
61   Вызывает HttpRetryRequest->OnProcessRequestComplete().Unbind()
62   Вызывает HttpRetryRequest.Reset()
65 Вызывает FGlobalTabmanager::Get()->OnTabForegrounded_Unsubscribe(OnTabForegroundedHandle)
67 Вызывает HttpRetryManager.Reset()
70 Вызывает RegisterOnDestructedAnalyticEvent()
```

<a id="sym-1055996"></a>

## SHomeScreen::Construct

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 73 · function

```
void SHomeScreen::Construct(const FArguments & InArgs)
```

AST · строки 73–566

```
75 Записывает в SectionLinks значение InArgs._SectionLinks
76 Записывает в OnGetStartupSettingDelegate значение InArgs._OnGetStartupSetting
78 Записывает в HttpRetryManager значение MakeShared<FHttpRetrySystem::FManager>( FHttpRetrySystem::FRetryLimitCountSetting(3), FHttpRetrySystem::FRetryTimeoutRelativeSecondsSetting(3))
82 Записывает в OnTabForegroundedHandle значение FGlobalTabmanager::Get()->OnTabForegrounded_Subscribe(FOnActiveTabChanged::FDelegate::CreateSP(this, &SHomeScreen::OnTabForegrounded))
85 Вызывает StartInternetConnectionTickCheck()
87 Записывает в AutoLoadProjectComboBoxSelection значение EAutoLoadProject::HomeScreen
88 Если (OnGetStartupSettingDelegate.IsBound())
90   Объявляет — FHomeScreenLoadAtStartupSetting& LoadAtStartupSetting = OnGetStartupSettingDelegate.Execute();
91   Вызывает LoadAtStartupSetting.OnLoadAtStartupChanged().AddSP(this, &SHomeScreen::OnLoadAtStartupSettingChanged)
92   Записывает в AutoLoadProjectComboBoxSelection значение LoadAtStartupSetting.GetOnLoadAtStartup() ? EAutoLoadProject::LastProject : EAutoLoadProject::HomeScreen
95 Записывает в bHasProjectsOnMachine значение InArgs._AlwaysShowRecentList || HasAlreadyLatestEngineProject()
96 Записывает в MainHomeSelection значение bHasProjectsOnMachine ? EMainSectionMenu::Home : EMainSectionMenu::GettingStarted
99 Если (!SectionLinks.Contains(MainHomeSelection))
101   Записывает в MainHomeSelection значение EMainSectionMenu::None
105 Объявляет — constexpr float SectionButtonCheckBoxHeight = 28.f;
108 Вызывает CreateMainSectionCheckBox(HomeCheckBox, EMainSectionMenu::Home, LOCTEXT("ProjectHomeHome", "Home"), FAppStyle::GetBrush("HomeScreen.Home"))
109 Вызывает CreateMainSectionCheckBox(NewsCheckBox, EMainSectionMenu::News, LOCTEXT("ProjectHomeNews", "News"), FAppStyle::GetBrush("HomeScreen.News"))
110 Вызывает CreateMainSectionCheckBox(GettingStartedCheckBox, EMainSectionMenu::GettingStarted, LOCTEXT("ProjectHomeGettingStarted", "Getting Started"), FAppStyle::GetBrush("HomeScreen.Rocket"))
111 Вызывает CreateMainSectionCheckBox(SampleProjectsCheckBox, EMainSectionMenu::SampleProjects, LOCTEXT("ProjectHomeSampleProjects", "Sample Projects"), FAppStyle::GetBrush("HomeScreen.Archive"))
114 Объявляет — TSharedPtr<SButton> FacebookButton;
115 Объявляет — TSharedPtr<SButton> TwitterButton;
116 Объявляет — TSharedPtr<SButton> YouTubeButton;
117 Объявляет — TSharedPtr<SButton> TwitchButton;
118 Объявляет — TSharedPtr<SButton> InstagramButton;
120 Вызывает CreateSocialMediaButtons(FacebookButton, TEXT("https://www.facebook.com/unrealengine"), FAppStyle::GetBrush("SocialMedia.Facebook"))
121 Вызывает CreateSocialMediaButtons(TwitterButton, TEXT("https://twitter.com/unrealengine"), FAppStyle::GetBrush("SocialMedia.Twitter"))
122 Вызывает CreateSocialMediaButtons(YouTubeButton, TEXT("https://www.youtube.com/c/unrealengine"), FAppStyle::GetBrush("SocialMedia.YouTube"))
123 Вызывает CreateSocialMediaButtons(TwitchButton, TEXT("https://www.twitch.tv/unrealengine"), FAppStyle::GetBrush("SocialMedia.Twitch"))
124 Вызывает CreateSocialMediaButtons(InstagramButton, TEXT("https://www.instagram.com/unrealengine/"), FAppStyle::GetBrush("SocialMedia.Instagram"))
127 Вызывает SAssignNew(WebBrowserContainer, SBox)
129 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(COLOR("#101014FF")) .Padding(0.f) [ SNew(SHorizontalBox) // New Project Section + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(8.f) [ // Title Icon SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(0.f, 32.f) [ SNew(SImage) .Image(InArgs._UnrealLogoBrush) ] // Create and MyFolder Buttons + SVerticalBox::Slot() .AutoHeight() .MinHeight(SectionButtonCheckBoxHeight) .MaxHeight(SectionButtonCheckBoxHeight) .Padding(8.f, 0.f, 8.f, 8.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HomeScreen.CreateNewProjectButton") .OnClicked(this, &SHomeScreen::OnCreateProjectDialog, /** bInAllowProjectOpening */false, /** bInAllowProjectCreation */true) .HAlign(HAlign_Center) .ContentPadding(0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 8.f, 0.f) [ SNew(SImage) .Image(FAppStyle::GetBrush("HomeScreen.PlusCircle")) .ColorAndOpacity(FStyleColors::Black) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("HomeScreen.Font.NewAndCreateButton")) .Text(LOCTEXT("ProjectHomeCreateNewProject", "New Project")) ] ] ] + SVerticalBox::Slot() .AutoHeight() .MinHeight(SectionButtonCheckBoxHeight) .MaxHeight(SectionButtonCheckBoxHeight) .Padding(8.f, 0.f, 8.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HomeScreen.MyFolderButton") .OnClicked(this, &SHomeScreen::OnCreateProjectDialog, /** bInAllowProjectOpening */true, /** bInAllowProjectCreation */false) .HAlign(HAlign_Center) .ContentPadding(0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 8.f, 0.f) [ SNew(SImage) .Image(FAppStyle::GetBrush("HomeScreen.FolderOpen")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("HomeScreen.Font.NewAndCreateButton")) .Text(LOCTEXT("ProjectHomeMyProjects", "My Projects")) ] ] ] // Main Home Section + SVerticalBox::Slot() .AutoHeight() .Padding(8.f, 16.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .MinHeight(SectionButtonCheckBoxHeight) .MaxHeight(SectionButtonCheckBoxHeight) [ HomeCheckBox.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .MinHeight(SectionButtonCheckBoxHeight) .MaxHeight(SectionButtonCheckBoxHeight) [ NewsCheckBox.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .MinHeight(SectionButtonCheckBoxHeight) .MaxHeight(SectionButtonCheckBoxHeight) [ GettingStartedCheckBox.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .MinHeight(SectionButtonCheckBoxHeight) .MaxHeight(SectionButtonCheckBoxHeight) [ SampleProjectsCheckBox.ToSharedRef() ] ] // Documentation and Community Section + SVerticalBox::Slot() .AutoHeight() .Padding(8.f, 0.f, 8.f, 4.f) [ SNew(STextBlock) .Text(LOCTEXT("ResourceAndCommunity", "Resources & Community")) .Font(FAppStyle::GetFontStyle("HomeScreen.Font.DefaultBoldSize")) .ColorAndOpacity(FStyleColors::White) ] + SVerticalBox::Slot() .AutoHeight() .Padding(16.f, 0.f) [ SAssignNew(ResourceAndCommunityVerticalBox, SVerticalBox) ] // Load on Startup Section + SVerticalBox::Slot() .VAlign(VAlign_Bottom) .FillHeight(1.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(16.f, 0.f, 16.f, 16.f) [ SNew(SBorder) .Clipping(EWidgetClipping::ClipToBounds) .BorderImage(FAppStyle::GetBrush("HomeScreen.NoInternet.Border")) .Padding(16.f) .Visibility_Lambda([this]() { return bIsConnected ? EVisibility::Collapsed : EVisibility::Visible; }) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 16.f) .HAlign(HAlign_Left) [ SNew(SBox) .WidthOverride(24.f) .HeightOverride(24.f) [ SNew(SWidgetSwitcher) .WidgetIndex(this, &SHomeScreen::GetNoInternetIconIndex) + SWidgetSwitcher::Slot() [ SNew(SImage) .Image(FAppStyle::GetBrush("HomeScreen.NoInternet.Icon")) ] + SWidgetSwitcher::Slot() [ SNew(SCircularThrobber) .NumPieces(8) .Period(1.2f) .Radius(12.f) ] ] ] + SVerticalBox::Slot() .FillHeight(0.5f) .Padding(0.f, 0.f, 0.f, 16.f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("HomeScreen.Font.DefaultBoldSize")) .Text(LOCTEXT("HomeScreenNoInternet", "No Internet Connection")) .ColorAndOpacity(FStyleColors::White) ] + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SButton) .HAlign(HAlign_Center) .ButtonStyle(FAppStyle::Get(), "HomeScreen.MyFolderButton") .OnClicked(this, &SHomeScreen::OnInternetConnectionRetried) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("HomeScreen.Font.DefaultSize")) .Text(LOCTEXT("HomeScreenReconnect", "Reconnect")) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(16.f, 0.f) .HAlign(HAlign_Left) [ SNew(STextBlock) .Visibility(OnGetStartupSettingDelegate.IsBound() ? EVisibility::Visible : EVisibility::Collapsed) .Font(FAppStyle::GetFontStyle("HomeScreen.Font.DefaultSize")) .Text(LOCTEXT("ProjectHomeLoad", "Load on Startup")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(16.f, 8.f, 16.f, 36.f) [ SAssignNew(AutoLoadProjectComboBox, SComboButton) .Visibility(OnGetStartupSettingDelegate.IsBound() ? EVisibility::Visible : EVisibility::Collapsed) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("HomeScreen.ComboButton")) .MenuPlacement(EMenuPlacement::MenuPlacement_CenteredAboveAnchor) .HasDownArrow(true) .ContentPadding(FMargin(0.f ,2.f)) .ButtonContent() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("HomeScreen.Font.DefaultSize")) .Text(this, &SHomeScreen::GetAutoLoadProjectComboBoxLabelText) .ColorAndOpacity_Lambda([this] () { if (AutoLoadProjectComboBox.IsValid() && AutoLoadProjectComboBox->IsHovered()) { return FStyleColors::White; } return FStyleColors::Foreground; }) ] .MenuContent() [ CreateComboButtonMenuContentWidget() ] ] // Social Media Section + SVerticalBox::Slot() .AutoHeight() .Padding(46.f, 0.f, 46.f, 20.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f) [ FacebookButton.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f) [ TwitterButton.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f) [ YouTubeButton.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f) [ TwitchButton.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f) [ InstagramButton.ToSharedRef() ] ] ] ] ] // Web Api + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this] () { // If the main home selection is none or if you are in the Home section and projects were found in your machine show the RecentProjects return MainHomeSelection == EMainSectionMenu::None || (MainHomeSelection == EMainSectionMenu::Home && bHasProjectsOnMachine) ? /** Show Recent Projects */ 0 : /** Show just the WebPage */ 1; }) + SWidgetSwitcher::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.f, 0.f, 0.f, 24.f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.125f) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .FillWidth(0.75f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.f, 64.f, 0.f, 48.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 8.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("RecentProjects", "Recent Projects")) .Font(FAppStyle::GetFontStyle("HomeScreen.Font.RecentProject")) .ColorAndOpacity(FStyleColors::White) ] + SHorizontalBox::Slot() [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HomeScreen.SeeAllProjectsButton") .OnClicked(this, &SHomeScreen::OnCreateProjectDialog, /** bInAllowProjectOpening */true, /** bInAllowProjectCreation */false) .ContentPadding(FMargin(16, 8)) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("HomeScreen.Font.DefaultBoldSize")) .Text(LOCTEXT("SeeAllProjects", "See all projects")) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .Clipping(EWidgetClipping::ClipToBounds) .BorderImage(FAppStyle::GetBrush("HomeScreen.RecentProjects.Background")) .Padding(24.f) [ InArgs._RecentProjectList ] ] ] + SHorizontalBox::Slot() .FillWidth(0.125f) [ SNew(SSpacer) ] ] + SVerticalBox::Slot() .FillHeight(1.f) [ WebBrowserContainer.ToSharedRef() ] ] + SWidgetSwitcher::Slot() [ WebBrowserContainer.ToSharedRef() ] ] ] ]
554 Перебор — for (const FHomeScreenResourceCommunityEntry& ResourceCommunityEntries : InArgs._ResourceCommunityEntries)
556   Объявляет — TSharedPtr<SButton> OutButton;
557   Вызывает CreateResourceButtons(OutButton, ResourceCommunityEntries.Link, ResourceCommunityEntries.DisplayName, FAppStyle::GetBrush(ResourceCommunityEntries.IconBrushName))
558   Операция — ResourceAndCommunityVerticalBox->AddSlot() .AutoHeight() .MinHeight(SectionButtonCheckBoxHeight) .MaxHeight(SectionButtonCheckBoxHeight) [ OutButton.ToSharedRef() ]
```

<a id="sym-1055997"></a>

## SHomeScreen::Construct::__anone3e505e90102

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 301 · function

```
SHomeScreen::Construct::__anone3e505e90102()
```

Лямбда AST · строки 301–303

```
300 Захват лямбды — [this]
302 Возвращает bIsConnected ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1055998"></a>

## SHomeScreen::Construct::__anone3e505e90202

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 390 · function

```
SHomeScreen::Construct::__anone3e505e90202()
```

Лямбда AST · строки 390–396

```
389 Захват лямбды — [this]
391 Если (AutoLoadProjectComboBox.IsValid() && AutoLoadProjectComboBox->IsHovered())
393   Возвращает FStyleColors::White
395 Возвращает FStyleColors::Foreground
```

<a id="sym-1055999"></a>

## SHomeScreen::Construct::__anone3e505e90302

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 456 · function

```
SHomeScreen::Construct::__anone3e505e90302()
```

Лямбда AST · строки 456–459

```
455 Захват лямбды — [this]
458 Возвращает MainHomeSelection == EMainSectionMenu::None || (MainHomeSelection == EMainSectionMenu::Home && bHasProjectsOnMachine) ? /** Show Recent Projects */ 0 : /** Show just the WebPage */ 1
```

<a id="sym-1056000"></a>

## SHomeScreen::Tick

Source/Editor/MainFrame/Private/HomeScreen/SHomeScreen.cpp, строка 568 · function

```
void SHomeScreen::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 568–573

```
570 Вызывает CreateWebBrowserWidgetIfNeeded()
572 Вызывает SCompoundWidget::Tick(InAllottedGeometry, InCurrentTime, InDeltaTime)
```

